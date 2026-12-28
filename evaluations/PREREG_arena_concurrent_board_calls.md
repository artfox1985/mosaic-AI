<!-- STATUS: UEBERHOLT | Frage: Warum stoeren sich zwei gleichzeitige Brett-Aufrufe der Paar-Arena mit nativer Inferenz so stark, dass `--board-calls parallel` langsamer ist als nacheinander, und laesst sich die Arena auf dieser Maschine ueber 5 gleichzeitige Partien hinaus beschleunigen? | Beleg: geschlossen 2026-12-21 (Nutzer); alle drei Wege zu mehr Gleichzeitigkeit 1,16- bis 1,50-mal langsamer, Software-Ursachen ausgeraeumt, Rest hardwarenah (AVX2, Speicher), keine Ursachensuche mehr (par.8); native Arenen bleiben `sequential`. -->
<!-- OFFEN: keine -->
# Gleichzeitige Brett-Aufrufe der Paar-Arena: warum stoeren sie sich?

## par.1 Auftrag und Zeitpunkt

Nutzer 2026-12-06, auf den Befund, dass der Parallel-Schalter die native Arena bremst: *"Untersuchen warum zwei
gleichzeitig aufrufe sich so stark stoeren. Gerne eigene prereg und erst ab g3 oder spaeter"*.

- **Zeitpunkt:** nicht in g2. Wiederaufnahme fruehestens in g3 (`PREREG_entity_g3_window.md` par.2 Nr. 4).
- **Bis dahin gilt:** native Arenen laufen mit `--board-calls sequential` (Ketten
  `tools/chains/entity_g2_progress_arena.ps1` und `entity_g2_value_swap_arena.ps1`, umgestellt 2026-12-06).
- **Nutzniesser (Regel "Infrastruktur bewerten"):** jede feste Arena der Linie. Ein Fortschritts-Lauf mit beiden
  Seeds kostet heute 3 bis 4 Stunden Wanduhr; nacheinander laufen nur 5 Partien gleichzeitig auf 6 Kernen. Jeder
  Faktor auf die Arena-Wanduhr macht einen Arm-Vergleich im selben Mass billiger. Kein Staerke-Effekt, keine
  Elo-Frage.

## par.2 Befund (gemessen 2026-12-06)

Werkzeug `tools/probes/paired_gating_board_calls_bytecheck.py`: derselbe Block (5 Paare = 10 Partien, @400, c_puct
1,5, Seed 20263101, `MOSAIC_ENTITY_NATIVE` 1) einmal `sequential`, einmal `parallel`. Grundmenge je Zelle 10 Partien,
Einheit Sekunden Wanduhr je Partie bzw. Sekunden CPU fuer den Block. Alle Laeufe GEBREMST (GPU-Training g2-b43
daneben); belastbar ist das Verhaeltnis, nicht die absolute Zeit. Artefakte
`evaluations/artifacts/board_calls_native_*.json`.

| Paarung | Threads | sequential s je Partie | parallel s je Partie | Verhaeltnis | CPU sequential | CPU parallel |
| --- | --- | --- | --- | --- | --- | --- |
| g1-b58 gegen g2-b28s1 (Einzelnetze) | 14 (7+7) | 10,2 | 12,2 | 1,20 | 454 | 995 |
| g1-b58 gegen g2-b28s1 | 8 (4+4) | 10,0 | 15,0 | 1,50 | 448 | 924 |
| g1-b58 gegen g2-b28s1 | 6 (3+3) | 10,1 | 14,1 | 1,40 | 448 | 686 |
| g1-b58 gegen g2-b41s1 (Tuerme) | 14 (7+7) | 15,2 | 20,6 | 1,35 | 698 | 1.722 |

- Die Partien sind in allen vier Vergleichen Feld fuer Feld GLEICH (Verdikt des Werkzeugs).
- `sequential` nutzt rund 4,5 Kerne (CPU je Wanduhr 4,46 bis 4,58): die Partie ist die Parallel-Einheit, ein Aufruf
  spielt 5 Partien (`tools/paired_gating.py` Modul-Docstring, Abschnitt 2026-12-04).
- Die Maschine hat 6 Kerne und 12 logische Prozessoren (ausgelesen 2026-12-06).
- Mit 3+3 Threads laufen hoechstens 6 Partien gleichzeitig, also nicht mehr als Kerne, und `parallel` ist trotzdem
  1,40-mal langsamer. Die Kernzahl allein erklaert den Befund nicht.
