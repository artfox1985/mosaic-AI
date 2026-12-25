---
name: mosaic-generation-turnover
description: Generationswechsel VOR dem Start des Self-Plays der naechsten Generation (Nutzer-Auftrag 2026-09-05). Nutze das, sobald die Abnahmen einer Generation durch sind und die Erzeugung der naechsten ansteht, oder wenn der Nutzer "Generationswechsel", "aufraeumen vor v25" oder "vor dem Self-Play" sagt. Deckt ab - Maschine frei und Reihenfolge, daily-Snapshot ins restic-Repo mit Beleg, Loeschen obsoleter Ketten-Skripte in tools/, Loeschen nicht mehr gebrauchter Self-Plays, Bloecke und Monolithe (nur mit restic-Beleg und pfadgenauer Freigabe), Modelle nur nach Ruecksprache, Chronik-Kapitel nach archive/history.md (keine STATUS-Neufassung, das Dashboard ist generiert), Preregs, Laufzeiten, Namen, Anker, Einfrieren des Generators, Startbedingungen der Erzeugung, dazu die Vorab-Messungen von Sims-Zahl (Suche gegen Netz, Divergenz, Information oder Rauschen, Zugvergleich, Suchform des Schwarms) und Partienzahl (Mengen, Speicher, Dosispruefung, Probe-Chunk), dazu das Netz-Audit vor dem Training der naechsten Generation (Eingangs-Inventur, Residuen, Zielpruefungen, Perspektiv-Test, Wirkungs-Inventur).
---

# Generationswechsel: Aufraeumen und Uebergabe vor dem naechsten Self-Play

**Warum ein eigener Ablauf.** Zwischen zwei Generationen sammeln sich
Ketten-Skripte, Messkorpora, Bloecke fuer tote Fenster, Zwischenmodelle und
ein STATUS, der die ganze Kampagne traegt. Jeder Posten davon hat schon
einmal Zeit gekostet: verwaiste Bloecke (83 MB, unauffindbar, `pitfalls.md`),
Streudateien im data-Glob (b05-Konfundierung), ein STATUS mit 882 Zeilen, zwei
Sitzungen, die dieselbe Kette doppelt starteten. Die Erzeugung der naechsten
Generation laeuft 12 Stunden exklusiv; was vorher nicht sauber ist, bleibt
es waehrenddessen.

**Regeln, die hier gelten und NICHT in diesem Skill stehen** (CLAUDE.md ist
die Quelle): Loeschung nur auf pfadgenaue Nutzer-Freigabe, kein Push ohne
Anweisung, Messungen exklusiv, Prereg-Kopf im selben Zug wie das Ergebnis,
Laufzeiten im Artefakt, Regel 0 (geprueft oder markiert).

## Reihenfolge (bindend, jeder Schritt haengt am vorigen)

### 0. Maschine frei, Baum sauber, alles registriert

- Prozessliste pruefen, nicht die Task-Meldungen (Falle 2026-09-05):
  ```
  powershell -NoProfile -Command "Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -match 'train.py|self_play|paired_|night_v24|cpu_queue|cargo|maturin' } | Select-Object ProcessId,Name,CommandLine"
  ```
  Nichts davon darf laufen. Verwaiste Ketten (Parent weg) erst beenden,
  wenn ihre Artefakte da sind.
- `git status --short` leer. Push NUR auf Anweisung; den Push-Stand nirgends
  vermerken (CLAUDE.md, Push- und Commit-Stand).
- Jedes Ergebnis der Generation steht in seiner Prereg (par.9-Tabelle der
  Fenster-Prereg: alle Arme, alle Tore, Generatorwahl), im Elo-Register
  (`tools/elo_tracker.py show`) und in der Chronik. Fehlt eines: erst
  nachtragen, dann weiter. Der Generator der naechsten Generation ist per
  Nutzer-Entscheid benannt (Generatorwahl-Regel `docs/generation_loop.md`).

### 1. Einfrieren, was Referenz wird

- Der gewaehlte Generator wird Referenz (Gegner der naechsten Tore, Traeger
  des Rezepts): Artefakt nach dem Muster `models/frozen_champions/<name>/`
  mit Modell, Spec, **Wheel** (ein Wheel liegt IM Artefakt, `working_rules.md`),
  Manifest, Golden-Probe. Ausloeser ist die Rollenuebernahme, nicht "sieht
  fertig aus" (`feedback_freeze_when_it_becomes_a_reference`).
