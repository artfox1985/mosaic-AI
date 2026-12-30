<!-- STATUS: OFFEN | Frage: Beschleunigt die Grafikkarte das Self-Play der Entity-Linie, wenn viele Partien gleichzeitig laufen und ein Sammler je Prozess ihre Netzanfragen buendelt, ohne Umbau der Suche? | Beleg: Prototyp gebaut. Heutiges Netz und Netz mit 4 Schichten rund 1,25-fach (par.7, par.9), 4 Schichten mit doppelter Breite 2,12-fach (par.9): Kartenfassung fuer die g5-Erzeugung gebaut (par.10, Nutzer 2026-12-30), Probelauf offen. Freie Kerne mitrechnen lassen bringt beim heutigen Netz nichts (par.8). Rechnet gleich, Kennzahlen unauffaellig. -->
<!-- OFFEN: Probelauf der Kartenfassung als erster Teil der g5-Erzeugung (par.10), wartet auf Nutzer (Freigabe der Erzeugung) -->
# Vorregistrierung: Self-Play mit Grafikkarte und Sammler

**Angelegt 2026-12-29, VOR jedem Bau.** Nutzer 2026-12-29: *"wir machen beides. ein agent holt den cuda code zurück"*, *"jedes prozent zählt"*, *"ein umstellen der
netzarchitektur stört mich ebenfalls nicht. ähnlich stärke bei besserer wanduhr ist das ziel"*.

## par.1 Was frueher gemessen wurde

`PREREG_gpu_inference_path.md`, altes 2D-Netz: blockierende Faeden mit Sammler 0,29-fach (par.19), Suche als Zustandsautomat bis 1,255-fach mit zwei Prozessen
(par.23). Zwei Gruende, neu zu messen: der Sammler von par.19 trug den Wartefehler, den par.21 als 19-fache Bremse fand; und der Netzanteil liegt
heute bei rund 74 Prozent der Partiezeit statt 62 (Profile verschiedener Netze und Suchformen).

## par.2 Kartentest (2026-12-29, RTX 3060, torch, Zufallseingaben in echten Formen)

Ein Strom, Hin- und Rueckweg eingeschlossen, je Zelle rund 2 s, Einheit Stellungen je Sekunde:

| Buendel | 2 Schichten, unoptimiert | 4 Schichten, unoptimiert | 2 Schichten, `torch.jit` eingefroren |
| --- | --- | --- | --- |
| 128 | 17.055 | 16.871 | 40.352 |
| 256 | 36.541 | 33.496 | 67.270 |
| 512 | 67.429 | 47.984 | 83.193 |
| 1.024 | - | - | 92.305 |

Halbe Genauigkeit war durchweg langsamer. Unoptimiert dauert ein Buendel von 2 bis 512 rund 7 ms, das ist Verwaltungszeit. Artefakte
`gpu_batch_throughput_g4-b20s2.json`, `gpu_batch_throughput_g4-b05s2.json` (Sonde `tools/probes/gpu_batch_throughput_entity.py`); die `jit`-Spalte stammt aus einem
Einzellauf ohne Artefakt und ist mit der ONNX-Runtime neu zu belegen.

## par.3 Erwartung (HERLEITUNG)

- Prozessor heute mit Paar-Kachel: 97.745 Netzzeilen je Partie bei 3,80 s (GEBREMST), rund 26.000 Zeilen je Sekunde.
- Alles ausser dem Netz kostet rund 10,2 Thread-s je Partie, auf 10 Threads rund 1,0 s. Bei 67.000 Zeilen je Sekunde braucht die Karte 1,5 s je Partie.
- Bei idealer Ueberlappung begrenzt die Karte: **rund 1,5 s statt 3,8 s, eine Obergrenze**. Sammeln, Fadenwechsel und halbvolle Buendel gehen davon ab;
  fuer die Planung rechne ich mit dem 1,3- bis 2-Fachen.

## par.4 Bauform