- Mit tract war `parallel` beim Bau schneller (316,4 gegen 239,3 s fuer 10 Partien, g2-b28s1 gegen g2-b30s1,
  STATUS, Abschnitt "Gleichzeitige Brett-Aufrufe"). Der Effekt haengt also an der nativen Inferenz oder am
  Verhaeltnis von Inferenz zu Suche.
- Archivbeleg: native Einzelnetz-Arenen ohne Schalter 5,6 bis 8,0 s je Partie bei 26 bis 37 s CPU je Partie
  (2026-12-03/04, Feld `laufzeit` der Artefakte); mit Schalter 13,1 bis 16,0 s bei 119 bis 135 s CPU
  (`progress_g1-b58_vs_g2-b28s{1,2}`).

## par.3 Kandidaten fuer die Ursache (HERLEITUNG, alle ungeprueft)

1. **Geteilte Kerne unter AVX2:** zwei logische Prozessoren eines Kerns teilen die Vektoreinheit; die native
   Inferenz ist AVX2/FMA-lastig (`engine/src/entity_infer.rs`, Modul `avx2`). Spricht dagegen: der Befund bei 3+3.
2. **Speicher und Cache:** zwei Aufrufe laden die Netze je selbst (`Net::load_auto` je Aufruf,
   `engine/src/self_play.rs`, `run_net_vs_net_arena`), dazu 10 statt 5 Suchbaeume; L3 und Speicherbandbreite.
3. **Zwei rayon-Pools:** jeder Aufruf baut einen eigenen Pool; wartende Arbeiter drehen, bevor sie schlafen. Das
   wuerde die CPU-Zeit ohne Nutzen erhoehen (passt zur verdoppelten CPU-Zeit).
4. **Geteilter Zustand in der Engine:** eine Sperre oder ein Zaehler, den beide Aufrufe anfassen (Statistik,
   Profiling, Allokator). Nicht gesucht.
5. **Python-Seite:** zwei Threads, die GIL wird im Aufruf freigegeben (`py.detach`, lib.rs); Rueckweg und
   JSON-Bau der Records liegen ausserhalb der Messung des Verdachts, sind aber nicht ausgeschlossen.
6. **Nebenlast der Messung:** das GPU-Training belegt eigene Lade-Threads. Der Befund muss auf freier Maschine
   wiederholt werden, bevor ein Kandidat geprueft wird.

## par.4 Vorgehen (PLAN, nichts gebaut)

1. **Wiederholung exklusiv:** die vier Zellen aus par.2 auf freier Maschine, dazu `sequential` mit 5 und mit 6
   Threads. Erst wenn das Verhaeltnis dort ueber 1 bleibt, geht es weiter.
2. **Trennen von Suche und Inferenz:** dieselbe Messung mit tract auf denselben Netzen und mit einer Suche ohne
   Netz (Heuristik-Arena), je `sequential` und `parallel`.
3. **Ein Pool statt zwei:** beide Aufrufe mit `num_threads` 0 (geteilter globaler Pool) gegen 7+7.
4. **Profil:** CPU-Zeit je Funktion fuer einen Block in beiden Betriebsarten (`engine/src/profiling.rs` pruefen,
   sonst ein Abtast-Profiler), Blick auf Wartezeit in Sperren und im Pool.
5. **Ziel-Bauform, falls die Ursache behebbar ist:** ein Arena-Einstieg, der beide Orientierungen eines Blocks als
   EINE Partienliste in EINEM Pool spielt (10 Partien, Thread-Zahl frei), statt zwei Aufrufe in zwei Pools.

## par.5 Entscheidungsmetrik (vor dem Lauf)

- Gelesen wird die Wanduhr je Partie eines Blocks auf FREIER Maschine, je Zelle mindestens 3 Wiederholungen
  (Grundmenge Bloecke, Einheit Sekunden je Partie), dazu CPU-Zeit je Partie.
- Eine Ursache gilt als gefunden, wenn ein gezielter Eingriff (Schritt 2 bis 4) das Verhaeltnis parallel zu
  sequential in allen Wiederholungen unter 1,05 bringt oder die Mehr-CPU-Zeit einer Funktion zuordnet.
- Eine neue Bauform (Schritt 5) wird nur uebernommen, wenn sie die Partien Feld fuer Feld GLEICH laesst (dasselbe
  Byte-Werkzeug) und die Wanduhr je Partie gegen `sequential` um mindestens 15 % senkt.
