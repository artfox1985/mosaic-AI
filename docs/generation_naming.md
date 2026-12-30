# Benennung der Generationen (damit der Off-by-one nicht wiederkehrt)

**Kanonischer Ort seit 2026-08-28** (aus STATUS.md entflochten, Nutzer-Hinweis:
STATUS ist kein Langzeitgedaechtnis); Herkunft der Inhalte: STATUS-Stand
2026-08-28. Wer aendert, aendert HIER -- STATUS.md verweist nur noch.

**Die Regel: ein Fenster vN traegt die Partien von Champion v(N-1).** Beleg:
das v22-Fenster enthielt `v21wdl`-Partien (Generator = v21-Champion, alte
Tabelle in `PREREG_v22_window.md`).

Daraus folgt das Muster:

| | |
| --- | --- |
| Self-Play des Champions v(N-1) | fuellt **das vN-Fenster** |
| daraus trainiert | **das vN-Netz** |
| dessen Self-Play | fuellt **das v(N+1)-Fenster** |

**Der haeufige Fehler** ist, das Self-Play, das vN fuettert, "vN-Self-Play" zu
nennen. Es ist das **v(N-1)**-Self-Play. Am 2026-08-25 einmal passiert und in
zwei Preregs korrigiert.

**Sonderfall heuristischer Erzeuger:** ein Fenster kann statt von einem
Champion von einer Heuristik gefuellt werden (so beim v22-Fenster: Erzeuger
ist die Heuristik `hv2`, kein Netz). Die Zaehlung aendert sich dadurch
nicht -- benannt wird das Fenster nach dem Netz, das AUS ihm entsteht.

**Dateinamen folgen dem Erzeuger, nicht der Zielgeneration**: die Partien von
`v18_best` heissen `v18_*`. Beides zusammen ist die Stelle, an der der
Off-by-one entsteht.

## `v22-b03` bleibt UNBELEGT -- die b-Serie hat eine Luecke (Nutzer 2026-08-30)

Die laufende Kette ist `v22-b01, b02, b04, b05, b06` -- **b03 fehlt und
wird nicht nachbesetzt.** Der Name war fuer den Surprise-Weighting-Arm
(`PREREG_policy_surprise_weighting.md`) reserviert; dessen
Entscheidungsmass verlangt aber Policy-Ziele aus einer SUCHE, nicht aus
dem Lehrer -- die gibt es erst mit dem v23-Fenster. **Der Arm heisst
darum `v23-b03`, sobald er faellt.**

Merkregel daraus: ein reservierter Name gehoert der GENERATION, in der
der Arm tatsaechlich faehrt, nicht der, in der die Idee registriert
wurde. Wer eine Luecke in einer b-Serie findet, sucht hier nach ihrer
Begruendung statt nach verlorenen Modellen.

## Der v23-Zyklus ist vorab benannt (Nutzer 2026-08-31)

| Arm | Was |
| --- | --- |
| `v23-b01` | Warmstart aus den v22-b05-Self-Plays (Standardrezept) |
| `v23-b02` | **Kaltstart** -- oeffnet das Rumpfbreiten-Fenster (`PREREG_capacity_sim_frontier.md` par.9); b01 gegen b02 misst nebenbei Warm- gegen Kaltstart auf DEMSELBEN Fenster, was nie gemessen wurde |
| `v23-b03` | Ueberraschungs-Gewichtung (`PREREG_policy_surprise_weighting.md` par.4a) -- der oben reservierte Name, jetzt belegt |
| `v23-b04` | **vorregistriert** (Nutzer 2026-08-31): Kaltstart mit ANDERER Rumpfbreite, der eigentliche Frontier-Punkt (`PREREG_capacity_sim_frontier.md` par.10). Welcher Zweig verbreitert wird, ist offen -- `hidden_size` geht ohne Bau, der Conv-Zweig braucht erst Flags und eine Checkpoint-Ableitung |
| `v23-b05` | **Relabel-Arm** (nachgetragen 2026-09-01, gefahren 2026-09-01): dieselben Fensterdateien wie b01, die 200 Policy-Dateien durch hv2-lehrer-relabelte Kopien ersetzt (`PREREG_reanalyze_label_depth.md` par.A1). b04 blieb unbelegt (Zweig-Entscheid offen), darum die Luecke |
| `v23-b06` | **Kaltstart mit dem b01-Rezept** (`PREREG_capacity_sim_frontier.md` par.14, gefahren 2026-09-02): trennt Startgewicht von Lernraten-Rezept. Ergebnis: 0,18 volle Spalten, 65:95 gegen b01 -- der Kaltstart ist die Ursache, die Linie traegt das Spaltenwissen |
| `v23-b07` | **Reanalyze-Arm** (`PREREG_reanalyze_label_depth.md` par.A4, eingetaktet 2026-09-02): dieselben Partien wie b01, Draft-Policy-Ziele mit dem Generator selbst bei 400 Sims nachgerechnet; b05 war der Lehrer-Relabel, b07 ist Reanalyze im engeren Sinn. Ergebnis (par.A5, 2026-09-03): 75:85 gegen b01, 0,445 volle Spalten gegen 0,515, Orakel knapp vorn -- keine Staerke, weniger Spalten; b01 bleibt Generator |
| spaeter | **Arm K** (Bootstrap-Kohaerenz, `MOSAIC_BOOTSTRAP_COHERENCE=sum1`): bewusst NACH b04 eingetaktet (Nutzer 2026-08-31), weil er als einziger Arm alle Cache-Bloecke entwertet. Nummer folgt der Ausfuehrungsreihenfolge |

Der Zuschnitt steht VOR dem ersten Lauf, damit die Namen nicht nachtraeglich
vergeben werden -- die b03-Luecke oben ist genau daraus entstanden.

## Heuristik-Varianten heissen `hv1` / `hv2` (Nutzer-Anweisung 2026-08-28)