1. **Viele Betriebssystem-Faeden** (128 bis 256 Partien gleichzeitig), Suche unveraendert. Jede Partie wartet auf ihre Netzantwort.
2. **Ein Sammler je Prozess**, Weiche in `Net`, damit kein Aufrufer vorbeigeht (Suche, Tiling-Auswahl, `bootstrap_value`).
3. **Kein Zeitfenster:** erste Anfrage blockierend holen, den Rest der Schlange ohne Warten leeren, rechnen. So tritt der Wartefehler nicht auf.
4. **ONNX-Runtime mit CUDA** als Cargo-Feature aus der Git-Historie (`94aa9829`), Default aus; ohne Feature und Knopf bitgleich zum Bestand.
5. **Fehler auf der Karte brechen den Lauf ab**, kein stiller Rueckfall auf den Prozessor.
6. Zaehler: Buendelgroesse, Wartezeit und Rechenzeit des Sammlers. Chunk mindestens viermal so gross wie die Zahl gleichzeitiger Partien.

Nicht portiert wird der Suchumbau aus `archive/async_search_stage3` (rund 3.600 Zeilen); uebernommen werden nur seine Zaehler.

## par.5 Messung und Regel

| Schritt | Bestanden, wenn |
| --- | --- |
| 1 Rechnet gleich | hoechstens 0,001 Abweichung je Ausgang gegen den nativen Kern, 600 echte Stellungen |
| 2 Aus bleibt gleich | Self-Play-Records ohne Knopf gleich zum Bestand |
| 3 Tempo | g4-b20s1, g5-Form, 128 und 256 gleichzeitige Partien, je mindestens 512 Partien, gegen den nativen Kern auf ruhiger Maschine; alle Partien fertig |
| 4 Partien plausibel | sechs Standard-Kennzahlen und mittlere Simulationszahl im Bereich des Bestands |

**Regel (Setzung):** ab 1,3-fach in Schritt 3 wird der Weg fuer das Self-Play ausgebaut; unter 1,1-fach geschlossen und zurueckgebaut; dazwischen Nutzer.
Die Partien sind nicht Zug fuer Zug wiederholbar, weil die Buendel von der Laufzeit abhaengen. Das ist fuer das Self-Play hinzunehmen, fuer Arenen nicht:
die bleiben auf dem Prozessor. Neben einem Training steht die Karte nicht frei zur Verfuegung.

## par.6 Netzaufbau: erst danach

- **Taugt die Karte:** groesseres Netz pruefen. 4 statt 2 Schichten kosteten im Kartentest unoptimiert 1 bis 9 Prozent bei Buendel 128 und 256, 29 Prozent bei 512;
  sie brachten +1,32 Punkte (g4-Plan, "4 Schichten tragen knapp gegen 2").
- **Taugt sie nicht:** schlankeres Netz fuer den Prozessor. 97 Prozent der 2,54 Mio Gewichte liegen hinter dem Token-Teil. Token vor der Fusion von 48 auf 16
  verdichten: rund 23 Prozent weniger Gewichte, rund 1,07-fach; Breite 256 statt 512: rund 55 Prozent weniger, rund 1,17-fach (HERLEITUNG). Gegenbeleg fuer die
  halbe Breite: `PREREG_entity_capacity_probe.md` par.2, an einem nicht schmal trainierten Netz.

## par.7 Ergebnis (2026-12-30, Netz g4-b20s1, g5-Form, RTX 3060, Ryzen 5 3600X)

**Abweichungen von par.4:** die Weiche sitzt in `Net::native_rows` (alle `Net::eval*`-Wege eines Entity-Netzes); ein zweiter Faden verteilt die Antworten; je
Buendelgroesse gibt es eine Sitzung mit CUDA-Aufzeichnung, weil rund 300 einzeln angestossene Schritte rund 3 ms je Buendel kosteten (Buendel 128: 4,41 auf 2,19 ms).
Der Chunk war 512 bei 256 gleichzeitigen Partien, also das Zweifache statt des Vierfachen.

| Schritt aus par.5 | Befund |
| --- | --- |
| 1 Rechnet gleich | bestanden: groesste Abweichung 2,14e-4 an 625 echten Zeilen (erlaubt 1e-3) |
| 2 Aus bleibt gleich | bestanden: 10.252 Records aus 50 Partien gleich zum Bestand, in allen verglichenen Laeufen, auch mit getrennten Speicherbereichen |
| 3 Tempo | 512 von 512 Partien fertig, **2,47 s je Partie** (1.264 s); Prozessor direkt danach, exklusiv, 50 Partien, 10 Faeden: **3,14 s**. **1,27-fach** |
| 4 Partien plausibel | bestanden: siehe unten; 50.306 gegen 50.471 Netzaufrufe je Partie |

