<!-- STATUS: OFFEN | Frage: Wie viel Wanduhr je Partie sparen zwei Umbauten am Rechenkern der eigenen Netz-Inferenz, die Paar-Kachel (gleiche Zahlen) und halb so grosse Gewichte (f16, gerundete Zahlen), in Self-Play und Arena? | Beleg: Paar-Kachel BESTANDEN und in der Linie (par.9): alle Vergleichspartien gleich, Arena 1,20-mal so schnell (7,79 auf 6,47 s je Partie), Self-Play CPU-Zeit 1,25-fach unter Nebenlast. f16 nicht gebaut, wartet auf das Tempo-Tor (par.6). -->
<!-- OFFEN: Wheel mit der Paar-Kachel installieren, vor der g5-Erzeugung; Self-Play-Tempo auf ruhiger Maschine nachmessen; f16 erst nach dem Tempo-Tor (par.6) -->
# Vorregistrierung: Rechenkern der Netz-Inferenz, Wanduhr je Partie

**Angelegt 2026-12-28, VOR jeder Aenderung an der Engine.** Anlass: mehr Partien je Rechenstunde.

## par.1 Ursache (am Code und an Artefakten geprueft 2026-12-28)

- `linear_forward` (`engine/src/entity_infer.rs:331`) rechnet vier Zeilen zusammen, Restzeilen einzeln. Zwei Zeilen lesen die
  Gewichte darum zweimal.
- Im Kopfteil (Schichten hinter den Tokens) ist die Zeilenzahl gleich der Batchgroesse. **95,0 Prozent der Netzaufrufe im Self-Play
  haben genau zwei Zeilen** (2.381.494 von 2.505.743; n 50 Partien, `selfplay_cost_profile_g4cost_S.json`), in der Arena 98,4
  Prozent (965.682 von 981.357; n 20 Partien, `arena_inference_share_w8_s1.json`). Der Token-Teil hat 36 Zeilen je Stellung, dort
  greift die Viererkachel schon.
- Self-Play, dieselbe Quelle: 4,24 s Wanduhr und 39,45 Thread-s je Partie, davon 29,24 Netz; 97.745 Netzzeilen je Partie, 299 us je Zeile.

## par.2 Nachbau ausserhalb der Engine, wiederholt 2026-12-28

Eigenes Programm, Ryzen 5 3600X (6 Kerne, 12 logische), Zufallsgewichte in den Schichtgroessen von g4-b20s1. Einheit us je Stellung und
Thread, NUR Kopfteil, Batch 2; Median von 5 Laeufen zu 0,5 s in wechselnder Reihenfolge, in Klammern Spanne.

| Threads | Netze | heute | Paar-Kachel (geplante Form) | Paar + f16 |
| --- | --- | --- | --- | --- |
| 1 | 1 | 91 (90-91) | 51 (51-51) | 54 (54-55) |
| 1 | 2 | 93 (91-96) | 52 (52-54) | 55 (55-56) |
| 5 | 1 | 102 (100-110) | 56 (55-61) | 61 (57-76) |
| 5 | 2 (Arena-Lage) | 156 (152-162) | 81 (69-93) | 62 (58-65) |
| 10 | 1 (Self-Play-Lage) | 162 (161-163) | 87 (86-87) | 114 (113-115) |
| 10 | 2 | 333 (301-358) | 238 (226-259) | 114 (113-115) |

- **Bitgleich:** 254.070 Ausgabewerte, 10 Schichtformen, Batch 1 bis 9, mit und ohne ReLU. Grund: je Zeile und Paneel bleibt die
  Reihenfolge der Additionen dieselbe, nur die Verschachtelung aendert sich.
- Eine fruehere Reihe (je Zelle ein Lauf) hatte bei 5 Threads und zwei Netzen 191 / 87 / 55. Die Zwei-Netze-Zellen streuen also.

**f16-Rundung am echten Netz** (`tools/probes/f16_weight_rounding.py`, Artefakt `f16_weight_rounding_g4-b20s2.json`; n 600 Stellungen aus
den g5-Probepartien, 444 Drafting und 156 Tiling; 12 Schichten des Kopfteils gerundet): Wert hoechstens 0,0005 daneben (Skala -1 bis 1),
Policy-Logits im Mittel 0,0006, hoechstens 0,035; der hoechste Policy-Eintrag wechselt in keiner der 600 Stellungen (ohne Zugmaske).