Die Heuristik-Varianten hiessen bis zum 2026-08-28 `v1` und `v2huelle`. Das
kollidierte mit der Netz-Zaehlung (`v21`, `v22`) und passte nicht zum
Korpus-Tag `selfplay_hv2_*`. Seither gilt durchgaengig **`h` = Heuristik**:
`v1` -> **`hv1`**, `v2huelle` -> **`hv2`**; die Artefaktverzeichnisse heissen
`models/frozen_heuristics/hv2_generator`, `.../hv3_generator` und
`.../hv1_anchor_seg2` (der aktive Anker seit 2026-09-12, bis 2026-12-19
`hv4_anchor`). Das urspruengliche `hv1_anchor` ist am 2026-09-13 geloescht
worden und liegt nur noch in restic.

**Eine neue hv-Nummer gibt es NUR fuer ein neues Rezept** (Nutzer-Anweisung
2026-12-19). Die Nummer benennt die Heuristik-Variante (`HeuristicVariant` in
`engine/src/mcts.rs`), nicht das Wheel und nicht den Einfriertag. Dasselbe
Rezept auf einem anderen Wheel ist dieselbe Nummer; eingefrorene Artefakte
heissen `<rezept>_<zweck>`, und wo dasselbe Rezept mehrfach eingefroren ist,
unterscheidet der Zweck-Teil (Leitersegment, Wheel-Stand). Bestand nach der
Umbenennung am 2026-12-19:

| Neu | Alt | Rezept | Was |
| --- | --- | --- | --- |
| `hv1_anchor_seg2` | `hv4_anchor` | hv1 | Elo-Anker Segment 2 (Wheel mit Phantom-Fix A2, eingefroren 2026-09-12); Register-Knoten `Heuristik_hv1_anchor_seg2`, Alt-Knoten `Heuristik_hv4_anchor` per `ANCHOR_ALIASES` gefaltet |
| `hv1_wega` | `hv5_anchor` | hv1 | hv1 auf dem Weg-A-Wheel (eingefroren 2026-12-19), kein aktiver Anker; Drift-Referenz bis 2026-12-28 |
| `hv1_engine2` | neu | hv1 | **Drift-Referenz der lebenden Heuristik seit 2026-12-28** (Engine 2.0.0, Nutzer: "Ja, neu einfrieren"), kein Elo-Anker. Gegen `hv1_wega` ist die Drift seit der Korrektur des Runde-5-Loesers (`d9e80110`) erwartbar ROT |
| `hv2_generator`, `hv3_generator` | unveraendert | hv2, hv3 | Erzeuger-Artefakte |

`hv4`/`hv5` waren nie eigene Rezepte. **Nicht umgeschrieben** (wie bei
hv1/hv2): Preregs, `archive/`, `CHANGELOG.md`, Mess-Artefakte, bestehende
Zeilen in `elo_history.csv`, abgeschlossene Ketten-Berichte. Dort steht
`hv4_anchor` fuer `hv1_anchor_seg2` und `hv5_anchor` fuer `hv1_wega`.

**Der Live-Code kennt nur die neuen Namen** -- `hv1` ist der einzige spielbare
Wert, ein Alt-Name ist ein harter Fehler mit Hinweis (`lib.rs`,
`net_mcts.rs::from_spec_file`). Die Alt-Namen leben nur noch an ZWEI Stellen:
in historischen Dokumenten (Preregs, `archive/`, bestehende Zeilen in
`elo_history.csv` -- die werden NICHT umgeschrieben) und in
`tools/frozen_name_dialect.py`. Dort sitzt die Uebersetzung an der
Prozessgrenze: die Wheels der beiden am 2026-08-26 eingefrorenen Artefakte
kennen nur `v1`/`v2huelle`, also uebersetzt der Treiber beim Sprechen mit
ihnen zurueck -- deterministisch am Manifest-Feld `name_dialect`
(`"hv"` = neues Wheel, fehlend/`"legacy"` = altes), NICHT per stillem zweitem
Versuch. Neu eingefrorene Artefakte schreiben `name_dialect: "hv"`.

**Nomenklatur der Trainingsarme** (Nutzer 2026-08-28): fortlaufend `vNN-bMM`
wie die v21-b-Serie, also `v22-b01`, `v22-b02`, ... Folgearme reihen sich
hinten ein.

## Konkrete Kette der laufenden Kampagne (Stand 2026-08-28)

Seit 2026-08-28 wird auch die konkrete Kette HIER gefuehrt (Nutzer-Entscheid);
wer eine Generation abschliesst, zieht diese Tabelle nach.

| | |
| --- | --- |
| `hv2`-Korpus (fertig, 24.000 Partien) | **das v22-Fenster** -- Erzeuger ist die Heuristik `hv2`, kein Champion |
| daraus trainiert (Kaltstart, Arme `v22-b01`/`v22-b02`) | **v22-Netz** |
| dessen Self-Play (12.000 Partien) | fuellt **das v23-Fenster** |
| daraus trainiert (Arme `v23-b01`/`b02`/`b03`/`b05`) | **v23-Netz**; bester Stand `v23-b01_brierbest` (Tor 1 und Tor 2 bestanden, 2026-08-31) |
| dessen Self-Play (12.000 Partien, `selfplay_v23-b01-*`) | fuellt **das v24-Fenster** (`PREREG_v24_window.md` par.6, hv2-Anteil unveraendert) |
| daraus trainiert: `v24-b01` (Standard), `v24-b02` (lambda 0,7), `v24-b03` (Seeding-Schwarm); dazu drei Such-Knoepfe ohne Training (Margen-Saettigung, Risiko-Utility, Gelaender) -- `PREREG_v24_window.md` par.8 | **v24-Netz** |
| Champion der Generation: `v24-b07` (dasselbe Netz wie `v24-b06`, nur andere Spec: Huellenform 2 und K5) | **v24-Netz**, Elo 1311 |
| dessen Self-Play (12.004 Partien, `selfplay_v24-b07-*`) | fuellt **das v25-Fenster** (`PREREG_v25_window.md` par.1) |
| daraus trainiert: `v25-b01` (Warmstart, Spec unveraendert) | **v25-Netz**, Champion seit 2026-09-08, Elo 1376 |
| dessen Self-Play (`selfplay_v25-b01-policy`, `-value-tempc`, `-value-excursion`) | fuellt **das v26-Fenster** (`PREREG_v26_window.md` par.1) -- noch nicht erzeugt |