Der Vergleich mit 128 gleichzeitigen Partien liegt nur aus frueheren, eingebrochenen oder gebremsten Laeufen vor und fehlt damit fuer Schritt 3.

**Streuung des Prozessors:** dieselben 50 Partien brauchten am selben Abend 3,16 / 4,31 / 6,05 / 4,19 s (Bestand) und 3,80 / 3,14 s (getrennte Bereiche). Ein Teil
lief neben fremder Last; der 6,05-Lauf ist nicht erklaert (Protokoll zeigt keine fremde Last). Verglichen wird mit dem schnellsten Wert, das ist die vorsichtige
Lesart; gegen 4,19 s waere es das 1,70-Fache.

**Auslauf:** im Dauerbetrieb rechnet die Karte rund 47.000 Zeilen je Sekunde, der Prozessor rund 31.000 (98.500 Zeilen je Partie durch 3,14 s). In den letzten rund
200 s laufen immer weniger Partien. HERLEITUNG, nicht gemessen: bei 2.048 Partien je Chunk rund 2,2 s je Partie, also rund 1,4-fach. Dagegen steht der Speicher:
512 Partien geben 2,0 GB Records, der Prozess belegte in einem frueheren Lauf 17 GB.

**Kennzahlen** (Prozessor n = 50, Karte n = 512 Partien; Mittel je Seite, Endstand der Partie):

| Groesse | Prozessor | Karte | z |
| --- | --- | --- | --- |
| Punkte | 68,79 | 68,21 | -0,30 |
| Abstand zum Gegner | 15,70 | 14,89 | -0,47 |
| belegte Brettfelder | 18,63 | 18,64 | +0,07 |
| lange Reihen fertig | 2,95 | 2,93 | -0,27 |
| volle Spalten / hoechste Spalte | 1,18 / 5,74 | 1,17 / 5,76 | -0,17 / +0,30 |
| Strafpunkte | 6,51 | 6,32 | -0,44 |

Punkte je Wertungsplatte 0 bis 7: Prozessor 0,88 / 10,50 / 0,71 / 6,08 / 10,05 / 9,91 / -8,47 / 0,26, Karte 0,70 / 9,93 / 0,41 / 6,36 / 10,12 / 9,11 / -8,55 / 0,17.
Mit n = 50 auf der Prozessorseite sind nur grobe Abweichungen auszuschliessen.

**Drei Fehler auf dem Weg dorthin:**

1. **Einbruch auf ein Siebtel nach einigen Minuten** (zwei Laeufe, 256 gleichzeitig: 247 Partien in den 45-Minuten-Alarm). Alle Partien lebten, aber weder Karte
   noch Prozessor waren ausgelastet. Mit eigenem Windows-Heap je Faden statt des gemeinsamen Prozess-Heaps verschwand der Einbruch (ein Lauf, 21 min, Buendel
   durchgehend 230 bis 255 Zeilen). Der Mechanismus dahinter, eine Sperre fuer groessere Bloecke, ist HERLEITUNG.
2. **Offene Schlange zwischen Rechnen und Verteilen** liess Antworten auflaufen; jetzt ohne Puffer, und jede Partie gibt ihre Eingaben selbst frei.
3. **Absturz beim Entladen des Netzes**: die Speicherverwalter der Karte wurden vor ihren Puffern freigegeben. Behoben, dreimal Laden und Entladen in einem Prozess.

Artefakt: `evaluations/artifacts/gpu_selfplay_collector_20261230_summary.json`.

## par.8 Freie Kerne rechnen mit (2026-12-30, Nutzer: *"Ja, ausbauen"*)

**Bauform (nur Testkopie):** bis zu n Partien rechnen ihre Netzanfragen gleichzeitig selbst auf dem Prozessor, alle uebrigen gehen an die Karte. Gedacht fuer die
freien Kerne im Dauerbetrieb und fuer den Auslauf.

**Kurzmessungen** (Fenster von rund 60 s ab Partiebeginn, 256 gleichzeitige Partien, Zeilen je Sekunde, je zwei Laeufe): n = 0: 45.300 (ein Lauf); n = 5: 44.400 / 55.700;
n = 7: 58.600 / 46.300. Gleiche Einstellung, bis zu 25 Prozent Unterschied: solche Fenster taugen nicht zur Wahl von n.