- Wurde die Engine seit dem letzten Anker-Check geaendert oder das Wheel
  gewechselt: `/mosaic-anchor-invariance` (Drift-Pruefung gegen
  `models/frozen_heuristics/hv1_anchor_seg2`, seit 2026-09-12). ROT ist Nutzer-Entscheid, kein
  Reparaturauftrag.
- Champion-Wechsel steht an? Dann `/mosaic-champion-promotion` VOR diesem
  Ablauf, nicht nebenher.

### 1b. Sims-Zahl und Partienzahl festlegen, MIT Messung (Nutzer 2026-12-02)

Nutzer: *"nicht dass es dann im training ein boeses erwachen gibt"*. Beide Fragen ("welche Sims, wie viele
Partien", `PREREG_entity_g2_window.md` par.7c) werden VOR dem Start beantwortet, mit dem Generator, der erzeugt.
Vorbild in allen Punkten: die g2-Vorbereitung vom 2026-12-02 (Stammdatei par.6b, `PREREG_entity_g2_generation_sims.md` par.4b-4d).

**Sims (je Klasse, vor allem der Schwarm):**

**Die Frage hinter allen Sims-Messungen (Nutzer 2026-12-20):** *"die frage war ob die sim Anzahl reicht um dem netz
was neues beizubringen"*. Nicht gefragt ist, ob mehr Sims staerker SPIELEN; eine Staerkearena N gegen 2N beantwortet
eine andere Frage (in g3 schon als Nullbefund gemessen, Arm H1, `PREREG_entity_net_tiling.md`). Die Lesart je Teil:
- **Wert:** sagt der Suchwert den Ausgang besser voraus als das rohe Netz (Nr. 1, U-Brier Netz minus Suche
  signifikant positiv), hat die Suche beim Wert etwas zu lehren.
- **Policy:** weicht die Suche vom Prior-Favoriten ab (Nr. 2), ist das nur dann Lehrstoff, wenn die Abweichung
  WIEDERHOLBAR ist: zwei Suchen desselben Netzes mit gleichen Sims und anderem Seed muessen deutlich seltener
  voneinander abweichen als die Suche vom Prior (Rauschboden). Abweichung vom Prior weit ueber dem Rauschboden =
  lernbares Signal; in der Naehe des Rauschbodens = Zielrauschen.
- **Rueckblick (Nr. 6):** nimmt das Training von der lernbaren Luecke (KL(Suche || Prior) minus Rauschboden) nur
  wenig auf, obwohl sie gross ist, fehlen keine Sims; der Engpass sitzt bei Training, Kapazitaet oder Datenmenge.
  Erst wenn die lernbare Luecke klein wird, ist die Sims-Zahl der Engpass und eine hoehere Stufe zu pruefen.
- **N gegen 2N (Nr. 3):** zeigt nur, ob 2N die Ziele AENDERT. Ob das mehr Lernbares ist, beantwortet der Vergleich
  nicht; "aendert Zuege" ist kein Beleg fuer "lehrt mehr".
1. **Suche gegen Netz beim Wert**, je Sims-Stufe und Runde, auf identischen Zustaenden (Vorstufe, Stammdatei par.6b;
   Werkzeuge `tools/checkpoint_val_eval.py` Block `root_q_compare` bzw. `tools/probes/net_search_divergence.py`).
   **Skala pruefen:** spielt die Suche mit E[u] (Margin-Kopf), ist der Brier gegen den Sieg die falsche Groesse;
   dann U-Brier fuer `root_q` und Brier gegen den Sieg fuer `root_win_p` (seit 2026-12-02 P(Sieg) bei Netzen mit
   Ausgang `value_p`). Regel vor dem Lauf registrieren.
2. **Divergenz Netz gegen Suche** (wie oft, wie weit; `net_search_divergence.py`): Saettigung je Stufe.
3. **Information oder Rauschen** auf denselben Stellungen. Der DAgger-Lehrerpfad (`sims_information_check.py`) ist seit
   Commit 6b07a729 zurueckgebaut; Ersatz ist der Zugvergleich ueber den Arena-Entscheid,
   `tools/probes/value_tower_move_divergence.py --spec <N> --spec-b <2N> --no-root-value` (gleiches Netz, Spec B mit
   verdoppelten `node_kind_net_sims`, `r5_net_sims` gleich): Anteil verschiedener Zuege N gegen 2N gegen den
   Rauschboden N gegen N mit zweitem Seed; Kontrolle R5 bitgleich. Grenze: der Arena-Entscheid sucht ohne
   Wurzelrauschen und liefert nur Zuege, keine Policy-Verteilung; der Rauschboden der Erzeugung (mit Wurzelrauschen)
   ist damit nicht messbar (g3-Wert als Bezug, `PREREG_entity_g3_window.md` "ERGEBNIS Rauschboden").
4. **Spielt die kleinere Stufe gleichwertig?** Zugvergleich mit argmax auf den eigenen Stellungen
   (`tools/probes/swarm_move_agreement.py`, Record-Felder `MOSAIC_RECORD_PLAYED_ACTION=1`) und, wenn die Stufe
   kleiner als die Sockel-Stufe ist, die Staerkearena (g2-Fenster par.7d Punkt 1). Eine kleinere Stufe gewinnt
   fast sicher weniger; entscheidend ist der Abstand gegen die vorab gesetzte Schwelle.
5. **Stimmt die Suchform?** Der Wert-Schwarm (`--value-only`) sucht ohne `pcr_cheap_node_kinds` 1 in der Spec
   JEDEN Knoten mit `--sims` (Sims je Knotenart und `r5_net_sims` greifen nicht, `self_play.rs` Billigzweig);
   per Record-Feld `search_sims` (Knotenart, Budget) an einer Probe-Datei nachsehen.
6. **Rueckblick: hat das Training die Luecke aufgenommen?** (Nutzer 2026-12-11.) Gehoert zum Wechsel, weil erst
   dann beides vorliegt: das neu trainierte Netz und die Suchziele der Generation, aus der es gelernt hat. Gemessen
   wird, wie viel vom Vorsprung der Suche der abgelaufenen Generation im Prior des neuen Netzes angekommen ist:
   KL(Suchpolicy || Prior) und Anteil "Zug der Suche ist nicht der Favorit des Netzes" auf den Records der
   abgelaufenen Generation, altes Netz gegen neues Netz (`tools/probes/net_search_divergence.py` mit `--checkpoint`
   je Netz), dazu der Policy-Verlust auf dem Val-Satz gegen die Entropie der Ziele als Untergrenze. Bleibt der
   Verlust deutlich ueber der Entropie stehen, obwohl die Ziele sauber sind, sitzt die Grenze bei Kapazitaet oder
   Datenmenge, und mehr Sims helfen nicht. Kostet keine neuen Partien. Regel vor dem Lauf registrieren.
7. **Kontrolle waehrend und nach dem Self-Play** (Nutzer 2026-12-11): die Divergenz Netz gegen Suche direkt aus den
   Records der laufenden Erzeugung, am ersten Probe-Chunk und am fertigen Korpus (`net_search_divergence.py`,
   dieselbe Skala wie in Nr. 1). Prueft, ob die gewaehlten Sims sich in den echten Partien so verhalten wie in der
   Vorschau Nr. 1 bis 3. Braucht keinen Lehrerlauf und keine zusaetzlichen Partien.

**Zeitpunkt:** Nr. 1 bis 5 sind die Vorschau mit dem neuen Erzeuger und laufen VOR der Erzeugung (danach sind die
Partien gespielt); Nr. 6 ist der Rueckblick auf die abgelaufene Generation und laeuft beim Wechsel; Nr. 7 laeuft
mit der Erzeugung. Eine Staerkearena N gegen 2N nur, wenn Nr. 3 Information zeigt (Nutzer 2026-12-11) UND die Frage
Spielstaerke ist; fuer die Lehrfrage oben traegt sie nicht (Nutzer 2026-12-20, g4: Arena gestrichen).

**Partienzahl (je Klasse):**
1. Fenster-Mengen in der Fenster-Prereg ENTSCHIEDEN (Sockel mit Policy, Schwarm nur Wert, Altbestand), mit Bestand
   gezaehlt (Dateien je Klasse in den Fensterlisten, Val-Satz ausgenommen).
2. **Speicher:** Zustaende je Partie (g1-Fenster 195) mal Partien, Bytes je Zustand aus dem Cache messen (h5py,
   Summe der Datensatzgroessen; duenne Policy-Ziele seit 2026-12-02). Der Speicher begrenzt das Fenster NICHT
   (Nutzer-Entscheid, g2-Fenster par.8 Nr. 2); reicht er nicht, wird ausgelagert, und der Bau gehoert VOR das
   Training.
3. **Dosispruefung vorbereitet** (`PREREG_entity_g2_dose_curve.md` par.7b): Verdopplungsstufen, Warmstart-Rezept, fester Val-Satz, zwei
   Val-Saetze (Datenmangel gegen Verschiebung); die Stufen laufen waehrend der Erzeugung auf der GPU.
4. **Policy-Ziele je Partie gegen Wert-Ziele je Partie** im Blick behalten (g1-Fenster: rund 141 Policy-Zustaende
   je Partie, ein Ausgang): der Wertkopf ist der datenhungrige.

**Probe-Chunk vor dem Start** (Fahrplan-Muster Stammdatei par.6c Nr. 5): alle Record-Felder vorhanden, Kosten je
Partie im Manifest, Chunk-Groesse gemessen (10 Threads fest, Nutzer 2026-12-02).

Ergebnisse in die Fenster-Prereg der neuen Generation, Werte ins Erzeugungsrezept.

### 2. Daily-Snapshot ins restic-Repo, mit Beleg

- Tageslauf: `tools/mosaic_backup.ps1` (Schalter in `docs/backup_restore.md`,
  Tag `daily`, Sicherungswurzel aus `MOSAIC_BACKUP_DIR`). Danach
  `tools/verify_backup.ps1` (fuenf Stufen) und `restic snapshots --tag daily`;
  die Snapshot-ID in die Chronik.
- **Vor JEDER Loeschung unten:** `restic find --snapshot <id> "<Muster>"` fuer
  jede zu loeschende Gruppe, Trefferzahl gegen die Dateizahl im Baum halten,
  beides in die Chronik. Ohne diesen Beleg wird nichts geloescht (Praezedenz
  2026-09-04 21:15, Snapshot d775926d).

### 3. Obsolete Ketten-Skripte in tools/ loeschen

- Obsolet ist ein Skript, wenn (a) sein Lauf beendet ist, (b) seine Ergebnisse
  in Prereg und Chronik stehen und (c) es an eine konkrete Generation gebunden
  ist (Namen mit `night_v<G>_*`, `cpu_queue_*`, `*_chain.sh` mit fester
  Armliste). Generische Werkzeuge (`argmax_profile.sh`, Sonden, Tests) bleiben.
- Liste dem Nutzer vorlegen (Pfad, Zweck, Ergebnis-Verweis), dann `git rm`;
  die Git-Historie behaelt sie. Skills und Docs, die eines der Skripte
  nennen, im selben Zug nachziehen (`tools/check_conventions.py` Regel 6
  prueft nur Skill-Verweise, keine Skript-Verweise).

### 4. Self-Plays, Bloecke und Monolithe der toten Fenster loeschen

- Zuerst die Fensterliste der NAECHSTEN Generation bauen (Prereg par.1 der
  neuen Fenster-Prereg, `tools/generate_carrier_manifest.py --pick`,
  `window_v<G+1>.txt`). Alles in `data/`, was weder dort steht noch
  Referenz ist, ist Kandidat. Referenz bleibt IMMER: `frozen_v3`,
  Mensch-Logs (`static/log/`), die Traeger-Manifeste, Korpora laufender
  Preregs.
- Kandidaten-Klassen, je als Gruppe mit `restic find` belegt:
  Messkorpora (`selfplay_tor2a-*`, `selfplay_pilot*`, Sonden-Korpora),
  Self-Play-Klassen, die aus der Rotation fallen (G-3 und aelter,
  `docs/window_generation.svg`), deren Manifeste (`manifest_*.json`).
- Bloecke und Monolithe: `python tools/cache_inventory.py --orphans` NACH
  der Korpus-Loeschung, dann `--print-delete-list`; Monolithe `.cache_*.h5`
  toter Fenster (Schluessel in den Trainings-Manifesten der Arme, Feld
  `cache_file`). Das Werkzeug loescht NICHTS, die Liste geht an den Nutzer.
- Loeschen erst nach pfadgenauer Freigabe. Danach `cache_inventory.py
  --orphans` noch einmal: muss leer sein.
- Fenster-Pinning fuer die Erzeugung setzen (`MOSAIC_DATA_EXCLUDE`,
  `feedback_window_pinning_during_generation`), damit Streudateien, die
  waehrend des Laufs entstehen, nicht still ins Fenster laufen.

### 5. Modelle: NUR nach Ruecksprache

- Liste vorlegen, nie selbst entscheiden: je Modell Name, Rolle (Champion,
  Anker, Generator, Arm, Zwischenstand), Elo-Knoten, Prereg-Verweis,
  Groesse. Kandidaten fuer die Loeschung sind Arme ohne Rolle (`_best`,
  `_brierbest`, `.pth`, `.onnx`, `.ref.txt`, `_loss.png`) und liegen
  gebliebene `*_resume.pth`/`*.stop`. Nie: amtierender Champion, sein
  Vorgaenger (Champion-2-Kante), der aktive Elo-Anker, Generator.
- **Eingefrorene Artefakte (Nutzer-Entscheid 2026-09-12): nur die letzten ZWEI
  Champions bleiben** (`models/frozen_champions/<amtierend>` und `<Vorgaenger>`),
  dazu der aktive Anker und die Huellen-Lehrer hv2/hv3, solange sie eine Rolle
  haben (Anfaenger-Stufe, Sprossen). Aeltere Champion-Artefakte und obsolete
  Anker sind Loeschkandidaten, auch wenn sie Elo-Knoten mit Kanten sind: das
  Register traegt die Zahlen, die Artefakte liegen in restic und werden fuer
  eine spaetere Neuverankerung von dort zurueckgeholt (Praezedenz v24-b07 aus
  bfbe80b1). Den frueheren "Nie loeschen"-Hinweis fuer solche Knoten nicht
  wiederholen; restic-Beleg und pfadgenaue Freigabe bleiben Pflicht.
- Vorher `restic snapshots --tag run:<name>` je Modell (train.py sichert
  jeden Lauf als Snapshot) -- ohne Marke kein Loeschvorschlag.

### 6. Historie aktualisieren (STATUS-Neufassung entfaellt seit 2026-12-14)

- Ein Kapitel mit dem Generationsbericht ans Ende von `archive/history.md`
  (Arme, Tore, Generatorwahl, Zahlen mit Prereg-Verweis). Es gibt kein
  handgepflegtes Statusdokument mehr: das Dashboard (`docs/dashboard.html`)
  entsteht aus Prereg-Koepfen, Ketten, Statusdateien und Arena-Artefakten.
- Prereg-Bestand pruefen (Ziel rund 7 OFFEN, `project_open_preregs_target_seven`):
  Kandidaten zum Schliessen dem Nutzer vorlegen; ein Verdikt (Kopf nachziehen)
  schiebt die Aufgabe im Dashboard von selbst in "Abgeschlossen".
- Kostentabelle der Generation aus den Artefakten nach
  `docs/measured_runtimes.md` uebertragen. Prozesswissen in `docs/`
  (`feedback_status_is_not_longterm_memory`).
- Preregs: alle Koepfe der Generation nachgezogen, dann
  `python tools/generate_prereg_index.py`; ENTSCHIEDENE der Generation mit
  Verdikt-Absatz; neue Fenster-Prereg fuer G+1 mit par.1 Zuschnitt, par.6
  Rezept (Befehle, Knoepfe, Spec-Dateien, Val-Pool-Regex, Startgewicht) und
  Pflichtpruefungen (Manifest-Diff gegen Referenz, Stack-Draw-Kontrolle,
  Tor 0) -- VOR dem Start.
- `docs/generation_naming.md`: Namen der naechsten Arme vorab reservieren;
  `docs/knobs.md` per `tools/generate_knob_docs.py` frisch, falls Knoepfe
  dazukamen; `docs/measured_runtimes.md` um die Laufzeiten der Generation.

### 7. Startbedingungen der Erzeugung

- Der Nutzer gibt die Erzeugung ausdruecklich frei (Stand seit 2026-09-03:
  "ausser der Fenstererzeugung"); der Skill endet mit der Vorlage, nicht mit
  dem Start.
- Vor dem Start: Wheel installiert und Kontrakt-Hash im Manifest; Spec-
  Dateien der Knoepfe liegen; Referee-Selbsttest/Golden-Probe gruen;
  Plattenplatz (`data/` und Sicherungswurzel) reicht fuer rund 1.200
  Dateien plus Bloecke; keine Nebenlast; die App, an der die Sitzung haengt,
  bleibt offen (Harness-Stopp 2026-09-05), lange Laeufe ueber Ketten-Skripte.
- Kette fuer G+1 nach dem Muster `night_v30_chain.sh` schreiben (Vorgaenger-Ketten sind nach ihrem Zyklus geloescht, die Historie behaelt sie) (Manifest,
  Fenster, Monolith, Trainings-Arme), MIT gehaerteter Wartebedingung
  (leere Prozessantwort = belegt) und `--resume`-Hinweis fuer jedes
  Training. **Keine eigene Chronikdatei anlegen** (Nutzer 2026-09-09): das
  Inhaltliche gehoert in die Prereg, der Stand im Dashboard (generiert), die Chronik nach
  `archive/history.md`. Die frueheren `night_run_<Datum>.md` waren eine zweite
  Chronik neben `history.md` und sind dorthin aufgeloest worden.

### 7b. Vielfalt-Waechter am neuen Korpus (Nutzer 2026-12-25)

Pflicht, sobald der Korpus der naechsten Generation abgenommen ist und BEVOR ihr erstes Training startet, also vor
Schritt 8. Regeln und Lesung: `evaluations/PREREG_corpus_diversity_watch.md` par.5 und par.10. Netzfrei, einkernig,
darf neben einer Arena laufen (0,137 s je Partie, `docs/measured_runtimes.md`).

```bash
python -X utf8 -u tools/probes/corpus_diversity_watch.py --group g5-s1=data/window_entity_g5.txt:selfplay_<Erzeuger>s1-policy_ --group g5-s2=data/window_entity_g5.txt:selfplay_<Erzeuger>s2-policy_ --compare evaluations/artifacts/corpus_diversity_watch_<Vorgeneration>.json --pairs g5-s1:g4-s1,g5-s2:g4-s2 --out evaluations/artifacts/corpus_diversity_watch_g5.json
```

- Verglichen wird gegen das ARTEFAKT der Vorgeneration (fuer g5: `corpus_diversity_watch_baseline.json`, Gruppen
  `g4-s1`/`g4-s2`), nicht gegen ihre Dateien: die duerfen in Schritt 4 geloescht sein.
- Nur die Klasse policy des eigenen Erzeugers; Ausflug, Wuerfel und Fremdklassen zaehlen nicht.
- `vergleich.warnung_ohne_w4` true heisst: W4 rechnen (Robustheits-Sonde, Zweitmaschine), BEVOR ein Vielfalt-Arm
  vorgeschlagen wird. Ohne Warnung wird kein Vielfalt-Arm gebaut.
- Ergebnis in `PREREG_corpus_diversity_watch.md` registrieren (Tabelle wie par.9), das neue Artefakt ist die
  Vergleichsbasis der naechsten Generation.

### 8. Netz-Audit VOR dem Training der naechsten Generation (Nutzer 2026-12-02)

Pflicht, sobald das Fenster der naechsten Generation steht und BEVOR ihr erstes Training startet. Anlass: die
Skala der Buchungs-Eingaenge (Abzug hoechstens -12, im Netz durch 100 geteilt) wurde zufaellig gefunden;
symmetrische Defekte in Eingaengen und Zielen sieht keine Arena. Fuenf Pruefungen, jede mit Artefakt; die
genaue Fassung (Gruppen, Schwellen, Stichproben) steht in `PREREG_entity_search_generations.md` par.6c,
Wiedervorlage "Pruefkanaele" (Fahrplan Nr. 9):

1. Eingangs-Inventur mit Konstanten-Abgleich (`tools/probes/input_range_survey.py`) auf dem neuen Cache.
2. Residuen-Report des Wertkopfs des Erzeugers, gruppiert nach Spielmerkmalen.
3. Zielpruefungen Z1-Z3 (M*/Ausgang/Gleichstand, m_now mit und ohne Buchung, Policy-Ziele) gegen die Engine.
4. Perspektiv-Test des Kodierers (Rust, nur ohne laufende Messung bauen).
5. Wirkungs-Inventur, sobald ein Checkpoint nach einem Korrektur-Umbau vorliegt (Vorher-Nachher).

Befunde gehen in EINEN Korrektur-Umbau mit eigener Registrierung, nicht in Einzel-Reparaturen. Ergebnis in der
Fenster-Prereg registrieren und den Fahrplan-Eintrag abhaken; ein Training ohne diese Artefakte ist ein
Regelbruch, der im Chat gemeldet wird.

## Was dieser Ablauf NICHT ist

- Keine Messung ausser Anker-Drift, Golden-Probe und den Vorab-Messungen aus Schritt 1b (Sims, Partienzahl,
  Probe-Chunk); diese registrieren ihre Regel vor dem Lauf in der Fenster-Prereg.
- Kein Champion-Wechsel (eigener Skill), keine Prereg-Verdikte im Vorbeigehen
  (`/mosaic-prereg`).
- Keine Loeschung ohne restic-Beleg UND pfadgenaue Freigabe, auch nicht von
  "offensichtlichem" Muell -- Frage ist keine Anweisung.
