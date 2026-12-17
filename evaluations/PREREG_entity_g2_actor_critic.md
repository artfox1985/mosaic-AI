<!-- STATUS: ENTSCHIEDEN | Frage: Bringt es Spielstaerke, wenn Policy und Wert je ihren besten Stand aus zwei fertigen Netzen haben (g2-b30: Policy von g2-b25, alles andere von g2-b28, kein Training)? | Beleg: GEWINN nach der Leseregel: gepoolt gegen g2-b28 Margin +1,31 (z +2,25), gegen g2-b25 +6,00 (z +9,27), je 80 Bloecke; die Schwelle gegen g2-b28 ist knapp genommen, die Seeds tragen ungleich (par.1, "VERDIKT"). -->
# Entity-Linie g2: Akteur und Kritiker aus zwei fertigen Netzen (Arm g2-b30)

## par.0 Herkunft

Ausgelagert am 2026-12-08 aus `PREREG_entity_g2_window.md` par.5b (Absatz "g2-b30: Akteur und Kritiker aus zwei
fertigen Netzen" samt "ERGEBNIS Seed 1" und "ERGEBNIS Seed 2 und VERDIKT gepoolt") (Nutzer 2026-12-08: *"ja, lagere die grossbloecke auch aus"*). Der Text ist
woertlich verschoben; neu sind nur dieser Vorspann und die Ueberschrift. Die Zeile g2-b30 der Armtabelle bleibt im
g2-Fenster und verweist hierher. Bezeichnungen wie im Herkunftstext: "Stammdatei" und "Haupt-Prereg" meinen `PREREG_entity_search_generations.md`;
Absatzverweise ohne Dateinamen ("par.5b", "par.9", "Absatz oben", "Absatz ... unten") meinen das g2-Fenster
`PREREG_entity_g2_window.md`, soweit der Absatz nicht in dieser Datei steht.

## par.1 Registrierung, Ergebnisse und Verdikt

**g2-b30: Akteur und Kritiker aus zwei fertigen Netzen (Auftrag des Koordinators 2026-12-04 im Namen des Nutzers;
registriert VOR dem Lauf; Werkzeuge gebaut 2026-12-04, nichts gemessen):**
- **Anlass:** der Wert-Brier ist nach Epoche 1-2 am besten und verfaellt danach, die Policy erreicht ihr Minimum erst
  in Epoche 7; beide teilen einen Rumpf. g2-b25 (Epoche 7) verlor gegen g2-b01, g2-b28 (Epoche 2) nicht (Absaetze
  "ERGEBNIS Arena g2-b25 gegen g2-b01" und "ERGEBNIS Arena g2-b28 gegen g2-b01", `PREREG_entity_g2_carrier_mask_arena.md` par.3 und par.4); ein neuer Wertkopf auf dem spaeten
  Rumpf (g2-b10, g2-b26) brachte in der Arena nichts. Geprueft wird hier ohne Training, ob die Trennung von Akteur
  (Policy) und Kritiker (Wert) Spielstaerke bringt.
- **Netz g2-b30sN:** ein ONNX mit zwei vollstaendigen Entity-Netzen nebeneinander, `policy` aus g2-b25sN, alle anderen
  Ausgaenge (`value`, `value_p`, `value_eu`, Margin-Logits, A1-Bloecke, `points`, `opp_points`) aus g2-b28sN, Blattwert
  `eu` wie bei den Einzelexporten. Export `tools/export_actor_critic_onnx.py` (nutzt den Exportweg von
  `export_onnx.py`, Herkunft mit SHA256 in `.onnx.sources.json`), Spec = Spec von g2-b28sN (hashgleich zu g2-b25sN und
  g2-b26sN, geprueft 2026-12-04 an g2-b28sN/g2-b26sN; die Kette prueft b25 gegen b28 vor dem Start). Geprueft
  2026-12-04: beide Checkpoint-Familien haben Flachbreite 890, Planes 79 Kanaele, d_model 48, Policy 415; A1 aendert
  nur die Rundenbloecke (g2-b28s1 gegen `alphazero_g2-b25s1_p_ep2.pth`: alle 65 gemeinsamen Tensoren bitgleich).
- **Inferenzpfad: tract auf BEIDEN Seiten, nicht nativ.** Die native Entity-Inferenz erkennt ein Netz am Initializer
  `conv.pos` (`engine/src/entity_infer.rs` `onnx_is_entity`) und liest benannte Gewichte eines einzigen Netzes; im
  zusammengesetzten Graphen heissen sie `actor.*`/`critic.*` (HERLEITUNG aus der torch-Namensgebung, die Paritaet
  prueft die Ablehnung). Mit `MOSAIC_ENTITY_NATIVE=1` fiele g2-b30 still auf tract zurueck (`engine/src/net.rs`
  `build_entity_native` gibt `None`), die Einzelseite liefe nativ. Ein nativer Pfad fuer zwei Teilnetze waere eine
  Engine-Aenderung (Wheel-Bau, Anker-Invarianz, Nutzer-Entscheid) und ist NICHT gebaut. Die Kette setzt
  `MOSAIC_ENTITY_NATIVE=0`. Folge: diese Arenen sind mit den nativen Arenen der Linie nicht direkt gepaart; tract und
  nativ duerfen je Ausgabewert bis 1e-3 abweichen (Lade-Selbstpruefung, `net.rs` ENTITY_NATIVE_SELFCHECK_TOL).
- **Paritaet VOR der Arena** (`tools/probes/actor_critic_parity.py`, tract ueber `mosaic_rust.onnx_eval`, 120
  Zustaende aus `data/selfplay_v35-b16-policy-s400_*.pkl`, Toleranz 1e-3 je Ausgabewert): Policy gleich dem
  Arena-ONNX von g2-b25sN, Wertzeile und `points` gleich dem von g2-b28sN, tract gleich PyTorch; Gegenprobe, dass
  Policy von g2-b28sN und Wert von g2-b25sN abweichen; die native Inferenz muss das ONNX ablehnen. Rot heisst: keine
  Arena, Log melden.
- **Native Inferenz fuer das zusammengesetzte Netz (Nutzer 2026-12-04, zu den Arena-Kosten ueber tract: *"bau was
  eigenes als tract"*; Engine-Aenderung auf Anweisung, IN ARBEIT, nicht gebaut):** geplante Bauform: der native Lader
  liest die beiden Netze aus den Initializern `actor.*` und `critic.*` desselben ONNX, rechnet den Kritiker wie ein
  Einzelnetz und ersetzt nur die Policy durch die des Akteurs; der Pfad fuer Einzelnetze bleibt unveraendert. Vor dem
  ersten Einsatz: `cargo test --release`, Wheel-Bau, Anker-Invarianz Zug fuer Zug (`/mosaic-anchor-invariance`) und
  Paritaet nativ gegen PyTorch (`tools/probes/actor_critic_native_parity.py`), alles in einem Fenster ohne Messlauf.
  Die g2-b30-Arenen BEIDER Seeds laufen wie registriert ueber tract zu Ende (Seed 2 nach dem Wheel-Neubau weiter mit
  `MOSAIC_ENTITY_NATIVE=0`), damit die vier Arenen denselben Inferenzpfad haben; nativ spielt erst g2-b34.
- **Lesegrenze (Nutzer 2026-12-04, waehrend der ersten Arena, vor jedem Ergebnis: *"genau derselbe aufbau ist es
  nicht. das ist ein zusammengestoppeltes netz"*):** g2-b30 ist KEIN Zwei-Tuerme-Training. Beide Teile sind Netze, die
  mit gemeinsamem Rumpf auf Policy UND Wert trainiert wurden; keiner ist auf seine Rolle allein optimiert (eigene
  Epochenzahl, eigenes Rezept, eigene Breite). Gewinnt g2-b30, ist das eine untere Schranke fuer getrennte Tuerme.
  Gewinnt es nicht, ist damit nur gezeigt, dass DIESE spaete Policy mit DIESEM fruehen Wert nicht besser spielt;
  die Frage, ob eigens trainierte Tuerme tragen, bleibt offen und braucht einen eigenen Arm (Nutzer-Entscheid).
- **Bauform:** je Seed zwei gespiegelte Arenen, Kette `tools/chains/entity_g2_b30.ps1`: (1) A = g2-b28sN, B = g2-b30sN
  (nur die Policy verschieden: Epoche 7 statt 2 bei gleichem Wert); (2) A = g2-b25sN, B = g2-b30sN (nur Wert, `points`
  und `opp_points` verschieden). Je Arena feste 200 Paare mit mitgeschriebenem SPRT (`--fixed-length`, H1 0,65), @400
  beide Seiten, c_puct 1,5, Blockgroesse 5 (40 Bloecke je Seed), Basis-Seed 20263101, eigene Specs,
  `--log-games`, `--no-promote-winner`, 14 Threads.
- **Entscheidungsmetrik:** je Arena Margin B minus A (Punkte je Partie; Grundmenge Paare der Arena; Block-SE aus
  Bloecken zu 5 Paaren), je Seed (40 Bloecke) und gepoolt ueber beide Seeds (80 Bloecke), mit z und 95-%-KI. Siege und
  Block-z der Siegquote werden mitberichtet, entscheiden aber nicht.
- **Leseregel (gepoolt, je Arena):**
  - **Gewinn:** gegen g2-b28 z >= 2 UND gegen g2-b25 z >= 2. Die Trennung bringt Staerke ueber beide Einzelstaende.
    Folgefrage (Wert-Gradient vom Rumpf abklemmen, zwei Tuerme im Training) oeffnet sich NUR als Nutzer-Entscheid,
    nichts davon wird aus diesem Ergebnis heraus gebaut oder gestartet.
  - **Null:** gegen g2-b28 |z| < 2. Die spaete Policy bringt auf dem fruehen Wert keine nachweisbare Staerke; die Linie
    "Akteur und Kritiker trennen" ist damit GESCHLOSSEN (neue Arme dieser Linie nur mit neuer Registrierung).
  - **Schaden:** gegen g2-b28 z <= -2. Die Policy der Epoche 7 schadet selbst auf dem Wert der Epoche 2; Linie
    geschlossen wie bei Null.
  - **Gemischt:** gegen g2-b28 z >= 2, gegen g2-b25 aber z < 2: kein Gewinn, Befund an den Nutzer.
  - Die Arena gegen g2-b25 allein beantwortet die Wertfrage bei fester spaeter Policy (traegt der fruehe Wert die
    spaete Policy?); sie wird immer mitberichtet. "KI enthaelt 0" ist kein Nachweis von Gleichheit, die Breite des KI
    steht dabei.
- **Dazu die sechs Kennzahlen** (`CLAUDE.md`), je Seite und Seed, als Differenz A minus B mit 95-%-KI ueber die Paare:
  Reihenfuellung, Spalten (voll, max. Hoehe, >= 3 / >= 4), Strafleiste, Plattenpunkte je Kriterium, eigene Punkte,
  Margin (`arena_column_probe.py`, `plate_points_from_arena.py`, `per_pair_scores`), dazu Tiling-Punkte und
  Rundenstrafen wie bei g2-b28. Hinweis ohne Entscheid: gleiche Paarnummern und Basis-Seed wie die Arenen gegen g2-b01
  erlauben einen Blick je gemeinsamem Block, wegen des anderen Inferenzpfads aber schwaecher als dort.
- **Voraussetzung, Stand 2026-12-04 (geprueft per Dateiliste `models/`):** `alphazero_g2-b28sN.pth`,
  `alphazero_g2-b28sN_leafeu.onnx` und `g2-b28sN.spec.json` liegen auf der Hauptmaschine; von g2-b25 liegen nur die
  Epochen-Checkpoints `_p_ep1..8`, NICHT der Arena-Stand mit A1 (`alphazero_g2-b25sN.pth`, `_leafeu.onnx`,
  `g2-b25sN.spec.json`). Der liegt auf der zweiten Maschine (A1 dort gelaufen, `round_block_posttrain_g2-b25sN.json`,
  Basis `_p_ep7`). Die Kette haelt ohne diese Dateien an; ein lokaler Nachbau per A1 waere nicht bitgleich (g2-b26:
  Bloecke reproduzieren A1 nur bis Brier-Differenzen unter 1e-5) und ist nicht vorgesehen.
- UNGEPRUEFT bis zum Lauf: dass tract den zusammengesetzten Graphen laedt und die Kernausgaenge per Name findet
  (Paritaet); ob die Suche `points`/`opp_points` ueberhaupt liest (die Spec setzt `score_utility_c` 0); Dauer. Anhalt
  (HERLEITUNG, keine Planungsgroesse): Netz-Aufruf Entity einthreadig tract 530 us gegen nativ 215 us bei Batch 1
  (`docs/measured_runtimes.md`, Zeile g1k), g2-b30 rechnet zwei Netze je Blatt; die nativen Arenen g2-b28 gegen
  g2-b01 brauchten 5,82 / 5,86 s je Partie bei 14 Threads. Die Arenen hier werden deutlich laenger dauern.
- **ERGEBNIS Seed 1 (2026-12-04; EIN Seed, das Verdikt der Leseregel gibt es erst gepoolt ueber beide Seeds).**
  Quellen: `evaluations/artifacts/paired_g2-b28s1_vs_g2-b30s1_s20263101_fixed200.json`,
  `paired_g2-b25s1_vs_g2-b30s1_s20263101_fixed200.json`, dazu `plate_points_b30_*`, `arena_columns_b30_*` und die
  Rundenlesung `arena_round_breakdown_b30_s1.json`. Je Arena n = 200 Paare = 400 Partien = 40 Bloecke zu 5 Paaren,
  Grundmenge alle Partien der Arena. Margin = Punkte B minus Punkte A je Partie, Mittel ueber Blockmittel, z aus der
  Block-SE (`arena_round_breakdown.py`, Zeile "Endstand").
  - **Arena (1), A = g2-b28s1 (nur die Policy verschieden): kein Unterschied.** Margin B minus A +0,74, z +0,98.
    Siege 205:195 fuer g2-b28s1 (Paare 50 / 45 / 105 geteilt, McNemar p = 0,68). Punkte 55,99 gegen 56,73,
    Strafleiste 8,93 gegen 9,21, Spalten >= 4 je Partie 2,31 gegen 2,35, volle Spalten 0,953 gegen 0,950; je
    Kriterium kein Paar-KI ohne 0 (am naechsten Spezialfelder A minus B -0,62 [-1,26; +0,01], 89 Paare).
    **Je Runde:** Margin kumuliert ohne Endwertung nach R1 bis R5 +0,22 (z +2,03) / +0,60 (+2,24) / +1,29 (+2,69) /
    +0,97 (+1,49) / +0,32 (+0,47); g2-b30s1 liegt bis R3 vorn und gibt den Vorsprung in R4 und R5 ab (Rundensaldo
    R4 -0,32, R5 -0,65; Rundenstrafe in R4 +0,53, z +2,30). Endwertung +0,42 (z +1,20).
  - **Arena (2), A = g2-b25s1 (nur der Wert verschieden): g2-b30s1 klar vorn.** Margin B minus A +5,30, z +5,58.
    Siege 242:158 (SPRT-Schranke H0 schon bei Block 8 gekreuzt; fuer diese Richtung nicht ausgelegt). Punkte 53,66
    gegen 58,96, Strafleiste 9,75 gegen 8,88, Spalten >= 4 je Partie 2,21 gegen 2,44, volle Spalten 0,920 gegen
    1,000. Plattenpunkte: Eckplatten A minus B -0,96 [-1,74; -0,18] (68 Paare), Aeussere Felder -0,48 [-0,76;
    -0,21] (89 Paare), die uebrigen Kriterien mit 0 im KI. **Je Runde:** Margin kumuliert ohne Endwertung -0,24
    (z -2,29) / +0,15 (+0,43) / +2,65 (+3,84) / +5,23 (+6,38) / +4,47 (+5,09); der Vorsprung entsteht in R3 und R4
    (Rundensaldo +2,50, z +5,26, und +2,58, z +4,42), R5 gibt 0,76 zurueck (z -1,45). Er kommt aus dem Legen:
    Tiling-Punkte Summe +5,26 (z +8,26), im Drafting vollgemachte Musterreihen +0,97 je Partie (z +9,60), gelegte
    Steine +0,91 (z +10,48). Endwertung +0,83 (z +2,08).
  - **Lesung bis hierher (HERLEITUNG, ein Seed):** der fruehe Wert (Epoche 2) traegt die spaete Policy deutlich
    besser als der spaete Wert; die spaete Policy bringt auf dem fruehen Wert nichts Nachweisbares. Das passt zur
    Richtung "Null" der Leseregel, entschieden ist es erst mit Seed 2.
  - **Laufzeit:** Arena (1) 10.379 s Wanduhr, 48.832 s CPU; Arena (2) 10.493 s Wanduhr, 49.215 s CPU; je 14 Threads,
    25,95 bzw. 26,23 s je Partie (tract, zwei Netze je Blatt).
  - **Berichtigung:** der Zwischenstand von Arena (1) nannte hier zunaechst "Margin +1,48, Paar-KI [-2,16; +5,12]".
    Das war die Zeile "marge" von `plate_points_from_arena.py` (eigene minus gegnerische Punkte, als Differenz
    zwischen den Seiten doppelt gezaehlt), nicht die registrierte Groesse. Punkte B minus A sind +0,74.
  - **Nebenlast:** waehrend Arena (2) lief einmal ein kurzes Python-Skript des Koordinators (Lesen des Artefakts
    von Arena (1), Dauer ungemessen, geschaetzt unter 1 s). Records nicht auf Auffaelligkeiten geprueft ueber die
    Bilanz-Waechter hinaus (Seitenzuordnung und Bilanz 400/400 in beiden Arenen).
- **ERGEBNIS Seed 2 und VERDIKT gepoolt (2026-12-05).** Quellen: `paired_g2-b28s2_vs_g2-b30s2_s20263101_fixed200.json`,
  `paired_g2-b25s2_vs_g2-b30s2_s20263101_fixed200.json`, `plate_points_b30_*s2*`, `arena_columns_b30_*s2*`, Rundenlesung
  je Seed und gepoolt `arena_round_breakdown_b30_vs_b28_pooled.json` und `arena_round_breakdown_b30_vs_b25_pooled.json`
  (alle unter `evaluations/artifacts/`). Je Arena n = 200 Paare = 400 Partien = 40 Bloecke zu 5 Paaren; gepoolt 400
  Paare = 800 Partien = 80 Bloecke. Margin = Punkte B minus A je Partie, Mittel ueber Blockmittel, z aus der Block-SE
  (`arena_round_breakdown.py`, Zeile "Endstand"). Seitenzuordnung und Bilanz in allen vier Arenen 400/400.
  - **Seed 2, Arena (1), A = g2-b28s2:** Margin +1,89, z +2,12. Siege 224:176 fuer g2-b30s2 (Paare 40 / 64 / 96
    geteilt, McNemar p = 0,024). Punkte 55,66 gegen 57,55, Strafleiste 8,89 gegen 8,89, volle Spalten 0,998 gegen
    1,065, Spalten >= 4 je Partie 2,32 gegen 2,35, >= 3: 3,25 gegen 3,33, Reihenfuellung (Summe) 17,96 gegen 18,10. Je
    Kriterium (A minus B, Paar-Mittel und SE, nur beidseitig aktive Paare): Vertikale Reihen -0,86 (SE 0,69, 61
    Paare), Spezialfelder -0,37 (SE 0,40, 89 Paare), die uebrigen betragsmaessig unter 0,4; keines ueber 2 SE.
    Je Runde: Margin kumuliert ohne Endwertung -0,10 / +0,12 / +0,22 / +0,84 / +1,44 (z +1,87), Endwertung +0,45
    (z +1,25); anders als Seed 1 entsteht der Vorsprung hier in R4 und R5. Tiling-Punkte Summe +1,58 (z +2,23), davon
    horizontal +1,12 (z +3,02).
  - **Seed 2, Arena (2), A = g2-b25s2:** Margin +6,69, z +7,64. Siege 255:145 (Paare 29 / 84 / 87). Punkte 52,88 gegen
    59,58, Strafleiste 10,36 gegen 9,06, volle Spalten 0,875 gegen 1,087, Spalten >= 4 je Partie 2,15 gegen 2,44,
    Reihenfuellung 17,46 gegen 18,63. Je Kriterium: Vertikale Reihen -1,95 (SE 0,70, 61 Paare), Aeussere Felder -0,35
    (SE 0,15, 89 Paare), die uebrigen unter 2 SE. Je Runde: Margin kumuliert -0,27 (z -2,03) / -0,22 / +2,29 / +5,22 /
    +5,52 (z +7,64), Rundensaldo R3 +2,52 (z +5,74) und R4 +2,92 (z +4,87); Endwertung +1,17 (z +3,37).
  - **Gepoolt gegen g2-b28 (80 Bloecke): Margin +1,31, z +2,25.** Margin kumuliert ohne Endwertung +0,06 / +0,36 (z
    +1,97) / +0,76 (z +2,31) / +0,90 (z +1,81) / +0,88 (z +1,71), Endwertung +0,44 (z +1,74). Tiling-Punkte Summe
    +1,23 (z +2,50), davon horizontal +0,84 (z +3,16); im Drafting weniger Zuege in Reihe 4-6 in R2 (-0,12, z -3,41).
  - **Gepoolt gegen g2-b25 (80 Bloecke): Margin +6,00, z +9,27.** Margin kumuliert -0,25 (z -3,03) / -0,03 / +2,47 /
    +5,22 / +5,00 (z +8,80), Rundensaldo R3 +2,51 (z +7,81), R4 +2,75 (z +6,61), Endwertung +1,00 (z +3,79);
    Tiling-Punkte Summe +5,29 (z +10,61). In R1 liegt g2-b30 in beiden Seeds leicht zurueck.
  - **VERDIKT nach der Leseregel: GEWINN** (gegen g2-b28 z +2,25 >= 2 UND gegen g2-b25 z +9,27 >= 2). Die Trennung
    von spaeter Policy und fruehem Wert bringt Staerke ueber beide Einzelstaende.
  - **Wie fest das ist:** die Schwelle gegen g2-b28 ist knapp genommen, und die Seeds tragen ungleich (Seed 1 +0,74,
    z +0,98; Seed 2 +1,89, z +2,12); der Rundenverlauf des Vorsprungs ist zwischen den Seeds verschieden (Seed 1 bis
    R3, Seed 2 ab R4). Gegen g2-b25 ist der Befund in beiden Seeds gleich gross und gleich gelagert (R3 und R4, aus
    dem Legen). Die Leseregel "Null" (|z| < 2 gegen g2-b28), nach Seed 1 die erwartete Richtung, ist gepoolt NICHT
    erfuellt.
  - **Folge:** die in der Leseregel genannte Folgefrage (zwei Tuerme im Training) ist vom Nutzer schon entschieden und
    freigegeben (`PREREG_entity_shared_base_towers.md` par.5, 2026-12-04); g2-b35 laeuft.
  - **Laufzeit Seed 2:** Arena (1) 10.206,8 s Wanduhr, 84.896,5 s CPU; Arena (2) 9.974,0 s, 84.866,3 s CPU; je 14
    Threads, `--board-calls parallel`, 25,52 bzw. 24,94 s je Partie; GEBREMST (daneben GPU-Training g2-b31 bis 23:25).
  - **Nebenlast Seed 2:** neben den Arenen liefen mehrere kurze Python- und Grep-Aufrufe des Koordinators
    (Manifest-Lesungen, Index-Generator) und durchgehend das GPU-Training. Bloecke 1 und 2 von Arena (1) sind danach
    exklusiv und unter Build-Last Feld fuer Feld gleich reproduziert (`arena_load_bytecheck_*.json`); die uebrigen
    Bloecke sind nicht einzeln nachgeprueft.

## Nachtrag 2026-12-17 (Audit Prereg gegen Code)

Der Bau fuer g2-b30 (Export `tools/export_actor_critic_onnx.py`, nativer Pfad `load_actor_critic` in `engine/src/entity_infer.rs`) steht inzwischen im Baum; der Vermerk "IN ARBEIT, nicht gebaut" in par.1 ist ueberholt.