## par.3 Erwartung fuer ganze Partien (HERLEITUNG, vor der Messung)

- **Self-Play:** 97.745 Zeilen x 97,5 Prozent in Zweier-Aufrufen x 75 us = 7,1 von 39,45 Thread-s, also **rund 1,22-fach**
  (4,24 auf rund 3,5 s je Partie).
- **Arena:** g4-b04 gegen g4-b20 kostete 46,2 und 41,7 CPU-s je Partie (n 400 je Seed, t178 und t179). Mit 97.352 Zeilen je Partie (aus der
  w8-Arena uebertragen, Annahme) sind 75 us rund 7,3 s: **rund 1,2-fach**, mit der frueheren Reihe rund 1,3-fach.
- **f16 zusaetzlich zur Paar-Kachel in der Arena:** 19 bis 32 us je Zeile, **rund 5 bis 10 Prozent**. Im Self-Play mit einem Netz waere
  f16 langsamer als die Paar-Kachel allein.

## par.4 Bauplan Stufe 1: Paar-Kachel

1. **Kern:** in `linear_forward` zwischen Viererblock und Einzelzeilen eine Schleife fuer zwei Zeilen, `tile::<2, 2>`, Restpaneel
   `tile::<2, 1>`. Die Kachel ist schon allgemein geschrieben, sonst aendert sich nichts. Drei Zeilen laufen als 2 + 1. Kein Schalter, weil
   die Zahlen gleich bleiben; keine oeffentliche Signatur, also nichts in `engine/examples` und `engine/benches`.
2. **Dauerhafter Test:** Batch 1 bis 9 gegen dieselben Zeilen einzeln gerechnet, Vergleich der Bits (`to_bits`), ungerade Breiten, mit und
   ohne ReLU. Der bestehende Test prueft nur auf 1e-4.
3. **Werkzeug `dump_native_outputs_for_bit_comparison`:** rechnet heute Batch 1 und 8 und trifft die neue Kachel im Kopfteil nie. Es
   bekommt Batch 2 und 7 dazu, VOR dem Kernumbau, damit die Vorher-Datei entsteht.
4. **Version:** Stufe Patch. 2.0.1 steht schon unter "Unreleased", also kein weiterer Bump; eine Zeile in `CHANGELOG.md`.
5. **Test-Wheel in einen eigenen Ordner**, nicht installieren; die Messungen laden es ueber `PYTHONPATH`, wie `-EngineDir` in
   `entity_g4_cell_arena.ps1`. Installiert wird erst nach bestandener Abnahme. Laufende Erzeugungen auf anderen Maschinen behalten ihr Wheel
   bis zum Ende.

## par.5 Abnahme und Entscheidungsregel Stufe 1

| Schritt | Womit | Bestanden, wenn |
| --- | --- | --- |
| 1 Tests | `cargo test --release` | gruen |
| 2 Netzausgaben | Dump vorher/nachher, g4-b20s1 und g4-b20s2 | Dateien gleich |
| 3 Self-Play | `selfplay_cost_profile.py`, g4-b20s1 mit `g5_generation.spec.json`, 10 Threads, 50 Partien, Reihenfolge alt, neu, neu, alt, `--dump-records` | Records gleich (ohne `game_id`) |
| 4 Arena | 10 Paare g4-b04s2 gegen g4-b20s2, Form und Seed von t179, alt, neu, neu, alt; Vergleich mit `arena_load_bytecheck.py` | Partien gleich |
| 5 Anker | `verify_frozen_heuristic.py` gegen `hv1_wega` (Drift) und `hv1_anchor_seg2 --venv` (Konservierung) | beide GRUEN |

Der Anker spielt ohne Netz und sieht den Rechenkern nicht; den Kern pruefen die Schritte 1 bis 4. Schritt 3 und 4 laufen exklusiv.

**Kennzahl:** Wanduhr je Partie, Mittel der zwei alten durch Mittel der zwei neuen Laeufe, je fuer Self-Play und Arena. Alle Laeufe spielen
dieselben Partien; die Streuung zwischen den zwei gleichen Laeufen ist die Messunschaerfe und wird mitberichtet.

- **Irgendeine Abweichung in Schritt 1 bis 5:** nicht installieren, Ursache suchen, Bericht an den Nutzer.
- **Alles gleich, und mindestens eine der beiden Anwendungen wenigstens 5 Prozent schneller, keine langsamer als die Messunschaerfe:** in die
  Linie uebernehmen.