**Langer Lauf, exklusiv:** 640 Partien, 160 gleichzeitig, Chunk 320, n = 9.

| | Karte + 9 auf dem Prozessor | Prozessor direkt danach (50 Partien, 10 Faeden) |
| --- | --- | --- |
| s je Partie | **2,57** (1.644 s) | **3,06** (153 s) |

**1,19-fach, das Mitrechnen bringt also nichts** (par.7 ohne: 1,27-fach mit 256 gleichzeitig; je ein Lauf, der Unterschied der beiden ist nicht belegt).

- **Warum:** der Prozess belegte im Dauerbetrieb 9 bis 11 von 12 logischen Kernen. Frei war dort kaum etwas; was die Kerne an Netz rechnen, fehlt der Suche, und die
  Buendel werden kleiner (96 bis 119 statt 244 Zeilen). Der Durchsatz lag bei rund 44.000 Zeilen je Sekunde, nicht ueber den 47.000 aus par.7.
- **Der Auslauf ist weg**, dafuer bleiben je Chunk rund 85 s mit einem einzigen Kern: Records schreiben und einlesen. HERLEITUNG: der groessere Teil davon ist die Messung
  selbst (die Records werden dort zweimal gelesen und einmal geschrieben; 0,15 s je Partie und Lesen, gemessen neben Last). Er trifft beide Seiten gleich je Partie.
- **Rechnet gleich:** groesste Abweichung 2,29e-4 an 1.218 Zeilen. Speicher bis 9,5 GB in Chunk 1, 16,3 GB am Ende von Chunk 2.
- **Kennzahlen** (Prozessor n = 50, Karte n = 640; Mittel je Seite, z): Punkte 68,79 / 68,15 (-0,34); Abstand 15,70 / 15,41 (-0,17); belegte Brettfelder 18,63 / 18,67
  (+0,31); lange Reihen fertig 2,95 / 2,93 (-0,19); volle Spalten 1,18 / 1,17 (-0,13); hoechste Spalte 5,74 / 5,76 (+0,40); Strafpunkte 6,51 / 6,39 (-0,28). Punkte je
  Wertungsplatte 0 bis 7, Karte: 0,80 / 10,12 / 0,36 / 6,16 / 10,13 / 9,14 / -8,62 / 0,20.

**Folge:** die Hochrechnungen auf 1,4-fach (par.7) und mehr sind damit nicht gestuetzt. Beim heutigen kleinen Netz begrenzt der Prozessor, der auch die Suche und das
Zusammenstellen der Anfragen traegt. Ein groesseres Netz (par.6) verschiebt das Verhaeltnis zugunsten der Karte; gemessen in par.9.

Artefakt: `evaluations/artifacts/gpu_selfplay_hybrid_20261230_summary.json`.

## par.9 Tempo mit groesserem Netz: Plan (2026-12-30, Nutzer: *"Größeres Netz messen"*)

**Frage:** lohnt sich die Karte im Self-Play mehr, wenn das Netz mehr rechnet? Nur Tempo, keine Spielstaerke, kein Training.

**Netze:** aus g4-b20s1 gebaut, sie rechnen dasselbe wie das Original und kosten nur mehr. So bleiben Partien und Suche vergleichbar; Zufallsgewichte wuerden andere
Partien spielen.

| Netz | Aufbau | Werte |
| --- | --- | --- |
| heute | 2 Schichten, Breite 48 | 2,54 Mio |
| L4 | 4 Schichten, Breite 48 (die zwei neuen geben praktisch null aus) | 2,58 Mio |
| L4W96 | 4 Schichten, Breite 96, 8 Koepfe (Merkmale doppelt, lesende Gewichte halbiert) | 3,69 Mio |

Geprueft vorab an 16 Zufallseingaben gegen das Original: Policy hoechstens 1,6e-4, `value` 7,2e-7 Abweichung.

**Ablauf, exklusiv:** je Netz Prozessor (50 Partien, 10 Faeden), Karte (512 Partien, 256 gleichzeitig, Chunk 512, ohne Mitrechnen, wie par.7), Prozessor noch einmal.
g5-Form, Seed 20500000. Verglichen wird mit dem schnelleren der beiden Prozessorlaeufe.

**Leseregel (Setzung vor der Messung):**