Zuschnitt des v23-Fensters ist seit 2026-08-25 festgelegt
(`PREREG_v23_window.md`): 29.450 Partien, davon 12.000 aus dem v22-Self-Play
(4.000 Sockel + 8.000 Schwarm `--value-only`) und 17.450 aus hv2 (6.550
rotieren aus). Beides ist seit 2026-08-31 ERLEDIGT: Rotation seed-gezogen
(20260920, `data/window_v23_hv2.txt`), Traeger-Manifest mit 380 Eintraegen
(`data/policy_carrier_manifest_v23.json`, `PREREG_v23_window.md` par.2a).
Dieser Absatz stand bis zum 2026-09-01 auf dem Stand vom 2026-08-30.

## Reservierte Namen fuer v26 (Generationswechsel 2026-09-09)

Die Erzeugung schreibt drei Klassen, benannt nach ihrem GENERATOR `v25-b01`
(Regel am Dateikopf: Dateinamen folgen dem Erzeuger): `selfplay_v25-b01-policy_*`,
`selfplay_v25-b01-value-tempc_*`, `selfplay_v25-b01-value-excursion_*`. Die Befehle stehen
woertlich in `PREREG_v26_window.md` par.7, die Seeds sind 20260911 / 20260912 / 20260913.

**Trainingsarme: `v26-b01` aufwaerts.** Weil die Spec bis v27 eingefroren ist
(`PREREG_v25_window.md` par.18), unterscheiden sich die Arme nur im Trainingsrezept, nicht
in Knoepfen -- ein Knopf-Suffix ist in v26 also nicht zu erwarten.

## Gemessene Identitaet bekommt eine eigene Nummer (Nutzer-Anweisung 2026-09-07)

Ein Champion ist Modell PLUS Spec. Wer an einem von beiden etwas aendert (auch nur ein
Spec-Feld bei bytegleichen Gewichten), erzeugt einen ANDEREN Spieler und gibt ihm eine eigene
`vN-bXX`-Nummer (Entity-Linie: `gN-bXX`). Die bestehende Entitaet bleibt unangetastet. Die neue
ist selbsttragend: eigene Modelldatei (bytegleiche Kopie, Hash geprueft) und eigene Spec; KEINE
eigene `.pth`, wenn nicht trainiert wurde. Pruefung vor jeder Spec-Aenderung an einem gemessenen
Artefakt: steht der Name schon als Beleg irgendwo (Elo-Knoten, Prereg, Arena-Artefakt)? Dann
neue Nummer, alte Datei zurueck auf den Messzustand, Verweise in den Erzeugungsbefehlen
nachziehen.

Anlass: Huellenform 2 und K5 wurden direkt in `models/v24-b06_brierbest.spec.json` geschrieben;
der Name hing an einem Elo-Knoten und an jedem Messartefakt, der veraenderte Spieler gewann rund
54 Prozent gegen den gemessenen (Quelle: Nutzer-Bericht 2026-09-07, nicht neu nachgemessen,
ungeprueft). Aufgeloest als `v24-b07` (Tabelle oben, "Champion der Generation: `v24-b07`").

## Champion-Namen bleiben reine `vN-bXX` (Nutzer-Anweisung 2026-09-06, 20:40)

Der Champion vom 2026-09-04 hiess `v23-b01_k3p10` (Netz plus Knopf-Suffix), und die
Promotion vom 2026-09-06 hat das Muster als `v24-b06_k3p10` fortgeschrieben. Nutzer,
woertlich: *"Bleib bei reinem vN-bXX."* Ab jetzt:

* **Modell-, Spec- und Artefaktnamen tragen KEINEN Knopf-Suffix.** Der Champion heisst
  `v24-b06`; seine Such-Knoepfe stehen in `models/v24-b06.spec.json`, nirgends im Namen.
  `models/champion.txt` traegt den reinen Namen.
* **Elo-Knoten duerfen einen Knopf-Zusatz tragen**, weil das Register Knoten als
  `Name@Sims` fuehrt und dasselbe Netz mit und ohne Knopf zwei verschieden starke Spieler
  sind (b06: 1261 ohne, 1309 mit K3-P). Der Zusatz ist eine Messgroesse des Registers,
  kein Name des Netzes; die `knobs`-Spalte traegt die Spec.
* `_best` / `_brierbest` sind Checkpoint-Auswahlen von train.py (Rezeptbestandteil
  `--select-by-brier`), keine Knopf-Suffixe; das Champion-Modell `alphazero_<name>.onnx`
  ist die gewaehlte Auswahl (fuer v24-b06: `_brierbest`, Epoche 4).

## v28 (reserviert 2026-09-10, Generationswechsel Schritt 6)

Self-Play-Klassen nach dem Generator: `selfplay_v27-b01-policy_*`, `-value-tempc_*`,
`-value-excursion_*` (Seeds 20260917 / 20260918 / 20260919, `PREREG_v28_window.md` par.5).
Trainingsarme: **`v28-b01`** (Rezept unveraendert, Warmstart `v27-b01_brierbest`, Seed 20260937)
und **`v28-b02`** (Variante B: Merkmale aus dem Record-Feld `dome_pool_view`, sonst wie b01,
gleicher Seed). Weitere Arme ab `v28-b03` nur mit eigener Registrierung. Kein Knopf-Suffix
im Namen (Regel oben).