- **Sonst:** zuruecknehmen, der Code lohnt nicht. Die 5 Prozent sind eine Setzung.

Die sechs Standard-Kennzahlen entfallen: alle Arme spielen dieselben Partien.

## par.6 Stufe 2: halb so grosse Gewichte (f16), nur nach dem Tempo-Tor

**Tempo-Tor zuerst.** Prototyp im eigenen Ordner, nach uebernommener Stufe 1: Schritt 4 aus par.5 mit f16 gegen Paar-Kachel, CPU-Zeit je
NETZAUFRUF statt je Partie, weil die Partien auseinanderlaufen koennen. **Unter 10 Prozent weniger Zeit je Aufruf: verwerfen**, ohne
Kontroll-Arena. Nach par.3 ist das der wahrscheinlichere Ausgang.

**Bauform des Prototyps:**

- Knopf `MOSAIC_ENTITY_F16`, Default aus, nur exakt "1", in `knob_registry.rs` und `docs/knobs.md`, sichtbar in `engine_config_json`. Gilt fuer
  alle Netze des Prozesses. Bei fehlender Prozessor-Unterstuetzung (F16C) Abbruch mit Meldung statt stillem Rueckfall.
- Gerundet wird nur der Kopfteil, NACH dem Einfalten der BatchNorm. Kachel und Umwandlung in ein eigenes Modul.
- **Falle:** die Lade-Selbstpruefung erlaubt 0,001 Abweichung gegen tract (`net.rs`, `ENTITY_NATIVE_SELFCHECK_TOL`), gerundete Policy-Logits
  liegen bis 0,035 daneben. Die Pruefung laeuft darum auf den vollen Gewichten, erst danach wird umgewandelt; fuer die gerundete
  Fassung gibt es eine eigene Schranke.
- Default aus belegt durch die Schritte 1 bis 4 aus par.5 ohne den Knopf.

**Kontroll-Arena, nur wenn das Tor haelt:** dasselbe Netz g4-b20s2, eine Seite mit gerundeten, eine mit vollen Gewichten, 200 Paare je Seed, zwei
Seeds, Form des Champions. Ohne Engine-Knopf je Seite: die gerundete Seite ist ein ONNX mit eingefalteter, gerundeter BatchNorm. Aufloesung: Streuung
des Paarmittels 12,0 bis 13,2 Punkte (t178, t179, je 200 Paare), gepoolt SE hoechstens 0,63, kein Trainings-Seed-Anteil, da
dasselbe Netz. **Regel (Setzung):** 90-Prozent-Intervall der Margin ganz in +-2,0 Punkten: f16 darf in Arenen an; sonst bleibt es aus. Bei
wahrem Unterschied null besteht der Test in rund 87 Prozent der Faelle. Kosten rund zwei Stunden. Bericht mit den sechs Standard-Kennzahlen.

Danach duerfen Arenen mit und ohne f16 nicht innerhalb eines Vergleichs gemischt werden.

## par.7 Kosten Stufe 1 (HERLEITUNG aus gemessenen Laufzeiten)

Schritt 3 rund 4 x 212 s, Schritt 4 rund 4 x 180 s, Anker unter 1 Minute, dazu Tests und Wheel-Bau: rund eine Stunde Maschinenzeit.

## par.8 Reihenfolge der uebrigen Hebel

| Nr. | Hebel | Gewinn | Spielt gleich? | Vorschlag |
| --- | --- | --- | --- | --- |
| 1 | Paar-Kachel | rund 1,2-fach in Self-Play und Arena (HERLEITUNG) | ja | jetzt, vor der g5-Erzeugung |
| 2 | Leerlauf am Chunk-Ende | heute rund 7 Prozent (4,24 x 10 / 39,45 = 1,076); 100 statt 50 Partien je Chunk braechten grob die Haelfte | andere Seeds je Chunk, gleiche Regeln | im g5-Rezept pruefen, samt Zeitdeckel je Chunk |
| 3 | Policy-Kopf fuer die Gegnersicht weglassen (`net_mcts.rs`, `need_other_pass`: die Policy wird verworfen) | 1 bis 2 Prozent (HERLEITUNG) | ja | mit der naechsten Engine-Aenderung, eigener Bitvergleich |
| 4 | Arbeitsspeicher schneller stellen (nur der Nutzer, im BIOS) | ungemessen | ja | zwischen zwei Messreihen, danach Speichertest und Schritt 3 aus par.5 wiederholen |
| 5 | f16 in der Arena | 5 bis 10 Prozent (HERLEITUNG) | nein | nur ueber par.6 |
| 6 | Zusatzwert am Rundenende (`PREREG_bootstrap_value_removal.md`) | 8 Prozent je gewoehnlicher Partie | Partien nicht geprueft, Training aendert sich | vorerst nicht: der Nachweis kostet rund 12 Stunden |
| 7 | Suche bei klarem Zug frueher beenden (`PREREG_adaptive_sims.md`) | ungemessen, moeglicherweise der groesste | nein | eigener Versuch nach g5 |