- Verhaeltnis Karte zu Prozessor je Netz; ab 1,5-fach bei L4 oder L4W96 lohnt der Fertigbau, sobald ein solches Netz trainiert wird. Unter 1,3-fach bei beiden:
  das groessere Netz aendert nichts an par.8. Dazwischen Nutzer.
- Dazu die Zahl fuer die Netzwahl: s je Partie des groesseren Netzes auf der Karte gegen das heutige auf dem Prozessor.
- Ein Lauf je Zelle auf der Karte: Unterschiede unter rund 10 Prozent gelten als nicht belegt.

### ERGEBNIS par.9 (2026-12-30): erst die doppelte Breite dreht das Bild, 2,12-fach

Exklusiv, 14:45 bis 16:39, alle Partien fertig. s je Partie:

| Netz | Prozessor (2 x 50 Partien) | Karte (512 Partien) | Karte gegen schnelleren Prozessorlauf | Karte gegen heutiges Netz auf dem Prozessor (2,94) |
| --- | --- | --- | --- | --- |
| heute | 2,94 / 3,26 | 2,35 | **1,25-fach** | 0,80 der Zeit |
| L4 | 4,23 / 3,82 | 3,07 | **1,24-fach** | 1,04 der Zeit |
| L4W96 | 9,56 / 9,57 | 4,51 | **2,12-fach** | 1,53 der Zeit |

**Nach der Leseregel:** L4W96 liegt ueber 1,5-fach, der Fertigbau lohnt also, sobald ein solches Netz trainiert wird. L4 allein liegt unter 1,3-fach. Fertigbau und
Training sind Nutzer-Entscheide.

- **Vier Schichten kosten auf der Karte so viel wie heute zwei auf dem Prozessor** (3,07 gegen 2,94 s, unter der Schwelle von 10 Prozent).
- **Die Karte ist in allen drei Zellen durchgehend beschaeftigt** (Leerlauf 0,01 ms je Buendel; Rechnen 4,9 / 6,5 / 9,8 ms bei rund 230 Zeilen). Der Prozess belegte in der
  Mitte des Laufs 7,7 / 6,0 / 4,2 logische Kerne. Die Aussage in par.8, beim heutigen Netz begrenze der Prozessor, gilt damit nur fuer die Bauform mit 9 mitrechnenden Partien.
- **HERLEITUNG, nicht gemessen:** bei L4W96 sind rund 8 logische Kerne frei. Dort koennte das Mitrechnen aus par.8 helfen, anders als beim heutigen Netz.
- **Vergleichbar:** die 50 Prozessorpartien enden in allen sechs Laeufen gleich; auf der Karte 50.304 bis 50.310 Netzaufrufe je Partie. Groesste Abweichung Karte gegen
  Prozessor 2,90e-4 (618 bis 625 Zeilen je Netz).

**Kennzahlen** (Prozessor n = 50, Karte n = 512; Mittel je Seite, L4W96, z): Punkte 68,79 / 68,23 (-0,30); Abstand 15,70 / 14,88 (-0,48); belegte Brettfelder 18,63 / 18,63
(+0,03); lange Reihen fertig 2,95 / 2,93 (-0,26); volle Spalten 1,18 / 1,17 (-0,16); Spalten ab 4 2,37 / 2,35 (-0,28); hoechste Spalte 5,74 / 5,76 (+0,30); Strafpunkte
6,51 / 6,31 (-0,47). Punkte je Wertungsplatte 0 bis 7, Karte: 0,70 / 9,93 / 0,41 / 6,37 / 10,12 / 9,14 / -8,55 / 0,18. Die beiden anderen Netze weichen davon hoechstens
um 0,03 ab.

**Was das nicht sagt:** ob ein breiteres Netz staerker spielt. Zur doppelten Breite wurde in den Entity-Preregs kein Befund gefunden. Vier Schichten: +1,32 Punkte gegen
zwei, gegen den Champion g4-b20 aber kein nachgewiesener Unterschied (g4-Plan, beide ERGEBNIS 2026-12-28).

Artefakt: `evaluations/artifacts/gpu_selfplay_bigger_net_20261230_summary.json`.

## par.10 Fertigbau fuer die g5-Erzeugung (2026-12-30, Nutzer: *"Ja, fertig bauen"*)