- Laufzeiten gehen ins Artefakt (`laufzeit`) und als Planungsgroesse nach `docs/measured_runtimes.md`.

## par.5a Vorgezogener Einzeltest: zwei PROZESSE statt zwei Aufrufe (Nutzer 2026-12-06: *"Mach den test jetzt."*)

Ungemessen war, ob sich zwei getrennte Prozesse (je eigener Interpreter, Pool und Netze) so stoeren wie zwei
Aufrufe in einem Prozess. Traegt das, laufen die zwei Seeds einer festen Arena gleichzeitig.

- **Werkzeug:** `tools/probes/arena_two_process_check.py`: je Auftrag ein Block (5 Paare = 10 Partien, @400,
  `sequential`, nativ), erst beide Auftraege allein nacheinander, dann beide gleichzeitig.
- **Auftraege:** die zwei W4-Paare (g2-b35sN_p2row Epoche 1 gegen g2-b38sN Epoche 2, Spec g2-b28sN), Seed 20263101,
  7 Threads je Prozess.
- **Gelesen wird (vor dem Lauf):** Wanduhr gleichzeitig geteilt durch Summe der zwei Einzellaeufe (Grundmenge
  20 Partien, Einheit Sekunden Wanduhr der Kindprozesse samt Start); unter 0,85 und Partien Feld fuer Feld GLEICH:
  die Seeds fester Arenen laufen kuenftig als zwei Prozesse. Zwischen 0,85 und 1: kein Wechsel. Der Lauf ist
  GEBREMST (GPU-Training daneben) und EIN Block je Zelle, also unter der Messregel aus par.5 (3 Wiederholungen,
  freie Maschine); er entscheidet nur die Betriebsart in g2, nicht die Ursachenfrage.

## par.6 Ergebnis

**Einzeltest par.5a (2026-12-06): zwei PROZESSE stoeren sich wie zwei Aufrufe in einem Prozess.** Zwei Laeufe von
`tools/probes/arena_two_process_check.py`, je Auftrag 10 Partien (die zwei W4-Paare, @400, nativ, `sequential`,
7 Threads je Prozess), Grundmenge 20 Partien, Einheit Sekunden Wanduhr der Kindprozesse samt Start; beide GEBREMST
(GPU-Training g2-b42bs2 daneben).

| Lauf | allein (Auftrag 1 + 2) | gleichzeitig | Verhaeltnis | Prozess-CPU allein | Prozess-CPU gleichzeitig | Partien |
| --- | --- | --- | --- | --- | --- | --- |
| 1 (Artefakt verloren, Zahlen aus der Terminal-Ausgabe) | 161,8 + 158,7 = 320,5 s | 383,5 s | 1,20 | nicht erfasst | nicht erfasst | Siegstaende gleich (8:2, 3:7), Feldvergleich fehlt |
| 2 (`evaluations/artifacts/arena_two_process_check_w4.json`) | 175,8 + 165,0 = 340,8 s | 393,8 s | 1,16 | 812 + 763 s | 1.599 + 1.570 s | Feld fuer Feld GLEICH (2 x 10) |

- **Lesung nach par.5a:** Verhaeltnis ueber 0,85, kein Wechsel; die Seeds fester Arenen laufen in g2 weiter
  nacheinander.
- **Fuer die Ursachenfrage (par.3):** die Kandidaten 3 (zwei rayon-Pools in einem Prozess), 4 (geteilter Zustand
  in der Engine) und 5 (Python-Seite, GIL) fallen weg, denn getrennte Prozesse teilen nichts davon und stoeren
  sich trotzdem (1,16 bis 1,20, im Bereich von par.2). Die CPU-Zeit je Prozess verdoppelt sich bei gleicher Arbeit
  (Lauf 2). Uebrig bleiben die Kandidaten auf Maschinen-Ebene: 1 (geteilte Kerne unter AVX2) und 2 (Speicher und
  Cache); 6 (Nebenlast) ist nicht ausgeraeumt, beide Laeufe liefen neben dem Training.
- **Folge fuer die Planung:** fuenf gleichzeitige Partien lasten die Maschine fuer diese Arbeit bereits aus; mehr
  Gleichzeitigkeit kauft keine Wanduhr. Schritt 5 aus par.4 (ein Pool mit 10 Partien) ist damit ebenfalls
  fraglich (HERLEITUNG), bevor die Ursache geklaert ist.