Nicht erneut: GPU-Inferenz, Buendeln ueber Partien, weniger Sims als Playout Cap, int8 auf diesem Prozessor. Ohne Wirkung im Nachbau
(frueheres Ergebnis, nicht wiederholt): Nullen ueberspringen, Uebersetzen fuer genau diesen Prozessor.

## par.9 ERGEBNIS Stufe 1 (2026-12-29): bestanden

Freigabe Nutzer 2026-12-29. Verglichen wurden zwei Wheels aus demselben Quellstand, nur `linear_forward` verschieden (pyd alt `19ee2f78`, neu
`c72b03f8`), beide aus eigenen Ordnern geladen.

| Schritt | Ergebnis |
| --- | --- |
| 1 Tests | `cargo test --release` 570 gruen, 0 rot, 6 bewusst uebersprungen; darunter der neue Bit-Test |
| 2 Netzausgaben | g4-b20s1 und g4-b20s2, 64 Zeilen in Batch 1, 8, 2 und 7: Dateien gleich |
| 3 Self-Play | 8 Laeufe zu 50 Partien (zwei Reihen alt, neu, neu, alt), je 10.253 Records: alle gleich |
| 4 Arena | 4 Laeufe zu 20 Partien: alle GLEICH zur Referenz t179 |
| 5 Anker | Drift GRUEN gegen `hv1_engine2` (1.755 Schritte), Konservierung `hv1_anchor_seg2` GRUEN (1.763 Schritte) |

**Berichtigung zu Schritt 5:** par.5 nennt `hv1_wega` als Drift-Referenz. Die ist seit Engine 2.0 ueberholt: alter und neuer Stand weichen dort mit
demselben Befund ab (Schritt 1051). Gueltig ist `hv1_engine2`.

**Tempo:**

| Anwendung | alt | neu | Faktor |
| --- | --- | --- | --- |
| Arena, s je Partie, n 20 je Lauf | 7,61 / 7,98 | 6,49 / 6,45 | **1,20** |
| Self-Play, s je Partie, Reihe 1, n 50 je Lauf | 4,39 / 3,68 | 3,25 / 3,65 | 1,17 (GEBREMST) |
| Self-Play, s je Partie, Reihe 2 | 6,15 / 4,17 | 3,59 / 4,70 | 1,25 (GEBREMST) |
| Self-Play, CPU-s je Lauf, beide Reihen | 1.778 / 1.626 / 2.258 / 1.877 | 1.401 / 1.459 / 1.542 / 1.650 | 1,25 |

Die Self-Play-Wanduhr streut zwischen gleichen Laeufen um 12 bis 38 Prozent; neben beiden Reihen wurde im selben Ordner gearbeitet, die Bedingung
"exklusiv" war also nicht erfuellt. Die Richtung steht (in der CPU-Zeit liegt jeder der vier neuen Laeufe bis auf einen Fast-Gleichstand, 1.650 gegen
1.626, unter allen alten), die Hoehe rund 1,2 ist fuer das Self-Play vorlaeufig. **Regel par.5 erfuellt:** alles gleich, Arena deutlich ueber 5 Prozent und
ausserhalb ihrer Streuung, Self-Play nicht langsamer.

Artefakte: `kernel_pair_20261229_summary.json`, `kernel_pair_20261229_rep2_summary.json`, `kernel_pair_20261229_arena_*.json`,
`anchor_drift_kernel_pair_engine2_20261229.json`, `anchor_conservation_kernel_pair_20261229.json`; Werkzeug `tools/probes/wheel_ab_wallclock.py`.

**Folge fuer par.8:** "Nicht erneut: GPU-Inferenz, Buendeln ueber Partien" gilt nicht mehr, Nutzer 2026-12-29; weiter in
`PREREG_gpu_selfplay_collector.md`.