## v30 (reserviert 2026-09-18, Abschlussgeneration)

**Generator ist `v29-b11`** (Champion-Entscheid 2026-09-18, 10:05: `v29-b09` mit auf 414
gepolstertem Policy-Kopf und 888er Eingang, ohne Training; `PREREG_minimal_strength_core.md`
10.15). Die Klassen heissen damit `selfplay_v29-b11-policy_*`, `-value-tempc_*`,
`-value-excursion_*` (Seeds 20260930 / 20260931 / 20260932, `PREREG_v30_window.md` par.5,
Kette `tools/night_v30_generate.sh`). Trainingsarm:
**`v30-b01`** (v30-Rezept im KALTSTART: b03-Rezept mit `--moon-loss-weight 0`,
`--ownership-weight 0`, OHNE `--endgame-head`, `--opp-points-head` bleibt, INPUT_SIZE 888,
NUM_ACTIONS 414, KEIN `--load`; Seed 20260945, Fenster `data/window_v30.txt`, Kette
`tools/night_v30_chain.sh`; STATUS Abschnitt 4, `PREREG_v30_window.md` par.4/par.6).
Tor 1 gegen den Champion `v29-b09`, zwei Seeds a 200 Paare (20261300 / 20261301).
**`v30-b02`** (WARMSTART von `v29-b09_brierbest` auf demselben Fenster, sonst rezeptgleich zu
`v30-b01`: gleicher Monolith `data/.cache_ec851c536ffd.h5`, gleiche Fensterliste, gleicher Seed
20260945, gleicher Val-Pool, gleiche Tor-1-Seeds 20261300/20261301 gegen denselben Gegner).
Reserviert 2026-09-19 auf Nutzer-Entscheid *"ja mach mir einen zweiten arm"*; Zweck ist die
Zerlegung des b01-Buendels auf GENAU EINEN Faktor, den Start (`PREREG_v30_window.md` par.4/par.8
Punkt 2). Kette `tools/night_v30_b02.sh`.

**Weitere Arme ab `v30-b03` nur mit eigenem Nutzer-Entscheid** (v30+-Regel: die
Abschlussgeneration bekommt nur noch Rezept-Knoepfe, keine neuen Bauvorhaben; STATUS
Abschnitt 6 Punkt 18/20). Kein Knopf-Suffix im Namen (Regel oben).

## v29 (reserviert 2026-09-11, Generator eingesetzt 2026-09-13)

**Generator ist `v28-b02`** (Promotion 2026-09-12); die Klassen heissen damit
`selfplay_v28-b02-policy_*`, `-value-tempc_*`, `-value-excursion_*` (Seeds
20260920 / 20260921 / 20260922, `PREREG_v29_window.md` par.5). Erzeugt seit 2026-09-13 12:08,
alle drei bei 100 Sims. Trainingsarm:
**`v29-b01`** (Rezept unveraendert, Warmstart `v28-b02_brierbest`, Seed 20260941) und
**`v29-b02`** (Ablation der Spezialfeld-Kanaele 77/78, sonst wie b01, gleicher Seed;
Nutzer-Entscheid 2026-09-11, `PREREG_v29_window.md` par.6).
**`v29-b03`** (Sicht-Arm: Encoder-Abschnitt 16 mit P.3 Ziehserie, P.7 Phasenaufloesung, P.9
Turm je Farbe, P.11 Chip-Anzahl, P.12 Designs fremder Bloecke, P.13 Blocktiefe, P.14 Tiling-Sperre, P.15 Startspieler, sonst wie b01; Nutzer-Eintaktung 2026-09-13,
`PREREG_stack_top_feature.md` par.13, `PREREG_v29_window.md` par.6c). **INPUT_SIZE 794**
(entschieden 2026-09-13, `PREREG_stack_top_feature.md` par.16: die 18 Design-Bits bleiben
draussen, weil die Vorderseiten der gezogenen Platten erst nach dem Aufhoeren bekannt sind).
Weitere Arme ab `v29-b12` nur mit eigener Registrierung. Kein Knopf-Suffix im Namen (Regel oben).

**Reserviert 2026-10-01 (Generationswechsel v33 -> v34):**
**`v34-b01`** (Grundarm der Generation v34 auf dem v34-Fenster, `PREREG_v34_window.md` par.1/par.6;
Generator der Erzeugung ist `v33-b01_brierbest`, eingefroren unter `models/frozen_champions/v33-b01` (am 2026-10-03 geloescht, restic `4c985a1f`),
Rolle generator, KEIN Champion). Fensterzuschnitt in b04-Form: die ganze v34-Erzeugung plus aus G-1
(`v32-b01-*`) und G-2 (`v31-b01-*`) NUR die Policy-Traeger. Seed **20260961**, Val-Pool
`^selfplay_v33-b01-`. Die Erzeugungsdateien heissen nach dem GENERATOR: `selfplay_v33-b01-policy_*`,
`selfplay_v33-b01-value-wegc_*`, `selfplay_v33-b01-value-excursion_*` (Rezept
`models/v34.recipe.json`). Die Trainings-Arme E2 und E4 (`PREREG_v34_window.md` par.3) bekommen
`v34-b02` / `v34-b03` erst mit ihrer Registrierung; weitere Arme nur mit eigener Registrierung.
**Klassen-Umbenennung, freigegeben 2026-10-01** (Nutzer: *"value-deviate ist freigegeben"*): die
Weg-C-Klasse heisst ab der Erzeugung NACH v34 **`value-deviate`** (passt zum Flag `--deviate-prob`
und zur Log-Marke `[deviate]`). Bis einschliesslich der v34-Erzeugung heisst sie `value-wegc`
(Dateien `selfplay_v32-b01-value-wegc_*`, `selfplay_v33-b01-value-wegc_*`); beide Namen meinen
dieselbe Klasse, Fenster- und Val-Muster muessen beide kennen. Das v34-Rezept wurde NICHT
umbenannt, weil es waehrend der laufenden Erzeugung je Klasse frisch gelesen wird.