- **Fehler im ersten Lauf:** das Werkzeug raeumte vor dem Schreiben des Artefakts auf und brach an einem gesperrten
  Verzeichnis ab; behoben (erst schreiben, dann aufraeumen).

**Exklusive Messung 2026-12-08: zwei Bloecke gleichzeitig (`--parallel-blocks 2`) sind auch OHNE Nebenlast
langsamer.** Nutzer 2026-12-08 (ueber die Kalibrierungs-Sitzung): *"ja lass die messung kurz laufen"*. Werkzeug:
`tools/paired_gating.py` aus dem Worktree des Umbaus (Schalter `--parallel-blocks K`, nicht in `main`), Bauform
der Arena w8 Seed 1: Tuerme-Stand `g2-b35s1_p2row_ep8` gegen sich selbst (Specs g2-b69s1 / g2-b70s1), @400, nativ,
`sequential`, Blockgroesse 5, 14 Threads, Seed 20263101, feste Laenge 20 Paare = 40 Partien = 4 Bloecke je Zelle.
GPU frei (2 Prozent Auslastung vor dem Start), keine andere Arena, kein Build. Grundmenge je Zelle 40 Partien,
Einheit Sekunden Wanduhr. Artefakte `evaluations/artifacts/parallel_blocks_exclusive_w8form_k{1,2}.json`.

| K | Wanduhr | CPU | s je Partie | Bloecke (Wanduhr je Block, s) |
| --- | --- | --- | --- | --- |
| 1 | 759,1 s | 3.540,9 s | 18,98 | 197,7 / 199,1 / 181,0 / 181,2 |
| 2 | 1.021,0 s | 9.174,0 s | 25,53 | 511,7 / 505,5 / 508,1 / 509,2 (je zwei gleichzeitig) |

- **Verhaeltnis K 2 zu K 1: 1,35** (1.021,0 / 759,1), bei 2,59-facher CPU-Zeit. Gegen die zwei ungestoerten
  Bloecke von K 1 (181 s) gerechnet: zwei Bloecke brauchen zusammen rund 510 s statt 362 s, Verhaeltnis 1,41
  (n 2 Bloecke, Herleitung aus den Blockdauern).
- **Stoerung, gemeldet von der Kalibrierungs-Sitzung:** zwischen 03:46:30 und 03:53 liefen dort kurze
  Einzelprozesse (Auswertungswerkzeug, Leseskripte, Index-Generator), nach ihrer Schaetzung unter 1 Minute CPU
  auf einem Kern. Das trifft die Bloecke 1 und 2 von K 1 (Start 03:47:47), die 17 bis 18 s langsamer sind als
  Block 3 und 4. Die Stoerung liegt in der Zelle K 1 und wirkt also GEGEN den Befund.
- **Partien:** alle Felder der zwei Artefakte ausser `laufzeit` und der Blockdauer sind gleich (20 von 20 Paaren
  samt Protokoll, Stand 20:20 in beiden Zellen); die Thread-Aufteilung 7 + 7 aendert die Partien nicht.
- **Lesung:** unter der Messregel von par.5 (mindestens 3 Wiederholungen, freie Maschine) ist die Uebernahme-
  Schwelle (mindestens 15 Prozent WENIGER Wanduhr) klar verfehlt; der Schalter wird nicht uebernommen, w8 laeuft
  auf dem Bestandspfad. **Kandidat 6 aus par.3 (Nebenlast des GPU-Trainings) ist damit ausgeraeumt**; uebrig
  bleiben 1 (geteilte Kerne unter AVX2) und 2 (Speicher und Cache).
- **Planungsgroesse:** die Bauform w8 kostet exklusiv rund 18 bis 19 s je Partie (w7 Seed 1 lief neben anderer
  Last mit 24,4 s, Angabe der Kalibrierungs-Sitzung).

## par.7 Buendeln der Blattanfragen ueber Partien: GESCHLOSSEN (Nutzer 2026-12-08: *"ja schliessen"*)

Frage: lohnt es, die Blattanfragen der fuenf gleichzeitigen Partien in einem Sammel-Faden zu buendeln
(`net_batcher.rs`, fuer Arena und Gating per Nutzer-Entscheid aus)? Zwei Sonden, exklusiv vor w8:

