<!-- STATUS: OFFEN | Frage: Beschleunigt die Grafikkarte das Self-Play der Entity-Linie, wenn viele Partien gleichzeitig laufen und ein Sammler je Prozess ihre Netzanfragen buendelt, ohne Umbau der Suche? | Beleg: nichts gebaut. Kartentest mit g4-b20s2: 40.000 Stellungen je Sekunde bei Buendel 128, 67.000 bei 256, 83.000 bei 512 (par.2), der Prozessor schafft rund 26.000 (par.3); Obergrenze grob das Doppelte (HERLEITUNG). Bauform par.4, Regel par.5. -->
<!-- OFFEN: Prototyp bauen samt Download der ONNX-Runtime fuer CUDA, Nutzer-Freigabe; Entscheid ueber groesseres Netz erst nach dem Prototyp (par.6) -->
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