**Reserviert 2026-09-25 (Generationswechsel v32 -> v33):**
**`v33-b01`** (erster Arm der Generation v33 auf dem v33-Fenster; Generator der Erzeugung ist
`v32-b01_brierbest`, der amtierende Champion -- v32 hatte EINEN Arm). Fensterzuschnitt nach der
Rotationsregel: neu `v32-b01`, G-1 `v31-b01`, G-2 `v30-b02`; `v29-b11` ist am 2026-09-25 mit
Freigabe geloescht. Seed **20260957**, Val-Pool `^selfplay_v32-`.
**Neue Klassen-Endung `value-tempc-nohull`** fuer Schwarm a, der ab v33 ohne Huellenknopf laeuft
(`PREREG_geometric_envelope.md` par.14d); vom Nutzer am 2026-09-25 bestaetigt
(`PREREG_v33_window.md` par.6). Die Endung ist ein KLASSEN-Name, kein Knopf-Suffix am Arm (Regel
oben bleibt).
**`v33-b02`** (registriert 2026-09-25, `PREREG_v33_window.md` par.6a): dasselbe Rezept wie b01,
Fenster OHNE den Schwarm aus G-1 und G-2 (rund 2.001 statt 2.947 Dateien); A/B gegen b01, entscheidet
das v34-Fenster, nicht den v33-Champion. **`v33-b03`** (registriert 2026-09-26, `PREREG_v33_window.md` par.6b): Fenster von b01 oder b02
(je nach b02-Ergebnis) plus 4.000 zusaetzliche Schwarm-Partien vom Generator `v32-b01`, Seed
20260945, neue Klasse **`value-wegc`** (Dateien `selfplay_v32-b01-value-wegc_*`): Sockel-Einstellung
(argmax plus genau eine Weg-C-Abweichung) mit `--value-only`. Weitere Arme ab `v33-b04` nur mit eigener Registrierung.

**Reserviert 2026-09-22 (Generationswechsel v31 -> v32):**
**`v32-b01`** (erster Arm der Generation v32 auf dem v32-Fenster; Generator der Erzeugung ist
`v31-b01_brierbest`, der amtierende Champion -- v31 hatte EINEN Arm, damit greift
"Generator = bester Stand von N-1" ohne die Konkurrenzregel aus `generation_loop.md`).
Fensterzuschnitt nach der Rotationsregel: neu `v31-b01`, G-1 `v30-b02`, G-2 `v29-b11`;
`v28-b02` ist am 2026-09-22 mit Freigabe geloescht. Seed **20260953** (Vierer-Schritt: v30
20260945, v31 20260949), Val-Pool `^selfplay_v31-`. **Rezept, Startgewicht und die Dosis der
Rueckgabe-Streuung sind NICHT entschieden** -- sie gehoeren in par.6 der v32-Fenster-Prereg,
vor den Start. Weitere Arme ab `v32-b02` nur mit eigener Registrierung.

**Reserviert 2026-09-19 (Generationswechsel v30 -> v31):**
**`v31-b01`** (erster Arm der Generation v31 auf dem v31-Fenster, 2.947 Dateien, Seed 20260949,
Val-Pool `^selfplay_v30-`; **WARMSTART von `v30-b02_brierbest`**, sonst v30-Rezept. Der Kaltstart
ist in v30 einfaktoriell widerlegt: 404:396 kalt gegen 443:297 warm bei sonst gleichem Fenster,
Monolith, Seed und Rezept, `PREREG_v30_window.md` par.9). Ein zweiter Arm `v31-b02` braucht einen
ANDEREN Faktor als den Start und eine eigene Registrierung; die Kaltstart-Frage ist beantwortet.

**Gemessen, aber ohne Leiterknoten war lange `v30-b01`** -- die beiden Tor-1-Kanten sind am
2026-09-19 nachgetragen. Regel dazu: ein Arm, der ein Tor gefahren hat, bekommt seinen Knoten,
auch wenn er nicht Champion wird (Praezedenz `v29-b03`, `v29-b07`).

**Reserviert 2026-09-18 (Nutzer-Entscheid "ja nimm es so in die kette auf",
`PREREG_minimal_strength_core.md` par.10.12):**
**`v29-b11`** (KEIN Trainingsarm: `v29-b09_brierbest` mit auf 414 gepolstertem Policy-Kopf und 888er Eingang,
ohne Training; Generator der v30-Erzeugung nach A/B gegen b09 und Record-Stichprobe. Reserviert 2026-09-18, 10:05,
Nutzer "Weiter mit a und b09"; `PREREG_minimal_strength_core.md` 10.15. b10 = b07 gepolstert bleibt Kostentor-Artefakt.)

**`v29-b10`** (KEIN Trainingsarm: `v29-b07_brierbest` mit auf 414 GEPOLSTERTEM Policy-Kopf --
acht Nullzeilen plus Bias -- und auf 888 gepolstertem Flach-Eingang, ohne einen
Trainingsschritt. Werkzeug `tools/pad_policy_head_export.py`, Abnahme
`tools/night_v30_wheel_acceptance.sh`. Eigene Nummer, weil ein Champion Modell PLUS Spec ist
und eine gemessene Entitaet nie nachtraeglich geaendert wird
(Abschnitt "Gemessene Identitaet bekommt eine eigene Nummer"). Vorgesehen als GENERATOR der v30-Erzeugung; die
Tore sind das Kostentor gegen 12,0 s je Partie und das A/B gepolstert gegen ungepolstert,
Marge 5 Prozentpunkte.)