- **Inferenz-Anteil a = 0,88.** n = 20 Partien (2 Bloecke) in der Bauform von w8 Seed 1, Grundmenge alle
  Netz-Aufrufe beider Seiten (981.357 Aufrufe, 1.947.039 Zeilen), Einheit Inferenz-Zeit je Prozess-CPU-Zeit, beide
  ueber alle Threads summiert (1.482,0 von 1.681,7 s). Die Arena buendelt schon 1,98 Zeilen je Aufruf und braucht
  761 us je Zeile. Artefakt `evaluations/artifacts/arena_inference_share_w8_s1.json`, Sonde
  `tools/probes/arena_inference_share_probe.py`.
- **Buendel-Kurve.** n = 600 Zustaende (493 Drafting, 107 Tiling), ein Thread, native Inferenz, Einheit us je
  Zustand: Batch 1 369, Batch 2 316, Batch 4 249, Batch 5 280, Batch 8 213, Batch 10 204. Artefakt
  `evaluations/artifacts/entity_infer_batch_curve_g2-b35s1_p2row_ep8.json`, Sonde
  `tools/probes/entity_infer_parity_bench.py --batch-sizes`.
- **Kennzahl:** f = 204 / 316 = 0,65 (Batch 10 gegen Batch 2), a x (1 - f) = 0,31, formal ueber der vorab genannten
  Bau-Schwelle 0,20.
- **Warum sie nicht traegt (HERLEITUNG, nicht gemessen):** f stammt von einem einzelnen Thread. Der Bestand rechnet
  fuenf Partien gleichzeitig mit 761 us je Zeile, auf der Wanduhr also rund 152 us je Zeile; ein einzelner
  Sammel-Faden mit Batch 10 kaeme auf 204 us und waere langsamer. Der Abstand 761 gegen 316 us (Faktor 2,4) ist
  dieselbe gegenseitige Bremsung wie in par.2 und par.6; Buendeln loest sie nicht.
- **Entscheid:** kein Bau. Damit sind alle drei Hebel zur Arena-Wanduhr vom 2026-12-08 geprueft (Seeds verteilen
  verworfen, `--parallel-blocks` par.6, Buendeln hier); offen bleibt nur die Ursachensuche nach par.1.

## par.8 Verdikt: UEBERHOLT (Nutzer 2026-12-21: *"ja, als überholt schließen"*)

Die Ursachensuche nach par.1 entfaellt. Grundlage:

- Alle drei Wege zu mehr Gleichzeitigkeit sind langsamer als nacheinander: zwei Aufrufe in einem Prozess 1,20 bis
  1,50 (par.2, je 10 Partien), zwei Prozesse 1,16 bis 1,20 (par.6, 20 Partien), zwei Bloecke exklusiv 1,35 bei
  2,59-facher CPU-Zeit (par.6, 40 Partien je Zelle); Buendeln der Blattanfragen geschlossen (par.7).
- Die Kandidaten auf Software-Ebene (rayon-Pools, geteilter Engine-Zustand, GIL, Nebenlast) sind ausgeraeumt (par.6).
  Uebrig bleiben geteilte Kerne unter AVX2 und Speicher bzw. Cache, beide hardwarenah und per Code kaum zu beheben.
- Obergrenze eines Erfolgs (HERLEITUNG, nicht gemessen): `sequential` belegt rund 4,5 von 6 Kernen (par.2), Luft
  also hoechstens rund 25 Prozent Durchsatz; die Messungen zeigen eher Saettigung.
- Folge: native Arenen bleiben `sequential`, fuenf gleichzeitige Partien. Ob dieselbe Maschinengrenze die
  Self-Play-Erzeugung (10 Threads auf 6 Kernen, 12 logischen Prozessoren) bremst, ist eine Frage an den Profil-Lauf
  von `PREREG_entity_generation_cost.md`, nicht an diese Prereg.
- Rueckbau: kein Knopf in einer Ausfuehrungsdatei zu entfernen; `--board-calls` bleibt in `tools/paired_gating.py`
  mit Bestandswert `sequential` in den Ketten (bleibt: der Schalter ist der dokumentierte Weg zum Vergleich), der
  Schalter `--parallel-blocks` kam nie nach `main` (par.6).

## Rueckbau 2026-12-28

Der in par.7 behandelte Weg, Blattanfragen ueber Partien zu buendeln (`net_batcher.rs`, `MOSAIC_INTERLEAVE_*`),
ist aus der Engine entfernt. Die Messungen bleiben.