**Warum schon mit dem heutigen Netz:** g5 wird mit g4-b20 erzeugt. Aus par.9 gerechnet (2,35 gegen 2,94 s je Partie) spart die Karte bei 20.000 gewoehnlichen Partien rund 3 von
16 Stunden (HERLEITUNG). Der Gewinn zaehlt nur, wenn daneben kein Training auf der Karte ansteht.

**Bauform:**

| Teil | Ort |
| --- | --- |
| Kartenfassung als eigener Bau, das installierte Wheel bleibt unberuehrt | `tools/build_gpu_engine.py`, Ausgabe `engine/gpu_engine/` |
| getrennte Speicherbereiche (par.7), nur in diesem Bau | `engine/src/sharded_heap.rs`, Feature `gpu_collector` (frueher `ort_cuda_probe`) |
| Schalter und Vorab-Pruefung | `self_play.py --gpu`, `selfplay_gpu.py`; Kette `entity_g5_generation.ps1 -Gpu` (250 Partien gleichzeitig, Chunk 500) |

- **Nachweis je Bau:** beide Fassungen spielen sechs Partien auf dem Prozessor, die Records muessen Zeichen fuer Zeichen gleich sein. Ohne diesen Nachweis gegen das GERADE installierte Wheel startet
  `--gpu` nicht. Nach jedem Wheel-Wechsel ist also neu zu bauen. Erster Bau: 1.231 Records gleich.
- **Das Mitrechnen freier Kerne (par.8) ist nicht uebernommen,** es brachte beim heutigen Netz nichts.
- **Not-Deckel berichtigt:** `_chunk_timeout_secs` teilte durch die Fadenzahl. Mit 250 Faeden haette er einen Chunk von 500 Partien nach 1.200 s beendet, gemessen braucht er etwa so lange. Es zaehlt jetzt
  hoechstens die Kernzahl; bis zur Kernzahl unveraendert.
- **Rust-Tests:** 591 gruen, 0 rot, 6 ausgelassen ohne das Feature; mit Feature die zwei Tests von Sammler und Speicherbereichen gruen.

**Der Probelauf ist zugleich der erste Teil der g5-Erzeugung (Nutzer 2026-12-30: *"denn probelauf kombinierst mit einem echten teil der erzeugung"*).** Er startet
erst mit der Freigabe der g5-Erzeugung (Nutzer 2026-12-30: *"den probelauf startest erst wenn die g5 erzeugung freigegeben ist"*). Kette: `tools/chains/gpu_selfplay_trial.sh`. Rezept, Netz, Suchform, Klassen und Seeds sind die der Erzeugung
(`models/entity_g5_generation.recipe.json`), abweichend nur Partienzahl, Faeden und Chunk. Geschrieben wird exklusiv ueber `self_play.py` nach `data/g5_first_part`; erst nach bestandener Pruefung
kommen Partien, Seed-Protokolle und Manifeste nach `data/`. So gelangt keine ungepruefte Partie in den Korpus.

| Lauf | Partien | Seeds ab |
| --- | --- | --- |
| `s1-policy`, Karte, Chunk 500 | 2.000 | 20500000 |
| `s1-policy`, Prozessor, Rezeptform | 200 | naechster freier (Protokoll) |
| `s1-early4`, Karte, Chunk 500 | 500 | 20504000 |
| `s1-early4`, Prozessor | 50 | naechster freier (Protokoll) |

**Bestanden, wenn alles gilt (Setzung vor dem Lauf):**

1. Alle Partien vollstaendig, kein Chunk abgebrochen oder wiederholt.
2. Der vierte Chunk ist hoechstens 10 Prozent langsamer als der erste (kein schleichender Einbruch).
3. Der freie Speicher faellt nie unter 3 GB und sinkt nicht von Chunk zu Chunk.
4. Karte mindestens 1,15-fach gegen den Prozessor in der gewoehnlichen Klasse, Wanduhr des ganzen Laufs.
5. Kennzahlen je Seite ohne Abweichung ueber |z| = 3 gegen die Prozessorpartien.

Faellt nur Punkt 4 durch, zaehlen die Partien trotzdem und der Rest von g5 laeuft auf dem Prozessor. Faellt Punkt 1, 2 oder 3 durch, entscheidet die Ursache. Faellt Punkt 5 durch, bleiben die
Kartenpartien aus dem Korpus. Die Wuerfel-Klasse ist nicht im Probelauf (gleicher Rechenweg).