**Reserviert 2026-09-17 (Nutzer: "v29-b09 nehmen wir ebenfalls mit", `PREREG_minimal_strength_core.md` par.10.7):**
**`v29-b09`** (das v30-Rezept auf dem v29-Fenster: b03 mit `--moon-loss-weight 0`, `--ownership-weight 0` und
OHNE `--endgame-head`, opp_points bleibt; INPUT_SIZE nach dem b07-Verdikt 884 oder 794. Tor 1 gegen b03, zwei
Seeds a 200 Paare; Kandidat fuer die Champion-Kanten. Kette `tools/night_v29_b09_v30_recipe.sh`.)

**Reserviert 2026-09-17 (Nutzer-Auftrag "pack die tendenziell am wenigsten tragenden koepfe in ein
paket zusammen", `PREREG_minimal_strength_core.md` par.10.4):**
**`v29-b08`** (Zweierpaket der am wenigsten tragenden Koepfe: wie b03, aber `--ownership-weight 0`
und OHNE `--endgame-head`; opp_points und moon wie b03. Erste Kette auf dem Cache-Schluessel mit
Formel-Version und `MOSAIC_FEATURES_FROM_RUST=1`, Bloecke und Monolith neu. Gegen b03, zwei Seeds
a 200 Paare, Marge 5 Prozentpunkte; `PREREG_minimal_strength_core.md` par.10.4, Fahrplan 36e,
Kette `tools/night_v29_b08_head_pair.sh`; reserviert 2026-09-17.)

**Reserviert 2026-09-17 (Nutzer-Auftrag "fahr die sonde und variante c",
`PREREG_round_transition_search_sampling.md` par.18):**
**`v29-b07`** (Variante C, Encoder-Seite der Tiling-Sicht: Abschnitt 17 mit je Spieler 36
Zellen "wird im Tiling dieser Runde gefuellt" und 9 Slots "wird vollendet", aus der Projektion
des bestehenden Tiling-Loesers; sonst wie b03). **INPUT_SIZE 884** (794 + 90; keine
Punkt-Skalare, Nutzer-Einwand 2026-09-17: `estimated_score` traegt sie schon). Bezugspunkt von
Tor 1 ist b03.

**Reserviert 2026-09-16 (Nutzer-Entscheid, `PREREG_minimal_strength_core.md` par.10):**
**`v29-b06`** (Minimalkern: wie b03, aber `--moon-loss-weight 0`, `--ownership-weight 0`, ohne
`--opp-points-head`, ohne `--endgame-head`; Bezug b03, Nichtunterlegenheit 5 Prozentpunkte; nach
Variante B, Fahrplan 36a).

**Reserviert 2026-09-15 (Nutzer-Entscheid, `PREREG_moon_stack_order.md` par.12.1):**
**`v29-b04`** (wie b03, Trainingsziel des `moon`-Kopfs = gespielte Reihenfolge statt des
No-Op-Rundenloeser-Ziels, `--moon-target-source played`, eigener Fenster-Schluessel) und
**`v29-b05`** (wie b03, `--moon-loss-weight 0`, Ablation des Kopfs; laeuft auf b03s Monolith).
Bezugspunkt beider Tore ist b03.

## Entity-Linie: `gN-bXX` fuer jedes gespeicherte Modell (Nutzer-Anweisung 2026-12-02)

Nutzer, woertlich: *"Es wird jedes trainierte/gespeicherte Modell mit dem suffix angepasst"* und
*"benenn alles um"*; Vorbild v34/v35 (`v35-b16`). Seitdem gilt:

* **Jedes trainierte oder gespeicherte Modell der Entity-Linie heisst `gN-bXX`**, fortlaufend in der
  Reihenfolge der Ausfuehrung, ohne Praefix und ohne Parameter im Namen (kein `entity-`, kein
  `lam03`, kein `-s1`; ab g2 Seed-Suffix `sN`, Abschnitt unten). Dateien `models/alphazero_gN-bXX*.pth/.onnx`, Manifest
  `manifest_train_gN-bXX_*.json`. `gN` ist das Fenster, auf dem trainiert wurde (Regel oben: das
  g1-Fenster traegt Tessa- und v34-Partien, alles darauf Trainierte ist `g1-bXX`).
* **Auch ein Nachtraining ist ein eigenes Modell** und bekommt eine eigene Nummer (A1 auf `g1-b55` =
  `g1-b57`). Ein Export (z.B. `_leafeu.onnx`) ist kein neues Modell, er traegt den Namen seines
  Checkpoints. `_epN`, `_best`, `_brierbest` sind Checkpoint-Auswahlen wie bisher.
  Vor jedem `--name` die naechste freie Nummer aus der Armtabelle der Fenster-Prereg ziehen und
  den Arm dort im selben Zug eintragen; eine Prereg-Zeile "ohne eigene Nummer" hebt die
  Namensregel nicht auf (Vorschlag aus Memory-Bericht 1, Prereg-Praxis nicht gegengelesen).
* **Anzeigename des Champions:** `g3-b18s2_leafeu` heisst in der GUI **Sumsi** (Nutzer
  2026-12-18, `PREREG_entity_g4_experiment_plan.md` Absatz 8; das Artefakt
  `models/frozen_champions/g3-b18s2` ist seit 2026-12-24 geloescht, restic `bb27f71a`); Tessa bleibt der Anzeigename von `v35-b16`.
* **Die Spec heisst nach dem Modell** (`models/gN-bXX.spec.json`), wie `models/v35-b16*.spec.json`.
* **Umbenennung am 2026-12-02** fuer den ganzen Bestand, nummeriert nach dem Zeitstempel des
  Trainings-Manifests (A1-Saves ohne Manifest nach Dateizeit), Werkzeug
  `tools/rename_model_version.py`: Checkpoint und Manifest tragen den neuen Namen in `version` und
  den alten in `renamed_from`. Nachgezogen wurden Rezepte, Ketten, Werkzeug-Defaults, Rust-Testpfade
  und die Remote-Anleitung. **Nicht umgeschrieben** (wie bei hv1/hv2): Preregs, Mess-Artefakte,
  `elo_history.csv`, `arena_trends.csv`, Partiedateien und Versionsnamen schon erzeugter Partien
  (z.B. `selfplay_lam03a1s2-*`, `selfplay_g1k-*`). Alte Namen dort loest diese Tabelle auf.

| Neu | Alt | Neu | Alt |
| --- | --- | --- | --- |
| `g1-b01` | `entity-s1-fs_2d-seed2` | `g1-b28` | `entity-marginmixsub4-s1` |
| `g1-b02` | `entity-s1-fs_entity-seed5` | `g1-b29` | `entity-marginmixsub4-s2` |
| `g1-b03` | `entity-g1` | `g1-b30` | `entity-marginmixqr-s1` |
| `g1-b04` | `entity-g1k` | `g1-b31` | `entity-marginmixqr-s2` |
| `g1-b05` | `entity-g1k-ab` | `g1-b32` | `entity-marginmixq4r-s1` |
| `g1-b06` | `entity-lamA-s1` | `g1-b33` | `entity-marginselfregheads-s1` |
| `g1-b07` | `entity-lamB-s1` | `g1-b34` | `entity-marginselfregheads-s2` |
| `g1-b08` | `entity-lamC-s1` | `g1-b35` | `entity-marginselfregrounds-s1` |
| `g1-b09` | `entity-lamD-s1` | `g1-b36` | `entity-marginselfregrounds-s2` |
| `g1-b10` | `entity-lamE-s1` | `g1-b37` | `entity-marginrblocksleaf-s1` |
| `g1-b11` | `entity-lamA-s2` | `g1-b38` | `entity-marginrblocksleaf-s2` |
| `g1-b12` | `entity-lamB-s2` | `g1-b39` | `entity-marginrblocksfeed-s1` |
| `g1-b13` | `entity-lamC-s2` | `g1-b40` | `entity-marginrblocksfeed-s2` |
| `g1-b14` | `entity-lamD-s2` | `g1-b41` | `entity-marginvw01-s1` |
| `g1-b15` | `entity-lamE-s2` | `g1-b42` | `entity-marginvw01-s2` |
| `g1-b16` | `entity-marginrest-s1` | `g1-b43` | `entity-marginvw05-s1` |
| `g1-b17` | `entity-marginrest-s2` | `g1-b44` | `entity-marginvw05-s2` |
| `g1-b18` | `entity-marginend-s1` | `g1-b45` | `entity-marginvw005-s1` |
| `g1-b19` | `entity-marginend-s2` | `g1-b46` | `entity-marginvw005-s2` |
| `g1-b20` | `entity-marginmixflat-s1` | `g1-b47` | `entity-marginvw10-s1` |
| `g1-b21` | `entity-marginmixflat-s2` | `g1-b48` | `entity-marginvw10-s2` |
| `g1-b22` | `entity-marginmixE-s1` | `g1-b49` | `entity-marginlam03-s1` |
| `g1-b23` | `entity-marginmixE-s2` | `g1-b50` | `entity-marginlam03-s2` |
| `g1-b24` | `entity-marginsub4-s1` | `g1-b51` | `entity-marginlam07-s1` |
| `g1-b25` | `entity-marginsub4-s2` | `g1-b52` | `entity-marginlam07-s2` |
| `g1-b26` | `entity-marginsub16-s1` | `g1-b53` | `entity-marginlam03a1-s1` |
| `g1-b27` | `entity-marginsub16-s2` | `g1-b54` | `entity-marginlam03a1-s2` |

Danach, ohne Altnamen (Buchung der offenen Rundenabrechnung, Stammdatei par.6c):

| Name | Was |
| --- | --- |
| `g1-b55` | Basis-Training lam03 mit Buchung, Seed 1 (kurz `entity-marginlam03booked-s1`) |
| `g1-b56` | dasselbe, Seed 2 |
| `g1-b57` | A1-Nachtraining auf `g1-b55` |
| `g1-b58` | A1-Nachtraining auf `g1-b56` |

Lesehilfe zu den alten Namen: `g1-b03` ist das Netz der ersten Entity-Generation ("g1"), `g1-b04`
"g1k", `g1-b54` (vorher `lam03a1-s2`) der Erzeuger-Kandidat fuer g2 nach M3.

## Self-Play-Klasse der Wuerfel-Eroeffnung heisst `-dice` (Nutzer-Anweisung 2026-12-03)

Nutzer: *"kleine namenskonvention fuer das naechste selfplay: -dice-v2-r1 wird nur zu -dice-"*. Ab der naechsten
Erzeugung heisst die Klasse mit der Wuerfel-Eroeffnung (`PREREG_asymmetric_selfplay.md` par.5d ff., Wuerfel nur
Runde 1) `policy-dice` statt `policy-dice-v2-r1`, die Vergleichsklasse ohne Weg C entsprechend `policy-dice-nodev`;
Dateien `selfplay_<Erzeuger>-policy-dice_*`. Der Code wertet den Klassennamen nicht aus (geprueft 2026-12-03, Grep
ueber `*.py`, `*.rs`, `*.ps1`, `*.sh`: Treffer nur in Kommentaren, Ketten, Tests und Fensterlisten); das Verhalten
steht in der Rezeptklasse. **Nicht umbenannt** werden schon erzeugte Partien und die Rezepte, aus denen sie stammen
(`selfplay_g1-b58-policy-dice-v2-r1_*`, `models/entity_g2_generation*.recipe.json`), wie bei der Modell-Umbenennung
oben.

## Seeds desselben Arms: Suffix `sN` (Nutzer-Anweisung 2026-12-03, ab g2)

Nutzer: *"dann machen wir bei gleichem netz aber anderem seed g2-b01s1"*. Ab g2 bekommt ein ARM (gleiches Netz,
gleiches Rezept, gleiches Fenster) EINE Nummer `gN-bXX`; seine Trainings-Seeds unterscheiden sich nur am Suffix:
`g2-b01s1`, `g2-b01s2` (Seed 1 bzw. 2, ohne Bindestrich). Die Nummern folgen damit der Armtabelle
`PREREG_entity_g2_window.md` par.5b. Das ersetzt fuer Seeds die Regel "jedes gespeicherte Modell eine eigene
fortlaufende Nummer" (in g1: Seed 1 = `g1-b55`, Seed 2 = `g1-b56`) und die Vorgabe "kein `-s1` im Namen"; g1 wird
nicht umbenannt. **Neu gefasst am selben Tag** (Nutzer 2026-12-03: *"jeder arm bekommt eine b nummer, das
nachtraining mit den seeds bekommt dann den s suffix. dann bleibt es konsistent"*; ersetzt *"nachtraining wird dann
g2-b01"*): das A1-Nachtraining ist Teil des Standardrezepts jedes Arms (Training auf dem Fenster, dann A1), kein
eigener Arm. `gN-bXXsN` ist das FERTIGE Modell nach A1; der Seed gilt fuer die ganze Kette. Der Checkpoint vor A1
ist ein Zwischenstand mit Datei-Suffix `_p` (Nutzer 2026-12-03: *"nenn in _p. das reicht"*), z.B.
`alphazero_g2-b01s1_p.pth`, wie `_epN` keine eigene Nummer. Jedes Modell traegt das Seed-Suffix, auch wenn ein Arm
nur einen Seed hat; ein Name ohne `sN` bezeichnet den Arm als Ganzes, kein Modell. (Abweichung von g1: dort bekam
A1 eine eigene Nummer, A1 auf `g1-b55` = `g1-b57`.) Stufen eines Sweeps sind eigene Arme mit
eigener Nummer, keine Buchstaben (Nutzer 2026-12-03: *"die lambda stufen bekommen eigene b nummer"*): lambda 0,15 /
0,5 / 0,7 = `g2-b08` / `g2-b17` / `g2-b18`, hinten angehaengt, damit die schon vergebenen Nummern bleiben. Gepruefte Stelle: kein Regex in `tools/`, `engine/py/`, `train.py`, `self_play.py`,
`server.py` zerlegt Modellnamen nach `bXX` (Grep 2026-12-03, nicht erschoepfend fuer Rust).

## g4 (reserviert 2026-12-20, Generationswechsel g3 -> g4)

* **Erzeugung:** Self-Play-Dateien heissen nach dem Erzeuger (`g3-b31s1-{policy,dice-v2-r1,excursion}`, ebenso
  `g3-b31s2-*`; `models/entity_g4_generation.recipe.json`). Probe- und Pruefklassen tragen `-probe` bzw.
  `-bitcheck` und schreiben in eigene Ordner (`data/probe_g4_*`), nie in den data-Glob.
* **Trainings:** `g4-b01` bis `g4-b09` mit Seed-Suffix `sN`, vergeben 2026-12-23 nach
  `PREREG_entity_g4_experiment_plan.md` par.12: b01 Grundzelle, b02 Lernplan, b03 Lernplan mit Lehrerstufe (bedingt), b04
  Kaltstart 2 Schichten, b05 Kaltstart 4 Schichten, b06 Weg C W+, b07 Weg C W-, b08 Korpus ohne ST warm, b09 Korpus ohne ST
  kalt. Lambda-Sweep (`PREREG_entity_g4_lambda_sweep.md`): b10 bis b13. b14 Dosisstufe D26
  (halbes Fenster, ohne Arena). b15 Ausflug mit, b16 Ausflug ohne (Zeilenmaske). b18 Policy-Klasse
  mit umgebautem Weg C (g4-Plan par.12e), b17 gestrichen (nie gefahren). b19 Wertkopf mit Linien-Teilen
  (`PREREG_entity_line_parts_value_head.md`). b20 Korpus ohne ST mit Linien-Teilen (g4-Plan par.12k). b21 Lambda-Sweep, Zusatzpunkt
  0,7 in Runde 4 und 5 (`PREREG_entity_g4_lambda_sweep.md` par.9). b22 TD-Bootstrap im Hauptkopf (g4-Plan par.12v). b23 reserviert:
  g4-b20 ohne `bootstrap_value` im Ziel (`PREREG_bootstrap_value_removal.md`). b24 kleine Fabriken
  im Training vertauscht (`PREREG_factory_permutation_augmentation.md`). `g4-b25`: vorgemerkt fuer gemeinsame Gewichte je Fabrik und je Kuppelplatte
  als Tokens (`PREREG_shared_factory_weights.md`). `g4-b26`: vorgemerkt fuer Musterreihen, grosse Fabrik und Wertungsplatten als Tokens, dazu 13 statt 4 gezogene Kuppelplatten (dort par.10).
  Naechste freie Nummer: `g4-b27`.

## g5 (reserviert 2026-12-28, Generationswechsel g4 -> g5)

* **Erzeugung:** `g4-b20s1-{policy,dice-v2-r1,early4}`, ebenso `g4-b20s2-*` (`models/entity_g5_generation.recipe.json`); `early4` ist die
  Klasse mit vierfacher Suche in Runde 1 und 2. Probe-Klassen tragen `-probe` und schreiben in `data/probe_g5_chunk`.
* **Trainings** (`PREREG_entity_g5_plan.md` par.4), mit Seed-Suffix `sN`: g5-b01 Grundzelle (2 Schichten, warm aus g4-b20sN), g5-b02 Tiefe (4 Schichten,
  warm aus g4-b05sN). Naechste freie Nummer: `g5-b03`.
