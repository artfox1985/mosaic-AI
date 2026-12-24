<!-- STATUS: ENTSCHIEDEN | Frage: Gewinnt Claude (Opus) gepaarte Partien gegen das Entity-Netz g4-b01, und was zeigt eigenes Spiel, das die Arenen nicht zeigen? | Beleg: par.15: Claude gewinnt 3 : 0 gezaehlte Paare (7 von 8 Brettern); der Rueckstand des Netzes entsteht in Runde 1 bis 3 und ist fuer g4-b01 auch in der Arena typisch (Nachmessung am Ende); kein Regelfehler und keine Sichtluecke der Engine gefunden, die Funde waren Werkzeugfehler. Aelter: g01-g12 gegen die 2D-Linie par.7 und par.14a. -->
<!-- OFFEN: keine -->

# Vorregistrierung: Temporaeres Spiel-Interface Claude gegen Netz (Nutzer-Auftrag 2026-09-06)

**Angelegt 2026-09-06, 12:30.** Nutzer, woertlich: *"schreib mir ein prereg fuer ein
temporaeres interface, dass du gegen das netz spielen kannst. bei bedarf bin ich das
durchfuehrende organ in den server games."*

## par.1 Anlass und Zweck

Die Kampagne misst das Netz mit Arenen (Tor 1/2), Sonden und dem Elo-Register.
Alle diese Instrumente sind Netz-gegen-Netz oder Netz-gegen-Heuristik; der
einzige menschliche Massstab sind die 20 Server-Partien in `static/log/`
(`PREREG_geometric_envelope.md` par.8.12a: Mensch gegen KI). Ein Beobachter, der
selbst spielt, sieht anderes als eine Kennzahl: welche Zuege das Netz in einer
konkreten Stellung uebersieht, ob es eine begonnene lange Reihe liegen laesst
(par.8.13), ob es Kuppelplatten passend waehlt, wie es auf Denial reagiert. Das
Interface ist TEMPORAER: es dient dieser Beobachtung und einer Gegenprobe der
Spielstaerke aus Spielersicht, nicht dem Dauerbetrieb und nicht der Leiter.

Zwei Wege, beide registriert, damit der Rueckfall nicht improvisiert wird:

- **Weg 1 (bevorzugt): Werkzeug-Schleife.** Claude spielt ueber ein Kommandozeilen-
  Werkzeug, das den Zustand als Text liefert, den Zug entgegennimmt, ihn an die
  Engine gibt und den Netz-Zug ausfuehrt. Jeder Zug ist ein Werkzeugaufruf der
  Sitzung.
- **Weg 2 (Rueckfall): der Nutzer als ausfuehrendes Organ.** Claude liest den
  Zustand aus dem laufenden Server (`/api/state`, oder ein Bildschirmfoto, das
  der Nutzer schickt), nennt den Zug in der Notation von par.3.3, der Nutzer
  fuehrt ihn im Browser aus. Weg 2 kostet Nutzerzeit je Zug und wird nur
  gebraucht, wenn Weg 1 ausfaellt (Server haelt das Wheel, Install-Konflikt,
  API-Luecke).

## par.2 Was heute ist (Code geprueft 2026-09-06)

- **Engine-API in Python:** `PyGame` (`engine/src/py.rs:79-102`): `new(names,
  first_player, seed, scoring_ids)`, `state_json()` (py.rs:143; dasselbe JSON wie
  der Server, `serialize.rs`, mit `valid_moves` nur in der Draft-Phase,
  `serialize.rs:479`), `apply_stone` (:197), `apply_dome` (:232),
  `apply_dome_stack_peek` / `_choose` (:255/:270), `apply_bonus_chip` (:303),
  `apply_pass` (:310), `apply_start_tile` (:321), `apply_tiling(player,
  pattern_row, slot_row, slot_col, space_index)` (:327), `apply_tiling_chips`
  (:343), `move_row_to_floor` (:419), `end_tiling` (:437), `select_scoring` (:461),
  `end_scoring_json` (:475), Netz-Zug `ai_step_net_json(simulations, c_puct, log)`
  (:526), Netz-Tiling `ai_tiling_step` (:931), Loeser-Kandidaten
  `tiling_candidates_json(state_json, player, k)` (Modulfunktion; von
  `tools/probes/tiling_geometry_probe.py` genutzt), Log `log_since` (:182).
- **Server:** `/api/new_game`, `/api/state`, `/api/move/{stone,dome,dome_stack_peek,
  dome_stack_choose,bonus_chip,start_tile,pass}`, `/api/tiling`,
  `/api/tiling/bonus_chips`, `/api/tiling/move_to_floor`, `/api/end_tiling`,
  `/api/scoring_tiles/select`, `/api/end_scoring` (`server.py:570-1336`).
  Schwierigkeit "expert" = Champion @400 (`server.py:253`); Champion aus
  `models/champion.txt` (`_load_champion_model`, `server.py:167`); Spec-Felder
  werden beim Start in Env-Knoepfe uebersetzt (`_SPEC_TO_ENV`, `server.py:205`).
  `/api/ai/hint` mit 800 Sims (`_teacher_sims`, `server.py:139`).
- **Log-Format:** `static/log/game_*.log`, Kopfzeile mit `seed`, `players`,
  `first_player`, `ai_model`, `ai_sims`; Replayer `tools/analyze_game_log.py`
  (`Replayer`) spielt diese Logs nach, die Sonden (`tiling_geometry_probe.py`,
  Reihen-Alter) laufen darauf. Eine Partie, die in DIESEM Format geloggt wird,
  ist mit den vorhandenen Werkzeugen auswertbar.
- **Regeln:** `docs/engine_manual.md` (bei Regelfragen dort nachschlagen, nicht
  ableiten; CLAUDE.md Regel 0 Punkt 3).
- **Auslastung:** ein Netz-Zug @400 ist ein CPU-Auftrag. Spielen darf NICHT
  neben einer laufenden CPU-Messung (Arena, Sonde), aber neben einem
  GPU-Training (`docs/working_rules.md`, Praezisierung 2026-08-31).

## par.3 Bauform (registriert VOR dem Bau)

### par.3.1 Werkzeug `tools/claude_play.py` (Weg 1)

Ein Kommandozeilen-Werkzeug mit persistenter Partie, weil jeder Zug ein eigener
Prozess ist:

- `--new --seed S --first-player P [--model NAME --sims N --spec PFAD]`: legt
  `evaluations/artifacts/claude_play/<id>/` an (Manifest: Seed, Erstspieler,
  Wertungsplatten-Ids, Modell, Sims, Spec, Kontrakt-Hash aus `engine_config_json`,
  Wheel), startet die Partie, spielt ggf. den ersten Netz-Zug, schreibt das Log
  im Server-Format (`game.log`) und den Zustand (`state.json`).
- `--show`: rendert den Zustand als Text (par.3.2) mit der Liste der legalen
  Zuege samt Kurzbezeichnern.
- `--move <Zug>`: spielt Claudes Zug (Notation par.3.3), dann alle Netz-Zuege bis
  Claude wieder dran ist (Draft-Zuege des Netzes ueber `ai_step_net_json`,
  Netz-Tiling ueber `ai_tiling_step`, Wertung ueber `end_scoring_json`), schreibt
  Log und Zustand, rendert den neuen Zustand.
- **Zustandsfuehrung:** der Zustand wird bei jedem Aufruf aus dem Log per
  `Replayer` (`analyze_game_log.py`) rekonstruiert, nicht aus einem Pickle. Grund:
  derselbe Weg wie fuer Server-Logs, jede Partie bleibt replaybar, kein zweites
  Format. Kosten unter 1 s je Aufruf (Sonde: 0,44-0,49 s je Partie, par.8.12a).
- **Gegner:** Champion aus `models/champion.txt` mit Champion-Spec, @400, c_puct
  1,5, Env wie `server.py:_SPEC_TO_ENV`; Seeds der Partie aus dem Manifest, damit
  eine Partie bei gleicher Zugfolge reproduzierbar ist. Abweichungen (anderes
  Netz, andere Sims) nur ueber Flags, die im Manifest landen.
- **Tiling durch Claude:** `--show` liefert in der Tiling-Phase die Top-K
  Abschluesse des exakten Loesers (`tiling_candidates_json`, K 8) mit Punkten,
  G4/Gline (par.8.12a) und den neuen Zellen; Claude waehlt einen Kandidaten
  (`--move t3`) oder legt frei (`--move tile r=4 to=(3,1)` je Stein). Der
  Kandidatenweg ist der Normalfall; freies Legen bleibt fuer Faelle, in denen
  Claude bewusst Punkte liegen lassen will (die Frage aus par.8.12).

### par.3.2 Zustandsdarstellung (Text)

Je Spieler: Wertungsplatten (Ids, Kriterien-Kurztext), Punkte, Musterreihen
(Index, Farbe, k/Kapazitaet, Phantome), Strafleiste (Fliesen), Kuppelraster 6x6
als Zeichen (belegt = Farbbuchstabe gross, frei = Farbbuchstabe klein, Wild `*`,
Spezial `#`, ohne Platte `.`), Kuppelplatten-Auslage (Id, vier Zellen, Bonus),
Stapel-Rueckseite oben, Fabriken (Sonnenseite und Mondstapel), grosse Fabrik,
Bonuschips, Beutel/Turm-Farbzaehler, Runde, wer am Zug ist. Das ist die
Menge, die `serialize.rs` liefert und die `neural_net.py` kodiert: Claude sieht
GENAU so viel wie das Netz (Sichtgleichheit, `PREREG_stack_top_feature.md`
par.10), nicht mehr.

### par.3.3 Zugnotation

Dieselben Koerper wie die Server-Routen, als Kurzform: `s <fabrik> <farbe>
<reihe|floor>` (Stein, `/api/move/stone`), `d <platte> <slot_r> <slot_c>
<rotation>` (Kuppelplatte, `/api/move/dome`), `peek` / `choose <platte> ...`
(Stapel), `chip <fabrik>` (Bonuschip), `start <platte> <slot_r> <slot_c>`
(Startplatte), `pass`, in der Tiling-Phase `t<k>` (Loeser-Kandidat) oder
`tile ...`, `floor <reihe>` (Reihe unplatzierbar), `done` (Tiling beenden),
`score <ids>` (Wertungsplatten). `--show` nennt zu jedem legalen Zug seine
Kurzform; ein Zug, der nicht in der Liste steht, wird abgewiesen (die Engine
validiert ohnehin, `validation.rs`).

### par.3.4 Weg 2 (Nutzer als ausfuehrendes Organ)

Claude ruft `GET /api/state` am laufenden Server ab (oder liest ein
Bildschirmfoto), nennt den Zug in der Notation par.3.3, der Nutzer fuehrt ihn
im Browser aus und bestaetigt. Das Server-Log entsteht wie bei jeder
Server-Partie; die Kopfzeile bekommt `"players": ["Claude", "KI"]`, damit die
Auswertung die Seite erkennt. Kein eigener Bau, nur Absprache.

### par.3.5 Was NICHT gebaut wird

Keine Web-Oberflaeche, kein Dauerprozess, keine Aenderung an `server.py` oder
der Engine. Das Werkzeug nutzt nur die vorhandene `PyGame`-API und den
Replayer. Nach Abschluss von par.7 wird es entfernt oder, auf Nutzer-Entscheid,
als `tools/probes/`-Werkzeug behalten.

## par.4 Messgroessen (VOR dem Spielen festgelegt)

Je Partie entsteht ein Log im Server-Format; ausgewertet wird mit den
vorhandenen Werkzeugen, nichts wird nachtraeglich definiert.

1. **Ergebnis:** Sieg/Niederlage, Punkte beider Seiten, Marge (CLAUDE.md
   Standard-Kennzahlen 5 und 6). Erwartung (Hypothese, vorab): Claude verliert
   die Mehrheit gegen den Champion @400; die Frage ist NICHT, ob Claude
   gewinnt, sondern was die Partien zeigen.
2. **Die sechs Standard-Kennzahlen** aus `tools/analyze_game_log.py` und
   `tools/probes/tiling_geometry_probe.py` (Reihen-, Spalten-,
   Strafleisten-Auslastung, Punkte je Wertungsplatte, eigene Punkte, Marge) je
   Seite, Claude gegen Netz, gegen die Mensch-Logs und die Netz-Arenen aus
   par.8.12a/8.14 der Einhuellenden (Reihen-Alter, blockierte 6er, Aussen-Legen).
3. **Uebereinstimmung mit dem Netz:** Anteil von Claudes Draft-Zuegen, die dem
   Netz-Vorschlag @800 entsprechen (Top-1 und Top-3; Weg 1: `ai_debug_net_json`,
   Weg 2: `/api/ai/hint`), je Runde. Nur, wenn der Nutzer den Zusatzaufwand
   freigibt (par.5). Lesart: niedrige Uebereinstimmung bei gutem Ergebnis =
   das Netz uebersieht etwas; niedrige bei schlechtem = Claude spielt schwach.
4. **Qualitatives Protokoll je Partie (Pflicht):** hoechstens drei Stellen mit
   Log-Zeile, an denen das Netz aus Spielersicht falsch spielte, je Stelle die
   Regel oder das Muster (z.B. "laesst blockierte 6er-Reihe liegen", "waehlt
   Platte ohne passende Zelle fuer Reihe 5"), und ob eine registrierte Sonde
   oder ein Knopf (K3-F par.8.14, K4 `round_estimate_leaf_term`) das Muster
   trifft. Das ist der eigentliche Ertrag: Kandidaten fuer Sonden, keine
   Verdikte.

**Was aus den Zahlen NICHT folgt:** kein Elo-Knoten (Claudes Zuege sind nicht
reproduzierbar im Sinn der Leiter), keine Champion- oder Generatorentscheidung,
kein Trainingsmaterial (die Logs gehen NICHT ins Fenster; ein Arm "Claude-Logs
als Traeger" waere eine eigene Prereg).

## par.5 Kosten (gemessen, wo vorhanden; sonst als Annahme markiert)

- Netz-Zug @400 im Server-Spiel: Nutzer-Erfahrung "expert"-Stufe, Sekunden je
  Zug; die Zahl aus `measured_runtimes.md` fuer Netz-Self-Play @400 argmax ist
  6,98 s je Partie bei 11 Threads (viele Partien parallel), also je Zug im
  Einzelspiel unter 1 s Rechenzeit (ANNAHME aus dieser Zahl, nicht einzeln
  gemessen). Der Werkzeugaufruf je Zug kostet die Sitzung rund 20-60 s
  (Lesen, Entscheiden, Aufruf): eine Partie mit rund 35-45 Claude-Zuegen
  dauert 30-60 min (ANNAHME).
- Bau von `tools/claude_play.py`: Renderer, Notation, Replayer-Anbindung,
  Netz-Zugschleife, Manifest; rund 2-3 h ohne Rechenlast. Rauchtest: eine
  Partie Claude gegen Heuristik @150 (billig), dann Champion.
- Uebereinstimmungs-Messung (par.4.3): +800 Sims je Claude-Zug, rund 2 s
  (ANNAHME), also plus 1-2 min je Partie.
- Exklusivitaet: Partien laufen NUR im CPU-freien Fenster (kein Spielen neben
  Arena oder Sonde); neben einem GPU-Training erlaubt.

## par.6 Reihenfolge

1. Nutzer-Entscheide par.8 einholen.
2. Werkzeug bauen (Weg 1), `python -m py_compile`, Rauchtest gegen Heuristik.
3. Erste Partie gegen den Champion @400, Log und Protokoll (par.4.4) hier in
   par.7 registrieren.
4. Weitere Partien bis zur registrierten Zahl (par.8), je Partie Protokoll;
   Auswertung par.4.1-4.3 gesammelt nach der letzten Partie.
5. Verdikt in par.7 und Statuskopf, Werkzeug entfernen oder behalten (par.3.5).

## par.7 Ergebnisse (leer bis zum ersten Spiel)

**Werkzeug gebaut 2026-09-06, 13:12: `tools/claude_play.py`** (Befehle `new`, `show`,
`move`, `note`; Zustand je Aufruf per `analyze_game_log.run` aus `game.log`,
Gegner-Spec als Env vor dem Engine-Import wie `server.py`, Netz-Zuege ueber
`ai_step_net_json` / `ai_start_tile_json`, Endwertung ueber `end_scoring_json`,
Manifest je Partie mit Seed, Erstspieler, Modell, Sims, Spec, Kontrakt-Hash;
Partien unter `evaluations/artifacts/claude_play/<id>/`). Nur `py_compile` und
Import geprueft; **Rauchtest steht aus**, weil die CPU belegt ist (Champion-Kante
A, danach b06-Abnahme). **g01 (2026-09-06, 18:46-19:5x, drei Agenten-Laeufe wegen zweier Werkzeug-Blocker; Seed
20260906, Claude Spieler 0 und Erstspieler, Gegner Champion `v24-b06` mit K3-P @400):
Claude 72 : 42 Netz, Claude gewinnt.** 78 Claude-Zuege; Endwertung Claude Diagonale +10,
Aussenfelder +9, Spezialfelder -9; Netz Diagonale 0, Aussenfelder +11, Spezialfelder -12.
Log `evaluations/artifacts/claude_play/g01/game.log` (433 Zeilen, Server-Format), Notizen
`notes.md` (13 Zeilen). Protokoll des Agenten (Behauptungen, vom Koordinator noch nicht
am Log nachgeprueft):
1. Runde 1 und 3: das Netz zog verdeckt vom Stapel, bis der Punktestand von 5 auf 0 bzw.
   6 auf 1 fiel (je 5 Punkte fuer eine Platte); bei Stand 0 sind weitere Zuege gratis.
2. Runde 1-3: Reihe 2 (rot 3/3) lag unplatzierbar, das Netz legte zwei Platten in die
   Kuppelzeile 2 ohne rot-Zelle (Rotation ohne Ruecksicht auf die wartende volle Reihe).
3. Runde 3: Kachel 7 auf Slot (1,1) rot 180 setzte das gesperrte Spezialfeld auf z2c2,
   eine Zelle der eigenen Hauptdiagonale bei ausliegender Diagonal-Wertungsplatte;
   Diagonale des Netzes damit strukturell tot (0 gegen 10 Punkte).
4. Runde 3: fast fertige Reihe 6 (tuerkis 5/6) nicht geschlossen, obwohl genau ein
   tuerkis auf dem Tisch lag (in die 1er-Reihe gelegt).
5. Runde 5: Chipwahl ohne Ruecksicht auf die kuerzeste Luecke (zwei ungenutzte Chips).
6. Partieende mit drei angefangenen langen Reihen (par.8.13-Muster).
Eigene Fehler des Agenten: Startplatte mit Spezialfeld auf dem unwahrscheinlichsten
Platz, Chips zu frueh ausgegeben, Slots (1,2)/(2,1) bis Runde 4 frei gelassen (-9
Spezialfelder). Werkzeug-Maengel notiert: `KI:`-Zeile zeigt Aktionsbeschreibung mit
falschen Zaehlern, gefuelltes Spezialfeld nicht vom leeren unterscheidbar.
Restprogramm: 9 Partien (4 als Erst-, 5 als Zweitspieler).
**PAUSIERT (Nutzer 2026-09-06, 23:45, woertlich: "die kannst pausieren, die machen wir
vermutlich mit v25 weiter"):** die neun Partien laufen nicht gegen v24-b06; Wiederaufnahme
voraussichtlich gegen den v25-Champion, Aufruf und Agenten-Auftrag wie in STATUS
Abschnitt 1 der Uebergabe vom 2026-09-06 21:46 beschrieben (g02-g05 `--claude-side 0`,
g06-g10 `--claude-side 1 --first-player 0`, Halter davor, Marke danach loeschen).

**WIEDERAUFNAHME 2026-09-10/11 (Nutzer-Auftrag: g02-g05 gegen den amtierenden Champion).
g02 (Seed 20260911, Claude Spieler 0 UND Erstspieler, Gegner `v27-b01_brierbest` @400, Spec
`models/frozen_champions/v27-b01/spec.json`; Gegner und Spec-Pfad aus `manifest.json` der
Partie): Claude 55 : 43 Netz, Claude gewinnt.** 77 Claude-Zuege, Log
`evaluations/artifacts/claude_play/g02/game.log` (351 Zeilen), Notizen `notes.md`.
Wertungsplatten dieser Partie: Spezialfelder (-3 je leerem Feld), Aeussere Felder (+1 je
Randfliese), Farbenreiche Reihen (+4 je Reihe mit >= 5 Farben) -- KEINE Spalten-, Diagonal-
oder Eckplatte.

**Endwertung je Kriterium** (game.log Z. 344-351): Claude Spezialfelder -3, Aeussere Felder
+12, Farbenreiche Reihen +4 (Summe +13); Netz Spezialfelder -9, Aeussere Felder +11,
Farbenreiche Reihen 0 (Summe +2).

**Standard-Kennzahlen** (aus dem Endraster der `show`-Ausgabe, n = 1 Partie, Grundmenge
Endstellung, Einheit Zellen bzw. Punkte):

- *Reihenauslastung Kuppel*: Claude 21 Steine (z0 5/6, z1 6/6, z2 5/6, z3 4/6, z4 1/6,
  z5 0/6); Netz 16 (z0 4, z1 4, z2 2, z3 2, z4 2, z5 2).
- *Spaltenauslastung*: Claude 0 volle Spalten, hoechste Spalte 5 (Spalte 5), drei Spalten
  mit >= 4; Netz 2 VOLLE Spalten (0 und 1), dort liegen 12 seiner 16 Steine.
- *Strafleistenauslastung*: Claude 8 Fliesen (R3 vier = -10, R5 vier = -10, eine weitere
  lief in den Turm) plus Startmarker in R3 und R4 (-4), zusammen -24; Netz 5 Fliesen
  (R2 vier = -10, R3 eine = -1) plus Startmarker in R1, R2, R5 (-6), zusammen -17 nominal,
  davon -12 in R2 durch die Null-Klammer wirkungslos (Z. 148).
- *Punkte und Marge*: 55 : 43, Marge +12 fuer Claude.

**Beobachtungen** (Zeilen in `game.log`):

1. **Stapel-Ziehungen 28, davon 23 bei Punktestand 0** (Z. 26-38, 94-102, 172-193, 263).
   Runde 1: das Netz zog den KOMPLETTEN Reststapel, 13 von 13 Platten, fuer EINE Platte und
   legte 12 zurueck (Z. 39); die ersten fuenf Ziehungen verbrauchten seinen gesamten
   Startvorrat (5 -> 0, Z. 26-30), die restlichen acht waren gratis. Runde 2: 9 Ziehungen,
   alle bei 0. Runde 3: 5, alle bei 0. Runde 4, bei Stand 12: genau EINE. Das g01-Muster ist
   damit bestaetigt und geschaerft: bei Stand 0 wird die verdeckte Ziehung zur vollstaendigen
   Durchsicht des Stapels, bei positivem Stand zieht das Netz sparsam.
2. **Die Null-Klammer deckte eine ganze Runde**: das Netz stand ab Runde 1 auf 0 und nahm in
   Runde 2 vier Strafleisten-Fliesen plus Startmarker (-12, Z. 148) ohne jede Wirkung.
3. **Spaltenbau ohne Spaltenplatte**: es baute Spalte 0 und Spalte 1 voll, obwohl "Vertikale
   Reihen" nicht auslag, und liess dafuer 3 Spezialfelder leer (-9) und jede farbenreiche
   Reihe aus. Kandidat fuer eine Sonde: Spaltenpraeferenz gegen die tatsaechlich ausliegenden
   Wertungsplatten.
4. **Senken-Disziplin**: das Netz hielt lange Musterreihen (R3 mit 4, R5 mit 6 Plaetzen) bis
   zum Rundenende leer und konnte die Reststeine strafarm aufnehmen.
5. **Gezieltes Wegnehmen**: dreimal nahm es genau den Stein, den Claude als naechstes
   brauchte (R3 die zwei Blau der grossen Fabrik, R4 das letzte Tuerkis, R5 das letzte Rot).
6. **Werkzeug, par.9 Punkt 2 erneut belegt**: die `KI:`-Zeile meldete "Reihe 4 [4/4]
   (+1 Strafleiste)", waehrend der Zustand danach R3:S3/4 und eine LEERE Strafleiste zeigte.

**Eigene Fehler:**

a. Runde 3 und Runde 5 waren alle sechs Musterreihen belegt oder farblich festgelegt; am
   Rundenende war jeweils nur noch der Zug auf die Strafleiste legal (zweimal -10). Das Netz
   machte es umgekehrt (Beobachtung 4). Teuerster Fehler der Partie: 20 Punkte.
b. In Runde 5 hatte z1 keine freie Normalzelle mehr, R1 war damit eine Zwangsraeumungs-Falle
   und schied als Senke aus.
c. Startmarker zweimal genommen (-4); der Tempo-Gewinn in Runde 4 wurde durch Beobachtung 5
   wieder eingesammelt.

**g03 (2026-09-11; Seed 20260912, Claude Spieler 0, NETZ Erstspieler, Gegner
`v27-b01_brierbest` @400, Spec `models/frozen_champions/v27-b01/spec.json` aus dem Manifest):
Claude 66 : 48 Netz, Claude gewinnt.** 77 Claude-Zuege, Log 354 Zeilen. Wertungsplatten:
Eckplatten (3 Pkt je vollstaendige obere, 8 je untere Eckplatte), Farbenreiche Reihen,
Spezialfelder.

**Endwertung je Kriterium** (game.log Z. 344-354): Claude Eckplatten +6, Farbenreiche Reihen
+4, Spezialfelder 0 (Summe +10); Netz Eckplatten +11, Farbenreiche Reihen 0, Spezialfelder -9
(Summe +2).

**Standard-Kennzahlen** (Endraster, n = 1 Partie, Grundmenge Endstellung, Einheit Zellen bzw.
Punkte):

- *Reihenauslastung Kuppel*: Claude 21 Steine (z0 6/6, z1 6/6, z2 4, z3 3, z4 1, z5 1);
  Netz 19 (z0 6/6, z1 5, z2 2, z3 2, z4 2, z5 2).
- *Spaltenauslastung*: je 1 volle Spalte (Claude Spalte 5, Netz Spalte 0); Claude zusaetzlich
  zwei Spalten mit 4, das Netz eine mit 5.
- *Strafleistenauslastung*: Claude 6 Fliesen (R2 1, R3 1, R4 4) plus Startmarker in R2 und R5,
  Rundenstrafen -3/-1/-10/-2 = -16, dazu 1 Punkt fuer die einzige eigene Stapelziehung;
  Netz 6 Fliesen plus Startmarker in R1, R3, R4, Rundenstrafen -2/-3/-5/-6 = -16.
- *Punkte und Marge*: 66 : 48, Marge +18 fuer Claude.

**Beobachtungen** (Zeilen in `game.log`):

1. **Die Ziehzahl haengt am Punktestand, nicht an der Stellung** (Z. 26-38, 94-102, 172, 263).
   Netz-Ziehungen gesamt 24: Runde 1 dreizehn (die ersten fuenf verbrauchten den gesamten
   Startvorrat 5 -> 0, die uebrigen acht gratis), Runde 2 neun (eine kostete den letzten
   Punkt, acht gratis), Runde 3 GENAU EINE bei Stand 11 -> 10, Runde 4 GENAU EINE bei
   28 -> 27. Zusammen mit g02 (28 Ziehungen, 23 bei Stand 0) ist das Muster dreimal belegt:
   bei Stand 0 wird die verdeckte Ziehung zur vollstaendigen Stapel-Durchsicht, bei
   positivem Stand zieht das Netz genau einmal.
2. **Zwangsraeumung der langen Musterreihe, zweimal** (Z. 262, 330): "Musterreihe 6 (gelb)
   nicht platzierbar -> 2x Strafleiste" in Runde 4 und dasselbe mit tuerkis in Runde 5. In
   der Kuppelzeile z5 des Netzes waren nur blau- und rot-Zellen frei; es legte trotzdem
   zweimal eine nicht platzierbare Farbe in die 6er-Reihe und zahlte je zwei Strafleisten-
   Fliesen. Das ist derselbe Fehler, den Claude in g02 gemacht hat, hier vom Netz.
3. **Strafleiste genommen, obwohl eine leere 6er-Reihe frei war** (Z. 301-302): "KI: 1x rot
   von F4 -> Strafleiste (-1)", waehrend die eigene Musterreihe 6 leer war und den Stein
   strafffrei aufgenommen haette. Spaeter fuellte es dieselbe Reihe mit tuerkis, das dann
   zwangsgeraeumt wurde (Beobachtung 2).
4. **Eckstrategie erkannt**: das Netz besetzte beide unteren Ecken frueh mit SPEZIAL-Platten
   (Spezialfeld = die vierte Zelle gratis) und holte 11 Eckpunkte gegen Claudes 6. Es
   bezahlte das mit -9 Spezialfeldern an anderer Stelle; unter dem Strich blieben ihm 2
   Endwertungspunkte gegen 10.
5. **Gezieltes Wegnehmen** wie in g02: in Runde 4 nahm es unmittelbar nach Claudes
   Plattenzug die zwei letzten Tuerkis, die Claudes Reihe 3 fehlten.

**Eigene Fehler:**

a. Runde 4: Claude zahlte -10 Strafleiste, um EIN Blau aus einem Mondstapel freizugraben
   (zwei Schwarz Ueberlauf, zwei Rot obendrauf). Der Zug war den Preis wert (er schloss die
   obere Zeile, eine Ecke und ein Spezialfeld, zusammen 13 Punkte), aber der Engpass entstand
   vorher: das freie Blau der grossen Fabrik wanderte in den Mondpool, wo das Netz es nahm.
b. Runde 2: Startmarker genommen (-2), weil nach dem eigenen Zug auf die Sonnenseite der
   grossen Fabrik JEDER Mondzug den Pool beruehrte. Wer die grosse Fabrik anzapft, macht
   damit alle folgenden globalen Mondzuege markerpflichtig.
c. Runde 2: Reihe 2 auf z2c0 statt auf die Wildzelle z2c2 gelegt (1 statt 3 Punkte), um die
   Wildzelle aufzusparen; die Flexibilitaet wurde spaeter nicht gebraucht.

**g04 (2026-09-11; Seed 20260913, Claude Spieler 0 UND Erstspieler, Gegner
`v27-b01_brierbest` @400, Spec `models/frozen_champions/v27-b01/spec.json` aus dem Manifest):
Claude 36 : 28 Netz, Claude gewinnt.** 76 Claude-Zuege, Log 346 Zeilen. Wertungsplatten:
Spezialfelder, Eckplatten (3/8), Vertikale Reihen (7 Pkt je volle Spalte). Die niedrigste
Punktzahl der Serie auf beiden Seiten: die Auslage warf ab Runde 3 nur noch Spezialplatten
aus, und beide Seiten endeten mit je VIER leeren Spezialfeldern (-12).

**Endwertung je Kriterium** (game.log Z. 339-346): Claude Spezialfelder -12, Eckplatten +3,
Vertikale Reihen +7 (Summe -2); Netz Spezialfelder -12, Eckplatten +3, Vertikale Reihen 0
(Summe -9).

**Standard-Kennzahlen** (Endraster, n = 1 Partie, Grundmenge Endstellung):

- *Reihenauslastung Kuppel*: Claude 17 Steine (z0 5, z1 5, z2 2, z3 2, z4 1, z5 2);
  Netz 16 (z0 4, z1 5, z2 4, z3 1, z4 1, z5 1).
- *Spaltenauslastung*: Claude 1 VOLLE Spalte (Spalte 0, von oben nach unten aufgebaut,
  Platzierungspunkte 3+4+5+6 plus 7 fuer die Wertungsplatte); Netz 0 volle Spalten,
  hoechste Spalte 5 von 6.
- *Strafleistenauslastung*: Claude R3 drei Fliesen (-6), R5 vier Fliesen plus eine in den
  Turm (-10), Startmarker in R3 und R4 (-4), zusammen -20; Netz Startmarker in R1, R2, R5
  (-6), R4 zehn zwangsgeraeumte Fliesen (Strafleiste voll, -10), R5 eine (-1), zusammen -17.
- *Punkte und Marge*: 36 : 28, Marge +8.

**Beobachtungen** (Zeilen in `game.log`):

1. **Ziehzahl am Punktestand, drittes Mal**: 32 Netz-Ziehungen, 26 davon bei Stand 0.
   Runde 1: 21 Ziehungen (die ersten fuenf verbrauchten 5 -> 0, danach 16 gratis), Runde 2:
   9 (alle bei 0), Runde 3: GENAU EINE bei 9 -> 8, Runde 4: GENAU EINE bei 17 -> 16. Damit
   ist das Muster in g02, g03 und g04 identisch: Stand 0 = Stapel durchsuchen, Stand > 0 =
   genau eine Ziehung.
2. **Zwangsraeumung, gross** (Z. 262-263): "Musterreihe 5 (schwarz) nicht platzierbar ->
   5x Strafleiste" UND "Musterreihe 6 (blau) nicht platzierbar -> 5x Strafleiste" in
   derselben Runde. Das Netz hatte eine volle 5er- und eine volle 6er-Reihe gefuellt, ohne
   dass die zugehoerige Kuppelzeile eine passende freie Zelle hatte: ZEHN Steine auf einmal
   verloren, Strafleiste voll (-10). Zusammen mit g03 (zweimal je zwei Steine) ist das der
   vierte Beleg: das Netz prueft beim Fuellen der langen Musterreihen nicht, ob die Zielzeile
   die Farbe ueberhaupt aufnehmen kann.
3. **Der Vergleich der Endwertung**: identische Spezialfeld-Strafe (-12 zu -12), identische
   Eckpunkte (3 zu 3), Unterschied allein bei der Spalte (7 zu 0). Der Sieg kam aus dem
   Spaltenbau, nicht aus der Endwertung im Uebrigen.

**Eigene Fehler:**

a. Runde 5: einen Schwarz-Stein in die leere Reihe 4 geparkt, obwohl die Kuppelzeile z3 nur
   noch tuerkise Zellen frei hatte -> Zwangsraeumung, ein Stein auf die Leiste. Genau der
   Fehler aus Beobachtung 2, in klein.
b. Runde 5: am Rundenende waren alle sechs Musterreihen farblich festgelegt, sodass drei
   erzwungene Rot-Zuege -7 kosteten (dieselbe Senken-Falle wie in g02).
c. Ab Runde 3 gab es nur noch Spezialplatten; zwei davon landeten in der unteren Slotreihe,
   wo R4/R5 nie drei Zellen fuellen konnten (-6 davon). Frueher haette man mit Ziehungen
   (1 Punkt je Zug) Wildplatten sichern koennen, solange der Stapel noch welche hatte.

**g05 (2026-09-11; Seed 20260914, Claude Spieler 0, NETZ Erstspieler, Gegner
`v27-b01_brierbest` @400, Spec `models/frozen_champions/v27-b01/spec.json` aus dem Manifest):
Claude 50 : 55 Netz, NETZ GEWINNT** -- die erste Niederlage der Serie. 77 Claude-Zuege, Log
331 Zeilen. Wertungsplatten: Mehrfarbige Felder (2 Pkt je Wildfeld, aber nur wenn ALLE
belegt sind), Aeussere Felder, Farbenreiche Reihen.

**Endwertung je Kriterium** (game.log Z. 324-331): Claude Mehrfarbige Felder +8 (alle vier
Wildfelder belegt), Aeussere Felder +9, Farbenreiche Reihen +4 (Summe +21); Netz Mehrfarbige
Felder 0 (zwei Wildfelder leer), Aeussere Felder +9, Farbenreiche Reihen 0 (Summe +9).
Claude gewann die Endwertung mit 21:9 und verlor die Partie trotzdem.

**Standard-Kennzahlen** (Endraster):

- *Reihenauslastung Kuppel*: Claude 18 Steine (z0 5, z1 5, z2 3, z3 3, z4 2, z5 0);
  Netz 20 (z0 4, z1 4, z2 4, z3 2, z4 2, z5 4).
- *Spaltenauslastung*: keine volle Spalte auf beiden Seiten; Claude hoechste Spalte 5
  (Spalte 3), zwei Spalten mit 4.
- *Strafleistenauslastung*: **Claude -32 in Strafen** (R1 Marker -2, R2 -12 = Leiste voll
  plus Marker, R3 -12 dito, R4 -3, R5 -3), davon zweimal die volle Leiste; Netz -8 (Marker
  in R4 und R5, dazu drei zwangsgeraeumte Fliesen in R5). Das ist die Partie in einer Zahl:
  24 Strafpunkte Unterschied bei 5 Punkten Endabstand.
- *Punkte und Marge*: 50 : 55, Marge -5.

**Beobachtungen** (Zeilen in `game.log`):

1. **Die Ziehzahl folgt dem Punktestand -- Gegenprobe**: in dieser Partie fiel das Netz NIE
   auf 0 und zog folglich nur SIEBEN Mal insgesamt (Runde 1 vier Ziehungen von 5 auf 1,
   danach je genau eine bei 4->3, 13->12, 28->27). In g02/g03/g04 dagegen 28/24/32
   Ziehungen, jeweils mit langen Serien bei Stand 0. Damit ist die Regel in beide
   Richtungen belegt: das Netz zieht sparsam, solange Punkte kosten, und durchsucht den
   Stapel, sobald sie es nicht mehr tun.
2. **Zwangsraeumung, fuenfter Beleg** (Z. 310): "Musterreihe 4 (gelb) nicht platzierbar ->
   3x Strafleiste".
3. **Das Netz gewinnt hier ohne Endwertung**: 9 Endwertungspunkte gegen 21, aber ein
   Vorsprung von 17 aus dem laufenden Spiel. Sein Spiel ist auf Platzierungspunkte und
   Strafvermeidung gebaut, nicht auf die ausliegenden Wertungsplatten -- dasselbe Bild wie
   in g02 (Spaltenbau ohne Spaltenplatte) und g04 (-12 Spezialfelder).

**Eigene Fehler (diese Partie hat Claude verloren, nicht das Netz gewonnen):**

a. **Runde 2 und Runde 3 je -12**: beide Male waren am Rundenende alle sechs Musterreihen
   farblich festgelegt, und die Reststeine (Tuerkis, Rot) hatten in keiner Kuppelzeile eine
   freie Zelle. Dieselbe Senken-Falle wie in g02 und g04, hier zweimal in Folge und
   spielentscheidend. Die Lehre steht damit dreimal im Protokoll: **eine lange Musterreihe
   muss bis zum Rundenende eine Farbe aufnehmen koennen, die noch auf dem Tisch liegt.**
b. Runde 1: den Startmarker fuer drei Blau genommen (-2), obwohl der Zug nicht nötig war;
   in Runde 2 und 3 kam er nochmals dazu, weil nach dem Anzapfen der grossen Fabrik jeder
   globale Mondzug den Pool beruehrte.
c. Reihe 5 (6 Plaetze) wurde in Runde 1 mit einem einzelnen Schwarz belegt und blieb damit
   die ganze Partie als Senke unbrauchbar; genau dieser Stein haette die spaeteren
   Zwangszuege aufgefangen.
**g06 (2026-09-11; Seed 20260915, Claude Spieler 1, NETZ Erstspieler, Gegner
`v28-b02_brierbest` @400, Spec `models/frozen_champions/v27-b01/spec.json` aus dem Manifest):
Claude 70 : 64 Netz, CLAUDE GEWINNT** -- erste Partie gegen die v28-Generation. 79
Claude-Zuege. Wertungsplatten: Mehrfarbige Felder (2 Pkt je Wildfeld, nur wenn ALLE belegt),
Diagonale Reihen (10 Pkt je vollstaendige Diagonale), Farbenreiche Reihen.

**Endwertung je Kriterium** (Manifest `result.end_scoring`): Claude Mehrfarbige Felder +6
(alle drei Wildfelder belegt), Diagonale 0, Farbenreiche Reihen +4 (Summe +10); Netz in
ALLEN DREI Kriterien 0 (Summe 0). Das Netz holte seine 64 Punkte vollstaendig aus dem
laufenden Spiel.

**Standard-Kennzahlen** (Endraster):

- *Reihenauslastung Kuppel*: Claude 21 Steine (z0 5, z1 6, z2 5, z3 4, z4 1, z5 0);
  Netz 18 (z0 4, z1 4, z2 3, z3 3, z4 2, z5 2).
- *Spaltenauslastung*: **das Netz hatte ZWEI volle Spalten** (Spalte 0 und 1, je 6 von 6),
  obwohl keine Spaltenplatte im Spiel war; Claude keine volle Spalte, hoechste Spalte 5
  (Spalte 3), vier Spalten mit >= 4.
- *Strafleistenauslastung*: Claude -15 (R1 Marker -2, R2 -6 aus drei Zwangssteinen, R3 -1,
  R4 -3 = Marker plus ein Stein, R5 -3 aus zwei Steinen); Netz -8 (Marker in R2 und R3,
  je -2; R4 -1; R5 -3). Differenz 7 Strafpunkte bei 6 Punkten Endabstand.
- *Punkte und Marge*: 70 : 64, Marge +6.

**Stapelziehungen**: Netz VIER, alle einzeln und alle bei Punktestand > 0 (5->4, 7->6,
12->11, 28->27); Claude keine. Das Netz fiel in dieser Partie nie auf 0.

**Beobachtungen**:

1. **Plattenblind, aber stark**: 0 von 10 moeglichen Endwertungspunkten ueber drei
   Kriterien, und trotzdem 64 Punkte. Zwei seiner drei Wildfelder blieben leer, keine
   Reihe erreichte fuenf Farben, keine Diagonale wurde geschlossen. Vierter Beleg derselben
   Linie (g02, g04, g05, g06).
2. **Spaltenbau laeuft unabhaengig von der Wertungsplatte**: zwei volle Spalten ohne
   Spaltenkriterium. Das passt zum Strukturbefund "Champion vollendet keine Spalten" nur
   dem Anschein nach: er vollendet sie hier sehr wohl -- nur zahlt es in dieser Auslage
   nichts. Kandidat fuer eine eigene Sonde (Spaltenquote bedingt auf die ausliegende Platte).
3. **Die Chip-Aufdeckung entscheidet, wer den Restmuell frisst.** Bonuschips liegen unter
   den letzten Steinen einer Fabrik. Wer den letzten Stein raeumt, deckt den Chip fuer den
   Gegner auf. In R2 und R5 hat mich genau das getroffen: die KI nahm den einzigen
   aufgedeckten Chip, danach war der Steinblock meine einzige legale Aktion.
4. Das Netz nahm den Startmarker zweimal freiwillig (R2, R3), um zwei Tuerkis bzw. vier
   Gelb in einem Zug zu holen -- es bewertet den Zugriff hoeher als die -2.

**Eigene Fehler:**

a. **R2 -6**: mit dem Schwarz-Zug Fabrik 3 geleert, damit den Chip fuer die KI aufgedeckt,
   und danach blieb als einzige legale Aktion der Dreierblock Rot -> volle Strafleiste.
   Lehre: bei der Restzugrechnung zaehlen die AUFGEDECKTEN Chips, nicht die vorhandenen.
b. **R5, 4 Punkte verschenkt**: R2 mit Gelb gefuellt, um das Wildfeld (2,5) zu belegen --
   Gelb lag aber schon auf (2,2), war also keine fuenfte Farbe. Blau waere richtig gewesen.

**g07 (2026-09-11; Seed 20260916, Claude Spieler 1, NETZ Erstspieler, Gegner
`v28-b02_brierbest` @400, Spec wie oben): Claude 45 : 58 Netz, NETZ GEWINNT.** 77
Claude-Zuege. Wertungsplatten: Aeussere Felder, **Spezialfelder (-3 je LEEREM
Spezialfeld)**, Farbenreiche Reihen.

**Endwertung je Kriterium** (Manifest): Claude Aeussere Felder +10, Spezialfelder -6 (zwei
leer), Farbenreiche Reihen +4 (Summe +8); Netz Aeussere Felder +11, Spezialfelder -9 (drei
leer), Farbenreiche 0 (Summe +2). Claude gewann die Endwertung 8:2 und verlor die Partie um
13 -- dasselbe Muster wie g05.

**Standard-Kennzahlen** (Endraster):

- *Reihenauslastung Kuppel*: Claude 18 Steine (z0 5, z1 6, z2 3, z3 3, z4 1, z5 0);
  Netz 20 (z0 5, z1 5, z2 3, z3 3, z4 2, z5 2).
- *Spaltenauslastung*: Netz eine volle Spalte (Spalte 1), daneben eine mit 5; Claude keine
  volle, hoechste 5 (Spalte 1), zwei Spalten mit >= 4.
- *Strafleistenauslastung*: **Claude -25** (R2 -12 = volle Leiste plus Marker, R4 -10 =
  volle Leiste, R5 -3), Netz -11 (R1 -3, R2 -3, R3 -2, R4 -2, R5 -1). 14 Strafpunkte
  Unterschied bei 13 Punkten Endabstand -- die Partie in einer Zahl.
- *Punkte und Marge*: 45 : 58, Marge -13.

**Stapelziehungen -- der schaerfste Beleg der Serie**: Netz 33 Ziehungen, Claude 3.
Aufgeschluesselt nach Punktestand beim Zug:

| Zug | Stand vorher | Ziehungen in DIESEM Zug |
| --- | --- | --- |
| Netz R1 | 5 | **13** (fuenf bezahlt, ab Stand 0 acht gratis) |
| Netz R2 | 0 | **8** |
| Netz R2 | 0 | **7** |
| Netz R3 | 0 | **4** |
| Netz R4 | 12 | **1** |
| Claude R2 | 7 | 2 |
| Claude R3 | 0 | 1 |

Bei Stand > 0 zieht das Netz genau einmal, bei Stand 0 vier- bis dreizehnmal. Zusammen mit
g06 (nie auf 0, vier Einzelziehungen) und g05 (dieselbe Gegenprobe) ist damit **Arm A der
`PREREG_corpus_behaviour_audit.md` an lebenden Partien bestaetigt**, bevor der Korpuslauf
ueberhaupt gefahren ist.

**Beobachtungen**:

1. Das Netz meidet Spezialplatten NICHT, obwohl sie in dieser Auslage -3 je leerem Feld
   kosten: es endete mit drei leeren Spezialfeldern (-9). Die ausliegende Platte aendert
   sein Plattenwahlverhalten nicht -- dritter unabhaengiger Beleg der Plattenblindheit
   (nach g04 und g06).
2. Es gewinnt trotzdem, weil es beim Platzieren dominiert: +29 in einem einzigen Tiling
   (R4) und +19 in einem zweiten (R5), gebaut aus langen waagerechten und senkrechten
   Linien.
3. Der Null-Klammer-Zug ist bei ihm kein Unfall, sondern ein Werkzeug: es faellt in R1
   bewusst von 5 auf 0 und durchsucht danach den halben Stapel gratis.

**Eigene Fehler:**

a. **R4, rund -5**: Platte #10 auf Slot (2,1) mit Rotation 0 gelegt; dadurch landete ihre
   Schwarz-Zelle in z5 statt in z4, und meine zwei geparkten Schwarz in R4 hatten keine
   Zielzelle mehr -> Zwangsraeumung. Mit Rotation 180 waere (4,3) schwarz gewesen. Die
   Warnzeile des Werkzeugs ("ZWANGSRAEUMUNG beim Tiling") erscheint erst NACH dem Legen.
b. **R2 -12**: dieselbe Senken-Falle wie in g02/g04/g05. Alle sechs Reihen farblich
   festgelegt, danach fegte Aktion C fuenf Gelb und zwei Schwarz als Block herein.
c. `chips 2` verbrauchte ausgerechnet den blau-tragenden Chip fuer eine Zelle, die drei
   beliebige gebraucht haette; damit fehlte R3 die zweite passende Farbe (-1). Die Auswahl
   trifft die Engine, nicht der Spieler (par.9 P.13).

---

**g08 (2026-09-20; Seed 20260917, Claude Spieler 1, NETZ Erstspieler, Gegner
`v31-b01_brierbest` @400, Spec `models/frozen_champions/v31-b01/spec.json`):
Claude 71 : 101 Netz, NETZ GEWINNT um 30.** 45 Claude-Zuege. Wertungsplatten:
Horizontale Reihen (3), Eckplatten (3/8), Vertikale Reihen (7).

**Der Befund der Partie: die Plattenblindheit ist WEG.** Endwertung je Kriterium
(Manifest `result.end_scoring`): Netz Horizontale 6 (zwei volle Zeilen), Eckplatten 14
(drei Eckplatten fertig), Vertikale 14 (zwei volle Spalten) = **34**; Claude Horizontale 0,
Eckplatten 11 ((0,0) und (2,0)), Vertikale 7 (eine volle Spalte) = **18**. Damit dreht sich
das Muster aus g02-g07 um: dort gewann Claude die Endwertung regelmaessig (g06 10:0, g07
8:2) und verlor trotzdem an den Platzierungen. Hier gewinnt das Netz BEIDE Haelften.

**Standard-Kennzahlen** (Endraster, Spezialfliesen mitgezaehlt):

- *Reihenauslastung Kuppel*: Claude 18 Steine (z0 5, z1 4, z2 2, z3 2, z4 3, z5 2);
  Netz 21 (z0 6, z1 6, z2 3, z3 2, z4 2, z5 2). Das Netz fuellt die beiden OBEREN Zeilen
  vollstaendig -- genau die 3-Punkte-Platte, die in dieser Auslage lag.
- *Spaltenauslastung*: Netz zwei volle Spalten (c0, c1); Claude eine volle (c0), dazu eine
  mit 5 (c1) und eine mit 4 (c2).
- *Strafleistenauslastung*: Claude -8 (R1 -2, R2 -5, R4 -1), Netz -10 (R3 -3, R4 -2,
  R5 -5). Erstmals in der Serie ist die Strafleisten-Bilanz fuer Claude die bessere; die
  Niederlage kommt NICHT von dort (g07 war -25 zu -11).
- *Punkte und Marge*: 71 : 101, Marge -30.

**Stapelziehungen**: Netz 4 (je eine in R1-R4, Stand danach 4/6/12/30), Claude 0. Keine
Mehrfachziehung, kein einziger Zug bei Stand 0 -- die Null-Klammer-Ausbeutung aus g05/g07
taucht bei v31-b01 nicht auf, weil es nie auf 0 faellt.

**Beobachtungen**:

1. **Das Netz spielt die Wertungsplatten.** Zwei volle Kuppelzeilen (3 Pkt je Zeile), zwei
   volle Spalten (7 je Spalte) und drei fertige Eckplatten sind keine Nebenprodukte einer
   Linienstrategie: alle drei aktiven Kriterien sind bedient. Gegenprobe noetig (g09/g10),
   ob das die Auslage oder das Netz ist.
2. **Platzierungspunkte bleiben seine Staerke**: 67 Punkte aus dem Spiel gegen meine 53.
3. Die Null-Klammer wird nicht gebraucht: das Netz haelt den Stand durchgehend positiv.

**Eigene Fehler:**

a. **R1 -2 und R2 -5**: zweimal Ueberlauf, weil ein Mondzug (Aktion C) MEHR Steine bringt
   als die Zielreihe fasst -- die Zahl steht nicht in der Zugliste, sie ergibt sich erst aus
   den Stapelspitzen. In R1 waren es 2 Tuerkis in eine Reihe mit einem freien Platz.
b. **Strategisch zu schmal**: der ganze Plan lief auf Spalte 0 plus die linken Eckplatten
   (24 Kriteriumspunkte). Das hat funktioniert (18 von 24 geholt), war aber gegen 34 zu
   wenig -- die zweite Spalte war mit denselben Steinen erreichbar gewesen, wenn R2/R3
   frueher auf c1 statt auf c2 gezielt haetten.

---

**g09 (2026-09-20; Seed 20260918, Claude Spieler 1, NETZ Erstspieler, Gegner
`v31-b01_brierbest` @400, Spec wie g08): Claude 49 : 28 Netz, CLAUDE GEWINNT um 21.**
40 Claude-Zuege. Wertungsplatten: Diagonale Reihen (10 je Diagonale), Horizontale Reihen
(3), **Spezialfelder (-3 je LEEREM Spezialfeld)**.

**Endwertung je Kriterium** (Manifest): Claude Diagonale 10 (Hauptdiagonale komplett),
Horizontale 0, Spezialfelder -6 (zwei von vier leer) = **+4**; Netz Diagonale 0 (Haupt 2/6,
Gegen 4/6), Horizontale 0, Spezialfelder -9 (drei leer) = **-9**. 13 Punkte Unterschied
allein aus der Endwertung, bei 21 Punkten Endabstand.

**Standard-Kennzahlen** (Endraster, Spezialfliesen mitgezaehlt):

- *Reihenauslastung Kuppel*: Claude 18 Steine (z0 5, z1 4, z2 3, z3 4, z4 1, z5 1);
  Netz 19 (z0 5, z1 3, z2 4, z3 3, z4 2, z5 2).
- *Spaltenauslastung*: Claude keine volle Spalte, drei mit 4 (c0, c1, c2); Netz eine volle
  (c0), sonst hoechstens 3. In dieser Auslage zaehlten Spalten nicht -- beide bauten sie
  trotzdem, das Netz staerker.
- *Strafleistenauslastung*: Claude -11 (R2 -6, R4 -3, R5 -2), Netz -18 (R1 -3, R2 -2,
  **R3 -12**, R4 -1).
- *Punkte und Marge*: 49 : 28, Marge +21.

**Stapelziehungen: Netz 25, Claude 2.** Das Muster aus g05/g07 ist zurueck, und diesmal
kostet es das Netz die Partie: in R2 faellt es mit vier bezahlten Ziehungen von 5 auf 0 und
zieht danach **13 weitere gratis**, in R3 noch einmal 9. Der Unterschied zu g08 ist nicht
das Verhalten, sondern die Gelegenheit -- in g08 stand es nie auf 0.

**Beobachtungen**:

1. **Die Plattenblindheit ist NICHT zurueck, aber sie ist auch nicht weg.** Das Netz baute
   wieder die volle Spalte c0 (in g08 das Siegmittel), obwohl Spalten hier NICHT gewertet
   wurden -- und liess drei Spezialfelder leer, obwohl genau das hier -3 je Feld kostete.
   Das passt zu g04/g06/g07 und widerspricht g08: dort waren alle drei aktiven Kriterien
   bedient. Verdacht (ungeprueft): das Netz spielt eine feste Struktur (Spalte c0, lange
   Zeilen), die in g08 zufaellig mit der Auslage zusammenfiel.
2. **Die Diagonale ist ein Claude-Kriterium**: sie kostet je Zelle eine eigene
   Musterreihen-Vollendung (1+2+3+4+5+6 = 21 Fliesen) und bringt keine Linienpunkte, weil
   Diagonalzellen nicht orthogonal benachbart sind. Sie war nur bezahlbar, weil WILD-Zellen
   auf drei der sechs Positionen lagen ((1,1), (3,3) ueber Rotation gewaehlt) und zwei
   Zellen ueber Chips vollendet wurden.
3. **Bonuschips als Fliesenersatz**: drei Reihen (R2, R3, R5) wurden mit Chips vollendet,
   zusammen 8 Chips fuer 3 Kuppelzellen -- darunter (5,5), die letzte Diagonalzelle.

**Eigene Fehler:**

a. **R2 -6 (Runde 2)**: `s m türkis 0` in eine Reihe mit EINEM freien Platz, waehrend vier
   Mondstapel Tuerkis oben liegen hatten. Drei Fliesen fielen auf die Strafleiste. Exakt
   der Fehler aus g08 (dort -2/-5), zweimal in drei Partien: **die Zugliste nennt die
   Stueckzahl eines Mondzugs nicht**, sie steht nur implizit in den Stapelspitzen.
b. Die Gegendiagonale (1/6) blieb liegen; mit derselben Fliesenzahl waeren beide nicht zu
   haben gewesen, die Wahl war richtig.

---

**g10 (2026-09-20; Seed 20260919, Claude Spieler 1, NETZ Erstspieler, Gegner
`v31-b01_brierbest` @400, Spec wie g08): Claude 46 : 72 Netz, NETZ GEWINNT um 26.**
43 Claude-Zuege. Wertungsplatten: Eckplatten (3/8), **Spezialfelder (-3 je LEEREM Feld)**,
Farbenreiche Reihen (4 je Reihe mit >= 5 Farben).

**Endwertung je Kriterium** (Manifest): Claude Eckplatten 3 (nur (0,0)), Spezialfelder -12
(VIER leer), Farbenreiche 8 (z0 und z1) = **-1**; Netz Eckplatten 11 ((0,0) und eine untere),
Spezialfelder -9 (drei leer), Farbenreiche 4 (eine Reihe) = **+6**.

**Standard-Kennzahlen** (Endraster, Spezialfliesen mitgezaehlt):

- *Reihenauslastung Kuppel*: Claude 17 Steine (z0 5, z1 5, z2 3, z3 2, z4 1, z5 1);
  Netz 19 (z0 5, z1 5, z2 4, z3 2, z4 2, z5 1). Fast dasselbe Profil -- beide bauen oben.
- *Spaltenauslastung*: keiner eine volle Spalte; Claude drei mit 4 (c0, c1, c2), Netz zwei
  mit 5 und eine mit 4. Spalten zaehlten in dieser Auslage nicht.
- *Strafleistenauslastung*: Claude -13 (R2 -6, R3 -1, R4 -5, R5 -1), Netz -19 (R1 -2,
  R2 -8, R3 -5, R4 -1, R5 -3).
- *Punkte und Marge*: 46 : 72, Marge -26.

**Stapelziehungen: Netz 28, Claude 0.** Das Netz zieht in R1 dreizehnmal (fuenf bezahlt, von
5 auf 0), in R2 neunmal und in R3 fuenfmal -- alles bei Stand 0, also gratis. Es steht bis
Runde 4 auf 0 und gewinnt trotzdem mit 26 Punkten Abstand.

**Beobachtungen**:

1. **Die Null-Klammer ist bei v31-b01 kein Notnagel, sondern Eroeffnung.** In g09 und g10
   faellt das Netz in Runde 1/2 absichtlich auf 0 und durchsucht dann den halben Kuppelstapel
   gratis; in g10 kostet ihn das nichts und bringt ihm die Plattenwahl fuer die ganze Partie.
   Zusammen mit g05/g07 ist das jetzt in vier Partien belegt (`PREREG_corpus_behaviour_audit.md`
   Arm A1).
2. **Das Spezialfelder-Kriterium schlaegt beide**, aber Claude haerter (-12 zu -9): vier von
   neun Platten auf meinem Brett trugen ein Spezialfeld, und drei davon lagen in den unteren
   Slots, wo die Musterreihen 5 und 6 sie nie freischalten. Der Fehler passierte in Runde 3-4,
   als die AUSLAGE nur noch Spezialplatten hatte -- die Wahl ist dann keine mehr.
3. Farbenreiche Reihen sind dagegen ein Claude-Kriterium (8:4): z0 braucht fuenf
   R0-Vollendungen mit fuenf verschiedenen Farben, das laesst sich ueber die Rotationen der
   drei oberen Platten vorbereiten.

**Eigene Fehler:**

a. **R2 -6 (Runde 2)**: derselbe Mondzug-Ueberlauf wie in g08/g09, diesmal mit drei Gelb, die
   in KEINE Reihe passten (alle sechs waren farblich belegt). **Dritte Partie in Folge mit
   demselben Fehlermuster** -- siehe par.13.
b. **Vier Spezialfelder angenommen** (par.7 g10 Beobachtung 2), ohne vorher zu pruefen, ob die
   unteren Slots ueberhaupt noch freischaltbar sind. Zwei davon haette ich in Runde 3 in die
   oberen Slots legen koennen.


## par.8 Nutzer-Entscheide (2026-09-06, 12:40, woertlich: "partienanzahl 10 ist ok, gegner champ @400 ist ok, uebereinstimmungsmessung nein, werkzeug bleibt dann in tools.")

1. **Zahl der Partien: 10**, je fuenf als Erst- und Zweitspieler. ENTSCHIEDEN.
2. **Gegner: Champion `v23-b01_k3p10` @400** (wie "expert"). ENTSCHIEDEN.
3. **Tiling: Claude legt SELBST** (Nutzer 12:50: "tiling spielst selber"). ENTSCHIEDEN;
   par.3.1 entsprechend: freies Legen je Stein (`tile <reihe> <r> <c>`), Chips und
   Raeumen ausdruecklich, KEINE Loeser-Kandidaten in der Anzeige (sie wuerden die
   eigene Wahl anleiten).
4. **Uebereinstimmungs-Messung (par.4.3): NEIN.** ENTSCHIEDEN; par.4.3 entfaellt,
   die Netz-Vorschlaege werden nicht berechnet.
5. **Weg 2 nur als Rueckfall** (Nutzer 12:50: "weg 2 als rueckfall ist ok"). ENTSCHIEDEN.
6. **Verbleib: das Werkzeug bleibt in `tools/`** (`tools/claude_play.py`).
   ENTSCHIEDEN; par.3.5 entsprechend: kein Abbau nach par.7.
7. **Wer spielt: ein SUBAGENT** (Nutzer 16:46: "Wichtig ist nur dass das Spiel gegen dich
   via subagent gestartet wird. Dein Modell ist zu teuer fuer diese spielerein").
   ENTSCHIEDEN: die Partien fuehrt ein Subagent (Modell Opus, mittlerer Aufwand,
   CLAUDE.md-Vorgabe) ueber `tools/claude_play.py`; der Koordinator startet ihn im
   CPU-freien Fenster, prueft sein Protokoll (par.4.4) nach Regel 0 und registriert
   hier. "Claude" in dieser Prereg meint ab jetzt den Subagenten.

8. **Restprogramm g06-g10: gegen `v28`, sobald es steht (Nutzer 2026-09-11, woertlich:
   "du wirst sobald v28 verfuegbar ist die restlichen spiele gegen v28 machen").** Damit ist
   par.8.2 endgueltig ueberholt (dort stand noch `v23-b01_k3p10`): die zehn Partien der
   Reihe laufen NICHT gegen einen festen Gegner, sondern je gegen den amtierenden Champion
   ihrer Zeit -- g01 gegen v24-b06, g02-g05 gegen v27-b01, g06-g10 gegen v28. Eine
   Siegquote ueber alle zehn ist damit KEINE Groesse: die Partien sind gegen verschiedene
   Gegner gespielt und werden je Block ausgewiesen. Vergleichbar bleibt das Qualitative
   (par.4.4) und, je Gegner getrennt, die sechs Standard-Kennzahlen.

   Seitenwahl wie vorgesehen: `--claude-side 1 --first-player 0`, also Claude als
   ZWEITSPIELER, damit die Reihe am Ende fuenf Partien je Seite hat (g01-g05 waren
   `--claude-side 0`). Gegner ohne `--opponent`, das Werkzeug liest dann `models/champion.txt`
   und loest die Spec ueber das eingefrorene Artefakt auf (par.9 P.6); vor dem Start ist zu
   pruefen, dass im Manifest auch wirklich v28 und dessen Spec stehen.

   **Vor g06: der ausstehende Rauchtest** (par.9 P.10) -- das Werkzeug ist seit den
   Aenderungen vom 2026-09-11 nicht mehr gegen einen lebenden Gegner gelaufen.

## par.9 AUDIT 2026-09-10 (Nutzer-Auftrag "ueberpruefe par.7"), vor der Wiederaufnahme

Geprueft am Code, je Punkt mit Pruefstelle:

1. **Gefuelltes Spezialfeld nicht vom leeren unterscheidbar: STIMMTE, behoben.**
   `cell_char` (`tools/claude_play.py:172-183`) gab fuer `filled == "special"` dasselbe
   `#` zurueck wie fuer ein leeres Spezialfeld. Jetzt: leeres Spezialfeld `#`, gefuelltes
   `@`; Legende in `render` nachgezogen. Reiner Anzeige-Fix, kein Engine-Eingriff.
2. **`KI:`-Zeile mit unzuverlaessigen Zaehlern (g01-Notizen 19:59): NICHT geklaert.**
   Die Zeile zeigt `action.description` aus `ai_step_net_json`; im Hauptpfad wird die
   Beschreibung VOR dem Anwenden gebaut (`engine/src/py.rs:781` gegen `:793`), was die
   beobachteten Nullzaehler ("0x Stein rot von F1") nicht erklaert. Reproduktion braucht
   eine Partie, also die Maschine; bis dahin gilt die Warnung aus par.7: verlaesslich sind
   Raster, Musterreihen-Zeile und die Klartextzeilen in `game.log`, nicht die `KI:`-Zeile.
3. **Die zwei Werkzeug-Blocker aus g01 sind abgeraeumt:** Pass schreibt seit 2026-09-07
   eine eigene Logzeile (`game.rs:816-824`, Kategorie PASS im Replayer); Mondzuege werden
   mit `mond:<farben>` gelistet und angenommen (`claude_play.py:261`, `:314`).
4. **`show` druckt keine Engine-Logzeilen**, nur Raster, Musterreihen, legale Zuege
   (`claude_play.py:408-419`); `drive_ai` druckt je Netz-Zug nur die `KI:`-Zeile
   (`:151`, `:165`). Die volle Engine-Logliste liegt aber in `game.log` auf der Platte
   (`append_log`, `:124-131`), inklusive der Rueckgabe-Reihenfolge der Kuppelplatten mit
   Kachel-ID. Ein Agent, der die Datei liest, sieht sie.
5. **Sichtbarkeit der Rueckgabe-Reihenfolge ist ein offener Nutzer-Entscheid**, kein
   Werkzeugfehler: `game.rs:262-269` registriert vom 2026-08-09, dass der Gegner sie SIEHT;
   `PREREG_dome_stack_information_sets.md` par.4 modelliert sie als unbekannt (dort par.14
   Punkt 3, Lesarten (a)/(b)). **ENTSCHIEDEN 2026-09-10 (Nutzer): nur der Ausfuehrende
   sieht seine Reihenfolge** (Lesart b). Vor der Wiederaufnahme: Engine-Logzeile ohne IDs,
   `claude_play.py` trennt `game.log` (Anzeige, ohne `#`-Zeilen) von `.engine.log` (voll,
   fuer den Replayer); Patch 2026-09-10 vorbereitet, Build und Rauchtest auf freier
   Maschine. Der Agent der Partien liest NUR `show` und `game.log`, nie `.engine.log`
   (in den Auftrag aufnehmen).
6. **Gegner bei Wiederaufnahme:** ohne `--opponent` liest das Werkzeug `models/champion.txt`
   (`claude_play.py:461`, `:470`), also den amtierenden Champion (heute `v26-b01_brierbest`);
   par.8.2 (`v23-b01_k3p10`) und der Kopf (`v25`) sind ueberholt. Der Gegner der Partie steht
   im Manifest je Partie und gehoert beim Registrieren in die Ergebniszeile.

7. **Rauchtest 2026-09-10, 18:15-18:30, GRUEN** (Partie `gsmoke`, Seed 20260910, Claude
   Spieler 0, Gegner `v27-b01_brierbest` @50, Spec ueber den neuen Rueckfall
   `models/frozen_champions/v27-b01/spec.json`): `new` legt `game.log` (nur Anzeige, 0
   Zeilen mit `#`) und `.engine.log` (Kopfzeilen plus voller Strom) an; `move "start 5 2 2 0"`
   wird angenommen, das Netz zieht, `show` rekonstruiert danach aus `.engine.log` ohne
   Divergenz. Der Rauchtest fand den Spec-Fehler des Servers (STATUS Abschnitt 1): ohne den
   Rueckfall brach `new` mit FileNotFoundError ab, waehrend `server.py` an derselben Stelle
   STILL auf Env-Defaults zurueckfiel. **Bereit fuer g02-g10**; Auftrag an den
   Partien-Agenten: nur `show`, `move`, `note` und `game.log` benutzen, `.engine.log` nie
   lesen; `--sims 400`; Gegner ohne `--opponent` (= `models/champion.txt`); je Partie den
   Gegner und den Spec-Pfad aus dem Manifest in die Ergebniszeile.

8. **Die `KI:`-Zeile ist GEFIXT, die Ursache bleibt offen (2026-09-11).** Punkt 2 oben ist
   damit fuer den Spielbetrieb erledigt. Befund aus g02-g05: das ENGINE-Log daneben ist
   korrekt -- dieselbe Aktion steht dort als `2 (2)×`, waehrend die Tool-Zeile
   `0× Stein tuerkis von F1 → Reihe 2 [0/2]` meldete, obwohl die Reihe danach auf 1/2 stand
   (g02 Runde 1), und `[4/4] (+1 Strafleiste)` bei LEERER Strafleiste (g02 Runde 2). Quelle
   ist `action.description` aus `ai_step_net_json`, gebaut in
   `engine/src/mcts.rs::label_search_move` (:624) ueber `tiles_taken` (:599); der Zaehler
   wird dort VOR dem Anwenden aus dem Zustand gelesen, warum er 0 bzw. zu klein herauskommt,
   ist weiter ungeklaert. **Fix im Werkzeug:** `drive_ai` druckt jetzt die sichtbaren
   Logzeilen, die die Engine gerade geschrieben hat (neue Funktion `ai_lines`), statt der
   Beschreibung. Damit sieht der Spieler exakt das, was auch in `game.log` landet. Der
   Engine-Fehler bleibt fuer die Suche selbst folgenlos (die Beschreibung ist reiner
   Anzeigetext), sollte aber bei naechster Gelegenheit nachgesehen werden.

9. **Engine-Luecke: der Validator laesst einen Zug durch, den es nicht gibt (2026-09-11).**
   `validation.rs::validate_small_moon` (:66-85) akzeptiert `SmallFactoryMoon` MIT
   `factory_id`, nimmt also den obersten Stein EINER Fabrik. Aktion C ist laut
   `docs/engine_manual.md` (Phase 1 C) immer global ueber alle Mondbereiche, und
   `generate_valid_moves` erzeugt folgerichtig nur die globale Form (:214). Der Zug ist also
   nur ueber die direkte API erreichbar -- Suche und Self-Play sind nicht betroffen. Der
   Kopf-Docstring dieses Werkzeugs hat ihn als `m1`-`m4` sogar angeboten; das war eine
   Einladung zu einem illegalen Zug. **Fix im Werkzeug:** `m1`-`m4` wird jetzt mit
   Verweis auf das Regelbuch abgewiesen, der Docstring korrigiert. Ob der Validator selbst
   nachgezogen wird, ist ein Nutzer-Entscheid (Engine-Aenderung, Anker-Invarianz faellig).

10. **Drei Bedien-Verbesserungen aus 307 gespielten Zuegen (2026-09-11).**
    (a) `show` nennt jetzt die Pflichten der Runde: `Kuppelplatten x/2, Bonuschips y/2`.
    `dome_tiles_placed_this_round` ist nicht serialisiert (serialize.rs:759), laesst sich
    aber exakt ausrechnen (Startplatte plus zwei je abgeschlossener Runde); in g04 waere die
    Plattenpflicht beinahe verfallen.
    (b) `show` zeigt die **Reihen-Ziele**: je Musterreihe, welche Zellen ihrer Kuppelzeile
    sie noch aufnehmen kann, mit Warnung `ZWANGSRAEUMUNG beim Tiling`, wenn keine Zelle mehr
    passt und alle drei Slots der Zeile belegt sind. Das steht vollstaendig auf dem Brett,
    verletzt die Sichtgleichheit also nicht; es ist die Handrechnung, die jede Runde anfiel
    und die dreimal (g02, g04, g05) zweistellig danebenging.
    (c) Die Zugliste fasst die Zielreihen je Quelle und Farbe zusammen (`s 1 gelb 0-5|floor`)
    statt einer Zeile je Kombination. In Runde 1 waren das mehrere hundert Zeilen; das war
    der groesste Einzelposten am Token-Verbrauch und der Grund, warum `show` meist nur
    gefiltert gelesen wurde.
    **Keine Aenderung** gab es an der Ablehnungs-Ausgabe: `cmd_move` druckt bereits
    `ZUG ABGEWIESEN (...)` und gibt 1 zurueck. Dass drei abgewiesene Zuege in g03/g04
    unbemerkt blieben, lag an der eigenen `grep`-Filterung der Ausgabe, nicht am Werkzeug.
    Lehre fuer den naechsten Auftrag: die Ausgabe von `move` nicht filtern.

    Geprueft: `py_compile` gruen, `compact_rows`, `duty_line`, `row_targets` und `ai_lines`
    an der rekonstruierten Endstellung von g05 gegengerechnet, `s m2 ...` wird abgewiesen.
    **Ein Rauchtest mit lebendem Gegner steht aus** (Maschine belegt durch die v28-Erzeugung)
    und gehoert vor die naechste Partie.

11. **Rauchtest nachgeholt, GRUEN (2026-09-11, g06 Zug 1-3).** Der in Punkt 10 offene Test
    mit lebendem Gegner lief zu Beginn von g06 gegen `v28-b02_brierbest`: die Pflichtzeile
    ("Kuppelplatten 0/2, Bonuschips 0/2"), der Reihen-Ziele-Block und die gruppierte
    Zugliste (`s 1 gelb 0-5|floor mond:blau`) erschienen wie gebaut, die KI-Zeilen kamen aus
    dem Engine-Log statt aus `action.description`. Zwei Partien (156 Claude-Zuege) ohne
    Fehlanzeige.

12. **Werkzeugfehler in g06: `PermissionError` auf `manifest.json` -- und der Gegenzug ging
    verloren (2026-09-11, Runde 2).** OneDrive hatte die Datei waehrend der Synchronisierung
    fuer Sekundenbruchteile gesperrt. Die Stelle ist gefaehrlicher als sie aussieht:
    `drive_ai` ruft `save_manifest` NACH `ai_step_net_json`, aber VOR `append_log` -- der
    schon berechnete Netzzug war damit nur im Speicher und verschwand mit dem Prozess. Die
    Partie selbst blieb konsistent (der Zustand wird bei jedem Aufruf aus `.engine.log`
    rekonstruiert), aber sie stand mit der KI am Zug, und `move` haette nicht durchgekonnt.
    Zwei Gegenmassnahmen gebaut:
    (a) `save_manifest` wiederholt bis zu sechsmal mit 0,5 s Abstand, bevor es aufgibt;
    (b) neues Unterkommando **`step`**, das NUR die KI ziehen laesst, ohne eigenen Zug --
    der Notausgang genau fuer diesen Zustand. In g06 hat er die Partie ohne Verlust
    fortgesetzt.
    Offen (kein Fix, bewusst): die Reihenfolge in `drive_ai` liesse sich umdrehen
    (`append_log` vor `save_manifest`), dann waere der Zug auch ohne Wiederholversuche
    sicher. Das beruehrt die Log-Semantik und gehoert in einen eigenen Zug.

13. **Zwei Bedien-Luecken aus g06/g07, beide haben Punkte gekostet.**
    (a) **Die Zwangsraeumungs-Warnung kommt zu spaet.** `show` warnt erst, wenn die Platte
    schon liegt. In g07 R4 hat genau das -5 gekostet: Platte #10 mit Rotation 0 statt 180
    gelegt, Schwarz landete in z5 statt z4, die zwei geparkten Schwarz in R4 verloren ihre
    Zielzelle. Was fehlt, ist eine **Vorschau je Platzierungskandidat**: welche der eigenen
    belegten Musterreihen nach `d <platte> <slot> <rot>` keine Zielzelle mehr haette. Das
    steht vollstaendig auf dem Brett und verletzt die Sichtgleichheit nicht.
    (b) **`chips <reihe>` hat keine Chipwahl.** Die Engine sucht die Plaettchen selbst aus.
    In g07 R5 verbrauchte sie den einzigen blau-tragenden Chip fuer eine Zelle, die drei
    beliebige gebraucht haette; die danach geplante Vollendung von R3 fiel aus (-1). Ein
    optionales Argument (`chips <reihe> [ids]`) wuerde reichen.

14. **Vier Nachbesserungen aus g06/g07 GEBAUT (2026-09-12), drei davon gegen Fehler, die in
    diesen Partien Punkte gekostet haben.** Alle vier sind reine Brett-Arithmetik und
    verletzen die Sichtgleichheit nicht (dieselbe Begruendung wie bei den Reihen-Zielen,
    P.10b): sie rechnen nur nach, was auf dem Tisch liegt.

    (a) **Platzierungs-Vorschau `placement_warnings`** -- die in P.13a benannte Luecke. Vor
    dem Legen wird fuer JEDE legale Kombination aus Platte, Slot und Drehung geprueft, ob
    danach eine eigene belegte Musterreihe ohne Zielzelle dastuende; ausgegeben werden nur
    die gefaehrlichen, mit zusammengefassten Drehungen:
    `d 7 0 2 rot 90|180  -> R0 B1/1 ohne Zielzelle`. Eine Platte nimmt nie eine Zelle weg --
    gefaehrlich ist nur die LETZTE Platte einer Kuppelzeile, und genau die hat in g07 Runde 4
    rund -5 gekostet.

    (b) **Spezialfeld-Zeilen `special_lines`** -- je leerem Spezialfeld, was seiner Platte
    noch fehlt und was es zahlt: `(4,3) +5, es fehlt: (4,2) G, (5,2) S, (5,3) R`. Das war die
    teuerste Handrechnung der beiden Partien (in g06 drei geplante Freischaltungen mit +4,
    +2 und +6; in g07 zwei leere Felder mit -6).

    (c) **Wertungsplatten-Stand `criteria_lines`** -- je AUSLIEGENDER Platte eine Zeile mit
    dem Stand beider Seiten. Anlass ist ein 4-Punkte-Fehler in g06: R2 wurde mit Gelb
    vollendet, um ein Wildfeld zu belegen, obwohl Gelb in derselben Kuppelzeile schon lag,
    also keine fuenfte Farbe war. Die Zuordnung laeuft ueber den NAMEN der Platte, nicht ueber
    ihre Id -- ein Id-Wechsel in der Engine soll hier nicht still falsch rechnen.

    (d) **Mond-Reihenfolge optional, aber nur wenn eindeutig** (`resolve_moon_order`). Dabei
    ist ein Nebenbefund aufgefallen, der die erste Fassung falsch gemacht haette: **der
    Zuggenerator fuehrt je (Quelle, Farbe, Reihe) nur EINE, kanonische Reihenfolge** --
    abweichende sind trotzdem legal, weil `apply_stone` nur die MENGE der Reststeine prueft.
    Wer die Zahl der Zugeintraege als Mass fuer Wahlfreiheit nimmt, setzt also still den
    Generator-Vorschlag ein; entschieden wird jetzt an der LAENGE der Restliste. Bei echter
    Wahl weist das Werkzeug ab und nennt die Reste samt Vorschlag.

    **Geprueft:** `criteria_lines` und `special_lines` an den rekonstruierten Endstellungen
    von g06 und g07 gegen `result.end_scoring` aus den Manifesten -- die Engine ist hier eine
    unabhaengige Referenz, und alle acht Zahlen stimmen (g06 Wildfelder 6 gegen 0,
    Farbenreiche 4 gegen 0; g07 Aeussere 10 gegen 11, Spezialfelder -6 gegen -9,
    Farbenreiche 4 gegen 0). Dazu **14 neue Unit-Tests** in
    `tools/tests/test_claude_play_board_hints.py`, darunter die g07-Stellung mit Rotation 0
    (Zwangsraeumung) gegen Rotation 180 (kein Verlust) und die Rotationstabelle gegen
    `engine/src/dome.rs:89-97`. Suite 58 Tests gruen. Live-Rauchtest in der Wegwerf-Partie
    `gsmoke2` (nicht Teil der Reihe): Warnung, Kriterien-Zeilen und die Mond-Abweisung
    erschienen wie gebaut; ein dabei gefundener Anzeigefehler (jede Drehung stand vierfach,
    weil `valid_moves` denselben Slot mehrfach fuehrt) ist behoben.

    **Nicht gebaut:** die Chipwahl aus P.13b. `apply_tiling_chips(spieler, reihe)` nimmt
    keine Plaettchenliste; das waere eine Engine-Aenderung und bleibt als solche offen.

## par.10 ZUGKLASSEN-DIFFERENTIAL AUS DEN CLAUDE-PARTIEN (Nutzer 2026-09-12, 17:58: "dann schreib das so ins prereg")

**Befund, der den Absatz traegt:** die Claude-Partien sind die einzige Stelle im Projekt, an der ein
staerkerer Gegner tatsaechlich vorliegt (g02-g05 gegen v27-b01 3:1 fuer Claude, g06/g07 gegen
v28-b02 1:1; `archive/history.md` 2026-09-11). Alle anderen Messungen vergleichen Netze
untereinander oder gegen Heuristiken, die jedes Netz seit v21 zu 82-90 % schlaegt.

**Frage:** an welchen Entscheiden weicht Claude vom Netz ab, und gewinnt danach? Nicht "wie viel
zieht Claude" (das ist die Ziehsucht-Sonde par.9, Stufe 1), sondern WELCHE ZUGKLASSE dem Netz fehlt;
das sagt, welcher Knopf oder welcher Zieltyp ueberhaupt zu bauen waere, bevor man einen baut.

**Instrument (netzfrei fuer Claude, Netz nur als Vergleich, kein Training):**
1. Jede Claude-Partie (`evaluations/artifacts/claude_play/g*/game.log`, Server-Format) wird per
   `analyze_game_log.run` Zug fuer Zug in Zustaende zerlegt (dasselbe Replay wie die Spaltensonde).
2. An jedem Claude-Entscheid (Drafting, Kuppelplatzierung, Startsetzung, Tiling-Schritte, Chips)
   rechnet der Champion mit seinem Arena-Instrument (@400, argmax, ohne Wurzelrauschen, Champion-Spec)
   seinen Zug und den Wurzelwert VOR und NACH Claudes Zug (Sicht Claude).
3. Abweichung = Claudes Zug ungleich Netzzug. Je Abweichung: Aktionsklasse (Quelle x Farbe x Reihe
   bzw. Kuppel-Slot/Rotation, Start, Chips), Runde, Wurzelwert-Differenz (Netzurteil ueber Claudes
   Zug gegen den eigenen) und der Partieausgang aus Claudes Sicht.
4. Aggregation: Abweichungsrate je Klasse und Runde; mittlere Wurzelwert-Differenz je Klasse (wo das
   Netz Claudes Zug fuer schlechter haelt, aber Claude gewinnt, sitzt die Luecke); Rangliste
   Haeufigkeit x Ausgang. Grundmenge: alle Claude-Entscheide der vorhandenen Partien (g01-g07,
   rund 80-90 je Partie), Einheit Entscheide; n ist klein (rund 600), die Sonde ist ein
   Richtungsgeber, kein Verdikt.
5. Ausgabe: JSON mit n/Grundmenge/Einheit, `laufzeit`-Block, Tabelle der zehn haeufigsten
   Abweichungsklassen mit Wurzelwert-Differenz und Ausgang; dazu die Gegenprobe mit einer
   NETZ-gegen-NETZ-Partie gleicher Laenge (Abweichungsrate des Netzes gegen sich selbst unter
   Wurzelrauschen als Rauschboden der Klassen).

**Vorab festgelegte Lesarten:** (a) haeufen sich die Abweichungen mit positivem Ausgang in EINER
Klasse (z. B. Kuppelplatzierung Richtung Spalten, oder Verzicht auf Ziehen), ist das der naechste
Knopf oder das naechste Trainingsziel (Prereg dafuer, kein Bau aus dieser Sonde heraus); (b) sind
sie ueber alle Klassen verteilt, fehlt dem Netz keine Zugklasse, sondern Tiefe (Suchgeschwindigkeit
ist per Nutzer-Entscheid 2026-09-12 kein Hebel mehr, GPU-Pfad und asynchrone Suche sind endgueltig
geschlossen; dann bleibt nur mehr Sims je Zug fuer Tessa gegen Menschen, ohne Motorumbau); (c) haelt das Netz
Claudes Zuege fast ueberall fuer schlechter und Claude gewinnt trotzdem, ist der Value-Kopf die
Luecke (Orakel-Differential wie `PREREG_human_game_oracle_gap.md`).

**Eingetaktet als v29-Begleitprogramm** (nach der Ziehsucht-Sonde, gleiche Logs, gleiches Replay;
Kosten: rund 600 Entscheide x eine Suche @400 = unter 30 min, exklusiv). Mehr Claude-Partien
erhoehen n; die Sitzung dafuer entscheidet der Nutzer.


## AGENTEN-AUFTRAG (Stand 2026-09-13, fuer eine autonome Abarbeitung durch einen Opus-Agenten)

### 1. Ziel und Verdikt-Regel

Zu beantworten ist, was eigenes Spiel gegen das Champion-Netz zeigt, das die Arenen nicht zeigen.
Die Messgroessen sind in **par.4** VOR dem Spielen festgelegt: (1) Ergebnis, Punkte, Marge --
mit der ausdruecklichen Vorab-Hypothese, dass die Frage NICHT ist, ob Claude gewinnt; (2) die
sechs Standard-Kennzahlen je Seite; (3) Uebereinstimmung mit dem Netz ist **ENTFALLEN**
(par.8 Punkt 4, Nutzer: "uebereinstimmungsmessung nein"); (4) **Pflicht: das qualitative
Protokoll** je Partie -- hoechstens drei Stellen mit Logzeile, an denen das Netz aus
Spielersicht falsch spielte, je Stelle die Regel oder das Muster, und ob eine registrierte Sonde
oder ein Knopf das Muster trifft. **Das ist der eigentliche Ertrag: Kandidaten fuer Sonden,
keine Verdikte.** Aus den Zahlen folgt ausdruecklich KEIN Elo-Knoten (Claudes Zuege sind nicht
reproduzierbar im Sinn der Leiter), keine Champion- oder Generatorentscheidung und KEIN
Trainingsmaterial (die Logs gehen NICHT ins Fenster). Fuer den zweiten Programmpunkt, das
Zugklassen-Differential, stehen die Lesarten in **par.10**: (a) haeufen sich Abweichungen mit
positivem Ausgang in EINER Klasse, ist das der naechste Knopf oder das naechste Trainingsziel
(mit eigener Prereg, kein Bau aus der Sonde heraus); (b) sind sie ueber alle Klassen verteilt,
fehlt dem Netz keine Zugklasse, sondern Tiefe; (c) haelt das Netz Claudes Zuege fast ueberall
fuer schlechter und Claude gewinnt trotzdem, ist der Value-Kopf die Luecke.

### 2. Voraussetzungen

- **Wer spielt: ein SUBAGENT** (par.8 Punkt 7, Nutzer 16:46: "Dein Modell ist zu teuer fuer
  diese spielerein"), Modell Opus, mittlerer Aufwand (CLAUDE.md). Der Koordinator startet ihn im
  CPU-freien Fenster, prueft sein Protokoll nach Regel 0 und registriert in par.7.
- **Werkzeug:** `tools/claude_play.py` liegt im Baum und bleibt dort (par.8 Punkt 6). Der letzte
  Rauchtest mit lebendem Gegner ist gruen (par.9 Punkt 11, g06 Zug 1-3), die vier Nachbesserungen
  aus g06/g07 sind gebaut und geprueft (par.9 Punkt 14: Platzierungs-Vorschau, Spezialfeld-Zeilen,
  Wertungsplatten-Stand, Mond-Reihenfolge nur wenn eindeutig; 14 neue Unit-Tests, Suite 58 gruen).
- **Auftrag an den Partien-Agenten, woertlich zu uebernehmen** (par.9 Punkt 7 und Punkt 10):
  nur `show`, `move`, `note`, `step` und `game.log` benutzen, **`.engine.log` NIE lesen** (dort
  steht die Rueckgabe-Reihenfolge mit Kachel-IDs, die laut Nutzer-Entscheid 2026-09-10 nur der
  Ausfuehrende sieht); `--sims 400`; Gegner OHNE `--opponent`, das Werkzeug liest dann
  `models/champion.txt`; je Partie Gegner und Spec-Pfad aus dem Manifest in die Ergebniszeile;
  **die Ausgabe von `move` NICHT filtern** (drei abgewiesene Zuege blieben in g03/g04 durch
  eigene grep-Filterung unbemerkt).
- **Seitenwahl** (par.8 Punkt 8): `--claude-side 1 --first-player 0`, also Claude als
  ZWEITSPIELER, damit die Reihe am Ende fuenf Partien je Seite hat.
- **Gegner je Block, keine Gesamt-Siegquote** (par.8 Punkt 8): g01 gegen v24-b06, g02-g05 gegen
  v27-b01, g06-g10 gegen den v28-Champion. Eine Siegquote ueber alle zehn ist KEINE Groesse.
- **Auslastung:** Spielen ist ein CPU-Auftrag (@400 je Zug) und darf NICHT neben einer laufenden
  CPU-Messung laufen, aber neben einem GPU-Training (par.2, `docs/working_rules.md`).
- **Fuer die beiden Sonden (P2/P3):** die Logs `evaluations/artifacts/claude_play/g*/game.log`
  im Server-Format, der Replayer `tools/analyze_game_log.py` (`Replayer`/`run`) und das
  Arena-Instrument des Champions.

### 3. Schritte

**P1 -- g08 bis g10 spielen (par.6 Punkt 4, par.8 Punkt 1: zehn Partien)**

**VERTAGT 2026-09-16 (Nutzer): die drei Partien kommen erst mit dem SCHLUSSMODELL (v30-Champion,
Fahrplan Nr. 39), als Abschluss nach den Preregs -- nicht gegen v28-b02.**

1. Je Partie: `python -X utf8 tools/claude_play.py new --seed <SEED> --claude-side 1 --first-player 0 --sims 400`,
   dann abwechselnd `show` und `move <Zug>` (Notation par.3.3), `step` als Notausgang, wenn die
   KI am Zug haengen bleibt (par.9 Punkt 12b), `note` fuer das Protokoll. Partie-Verzeichnis
   `evaluations/artifacts/claude_play/<id>/` mit Manifest (Seed, Erstspieler, Modell, Sims, Spec,
   Kontrakt-Hash, Wheel).
   **Dauer:** rund 35-45 Claude-Zuege je Partie, 30-60 min je Partie (ANNAHME, par.5); die
   Rechenzeit je Netz-Zug liegt unter 1 s (ANNAHME aus 6,98 s je Self-Play-Partie @400 bei
   11 Threads, `docs/measured_runtimes.md`) -- die Kosten sind Sitzungszeit, nicht CPU.
   **Bei Abbruch:** der Zustand wird bei jedem Aufruf aus `.engine.log` rekonstruiert, die Partie
   ist also fortsetzbar; bleibt die KI am Zug (PermissionError auf `manifest.json` durch
   OneDrive, par.9 Punkt 12), `step` benutzen.
2. Je Partie das **qualitative Protokoll** (par.4.4) in `notes.md` und die Ergebniszeile in
   par.7 registrieren, mit Gegner und Spec-Pfad aus dem Manifest. Der Koordinator prueft die
   Behauptungen des Agenten am Log nach (Regel 0: Agenten-Befunde sind Behauptungen).

**P2 -- Ziehsucht-Sonde (par.9 / `PREREG_v29_window.md` par.7 Punkt 2)**

3. Ein CPU-Lauf ohne neue Erzeugung, auf dem vorhandenen Korpus; die Spezifikation ist Arm A der
   `PREREG_corpus_behaviour_audit.md` (dort par.2: A1 Ziehungen je Plattenplatzierung, BEDINGT
   auf den Punktestand; A2 Zwangsraeumungen). Der Selbsttest des Werkzeugs laeuft gegen die
   Claude-Logs und muss dort **exakt die Zahlen aus par.7 dieser Datei** liefern -- unter anderem
   die A1-Tabelle aus g06/g07: bei Stand > 0 im Mittel 1,17 (7 Ziehungen in 6 Zuegen, Maximum 2),
   bei Stand 0 im Mittel 6,6 (33 in 5 Zuegen, Maximum 13); n = 12 Zuege mit Ziehung, Grundmenge
   die beiden Partien, Einheit Ziehungen je Plattenzug.
   Reihenfolge im Begleitprogramm: vor oder nach der Leiter-Kante, je nachdem, was die Maschine
   frei hat.

**P3 -- Zugklassen-Differential (par.10, `PREREG_v29_window.md` par.7 Punkt 2b)**

4. Instrument bauen (netzfrei fuer Claude, das Netz nur als Vergleich, kein Training), fuenf
   Punkte genau wie in par.10 registriert:
   (1) jede Claude-Partie `evaluations/artifacts/claude_play/g*/game.log` per
   `analyze_game_log.run` Zug fuer Zug in Zustaende zerlegen (dasselbe Replay wie die
   Spaltensonde);
   (2) an jedem Claude-Entscheid (Drafting, Kuppelplatzierung, Startsetzung, Tiling-Schritte,
   Chips) rechnet der Champion mit seinem Arena-Instrument (@400, argmax, ohne Wurzelrauschen,
   Champion-Spec) seinen Zug und den Wurzelwert VOR und NACH Claudes Zug (Sicht Claude);
   (3) Abweichung = Claudes Zug ungleich Netzzug; je Abweichung Aktionsklasse, Runde,
   Wurzelwert-Differenz und Partieausgang aus Claudes Sicht;
   (4) Aggregation: Abweichungsrate je Klasse und Runde, mittlere Wurzelwert-Differenz je Klasse,
   Rangliste Haeufigkeit x Ausgang;
   (5) Ausgabe als JSON mit n / Grundmenge / Einheit und `laufzeit`-Block, Tabelle der zehn
   haeufigsten Abweichungsklassen, **dazu die Gegenprobe mit einer NETZ-gegen-NETZ-Partie
   gleicher Laenge** (Abweichungsrate des Netzes gegen sich selbst unter Wurzelrauschen als
   Rauschboden der Klassen).
   **Dauer:** rund 600 Entscheide mal eine Suche @400 = unter 30 min, exklusiv (ANNAHME, par.10).
   Grundmenge: alle Claude-Entscheide der vorhandenen Partien (g01-g07, rund 80-90 je Partie),
   Einheit Entscheide; **n ist klein (rund 600), die Sonde ist ein Richtungsgeber, kein Verdikt.**
   Direkt nach der Ziehsucht-Sonde, gleiches Replay.

**P4 -- Offene Werkzeug- und Engine-Punkte aus par.9**

5. **Nicht gebaut, mit Begruendung:** die Chipwahl (par.9 Punkt 13b / Punkt 14 Schlusssatz) --
   `apply_tiling_chips(spieler, reihe)` nimmt keine Plaettchenliste; ein optionales Argument
   `chips <reihe> [ids]` waere eine ENGINE-Aenderung und bleibt als solche offen. In g07 R5 hat
   das einen Punkt gekostet.
6. **Engine-Luecke par.9 Punkt 9:** `validation.rs::validate_small_moon` (:66-85) akzeptiert
   `SmallFactoryMoon` MIT `factory_id`, obwohl Aktion C laut `docs/engine_manual.md` Phase 1 C
   immer global ueber alle Mondbereiche ist und `generate_valid_moves` nur die globale Form
   erzeugt (:214). Der Zug ist nur ueber die direkte API erreichbar, Suche und Self-Play sind
   nicht betroffen; das Werkzeug weist `m1`-`m4` inzwischen ab. **Ob der Validator nachgezogen
   wird, ist Nutzer-Entscheid** (Engine-Aenderung, Anker-Invarianz faellig).
7. **Offener Anzeigefehler par.9 Punkt 8:** die Ursache der falschen Zaehler in
   `action.description` (gebaut in `engine/src/mcts.rs::label_search_move` :624 ueber
   `tiles_taken` :599) ist weiter ungeklaert; das Werkzeug umgeht ihn, indem `drive_ai` die
   sichtbaren Engine-Logzeilen druckt (`ai_lines`). Fuer die Suche folgenlos (reiner
   Anzeigetext), aber bei naechster Gelegenheit nachzusehen.
8. **Reihenfolge in `drive_ai`** (par.9 Punkt 12, bewusst offen): `append_log` vor
   `save_manifest` waere sicherer; das beruehrt die Log-Semantik und gehoert in einen eigenen Zug.

### 4. Auswertung und Registrierung

- **Zahlen mit n, Grundmenge, Einheit**: Partien "n = Partien je Gegner-Block, Grundmenge
  Claude-Partien gegen den jeweils amtierenden Champion, Einheit Siege / Punkte / Marge" --
  **je Block getrennt ausgewiesen, nie ueber alle zehn gepoolt** (par.8 Punkt 8);
  Zugklassen-Differential "n = rund 600 Entscheide, Grundmenge alle Claude-Entscheide der
  Partien g01-g07, Einheit Entscheide"; Ziehsucht "n = Zuege mit Ziehung, Grundmenge
  Plattenzuege, Einheit Ziehungen je Zug", bedingt auf den Punktestand.
- **Die sechs Standard-Kennzahlen** je Seite (par.4.2) aus `tools/analyze_game_log.py` und
  `tools/probes/tiling_geometry_probe.py`, verglichen mit den Mensch-Logs und den Netz-Arenen.
  **Endstand aus den Endwertungszeilen, NICHT aus `# SPIELENDE`**
  (`PREREG_difficulty_levels.md` par.2.4: die Zeile weicht in allen 33 Server-Logs ab).
- **Registrierung in par.7** (Ergebnisse je Partie plus Protokoll) und, fuer das Differential, in
  einem eigenen Ergebnis-Absatz zu par.10; **Zeile-1-Kopf im selben Zug** nachziehen, danach
  sofort `python tools/generate_prereg_index.py`.
- **STATUS.md Abschnitt 1 und Abschnitt 4** sowie `archive/history.md` fortschreiben.
- **Rueckwaerts-Pruefung**:
  `grep -rn "claude_play\|Ziehsucht\|g06\|g07\|Zugklassen" evaluations/ docs/ tools/`
  -- betroffen sind mindestens `PREREG_corpus_behaviour_audit.md` par.7 (Arm A1 stuetzt sich auf
  die Zahlen aus par.7 hier), `PREREG_v29_window.md` par.7 Punkt 2/2b,
  `PREREG_difficulty_levels.md` par.5 Stufe 4 (die Ziehsucht zaehlt dort nicht als Aussetzer),
  `PREREG_score_clamp_incentive.md` par.10/par.11.
- **Laufzeit-Zeilen** in `docs/measured_runtimes.md` (Sondenlauf Zugklassen-Differential mit n
  Entscheiden; Antwortzeit je Zug liefert erst `PREREG_difficulty_levels.md` Stufe 1 -- bis dahin
  bleibt par.5 hier eine ANNAHME und ist so zu markieren).
- **Elo-Register: NICHTS.** par.4 schliesst einen Elo-Knoten ausdruecklich aus.

### 5. Stopp-Punkte fuer den Nutzer

- **Ob es mehr als zehn Partien gibt** (par.10 Schlusssatz: "Mehr Claude-Partien erhoehen n; die
  Sitzung dafuer entscheidet der Nutzer"). **Nutzer fragen.**
- **Chipwahl in der Engine** (`apply_tiling_chips` mit Plaettchenliste) und **Validator-Fix fuer
  `validate_small_moon`**: beides Engine-Aenderungen mit faelliger Anker-Invarianz --
  Nutzer-Entscheid, kein Agenten-Bau.
- **Jeder Knopf und jedes Trainingsziel, das aus dem Zugklassen-Differential folgt**, braucht eine
  eigene Prereg (par.10 Lesart (a): "kein Bau aus dieser Sonde heraus").
- **Die Logs gehen nicht ins Trainingsfenster** (par.4); ein Arm "Claude-Logs als Traeger" waere
  eine eigene Prereg.
- **Kein Push, keine Loeschung** ohne pfadgenaue Freigabe; das Werkzeug bleibt in `tools/`
  (par.8 Punkt 6).

### 6. Abhaengigkeiten und Reihenfolge

**Vorher:** ein CPU-freies Fenster (Spielen neben einem GPU-Training ist erlaubt, neben einer
Arena nicht). Die Nachbesserungen und der Rauchtest sind erledigt (par.9 Punkte 11 und 14).
**Reihenfolge im Begleitprogramm** (`PREREG_v29_window.md` par.7): Punkt 2 Ziehsucht-Sonde, dann
Punkt 2b Zugklassen-Differential auf demselben Replay (unter 30 min), beide vor dem teuren
Tiling-Umbau (Punkt 2c) und in derselben Gruppe wie der Korpus-Verhaltens-Audit
(`PREREG_corpus_behaviour_audit.md`), weil alle denselben Befund bearbeiten.
**Danach:** was das Differential in EINER Klasse zeigt, wird zu einer eigenen Prereg und
gegebenenfalls zu einem v30-Rezept-Knopf (`PREREG_v29_window.md` par.8 Punkt 3).

## par.11 SICHTGLEICHHEIT DES SPIELFENSTERS, BEIDE RICHTUNGEN (Audit 2026-09-13, Nutzer-Auftrag "pruefe ob sichtgleichheit herrscht in beide richtungen")

**Abgrenzung zuerst.** `PREREG_stack_top_feature.md` fuehrt die Inventur NETZ gegen MENSCH AM TISCH
(par.15/par.16, P.1-P.15). Dieser Absatz fragt etwas anderes, das dort nicht steht: gilt
Sichtgleichheit zwischen **dem Spielfenster `tools/claude_play.py`** und **dem Netz**, gegen das
in g02-g07 gespielt wurde? Das ist die Frage, an der der Wert dieser sechs Partien haengt. Wo sich
die Befunde mit P.9/P.11/P.14 decken, steht der Verweis dabei.

**Verdikt: Sichtgleichheit gilt in KEINE der beiden Richtungen.** Vier Stellen sehe ich mehr als
das Netz, zwei sieht das Netz mehr als ich. Alle Pruefstellen in dieser Sitzung selbst nachgelesen.

### par.11a Ich sehe MEHR als das Netz

1. ~~**Mondstapel der kleinen Fabriken.**~~ **WIDERLEGT durch Nutzer-Regelauskunft
   (2026-09-13, woertlich: "kleine fabriken haben immer nur einen stapel. die grosse fabrik hat
   einen pool", "und mehr als 3 fliesen pro stapel gibt es nicht"), am Code bestaetigt.** Die
   Rundenvorbereitung leert `sun_tiles` UND `moon_stacks` bei jedem Rundenanfang
   (`state.rs:467-468`), und `place_on_moon` hat genau einen Produktionsaufrufer: den Sonnenzug
   (`execution.rs:154`), der die Sonnenseite dabei leert. Je Fabrik und Runde entsteht damit
   HOECHSTENS EIN Stapel, und er ist hoechstens 3 Fliesen hoch (`TILES_PER_SMALL_FACTORY = 4`,
   `state.rs:17`, minus mindestens eine genommene). Die Encoder-Sicht -- erster Stapel, oberste
   drei Positionen in Reihenfolge (`features.rs:498-517`) -- deckt den vollen Stapel also in jedem
   erreichbaren Zustand ab. **Hier herrscht Sichtgleichheit.**
   **Warum der Fehler passierte, als Lehre:** geprueft war der MECHANISMUS (`Vec<Vec<..>>`,
   `push`, `break` bei `pos >= 3`), nicht die ERREICHBARKEIT. Genau die Luecke, die Regel 0
   Zusatz 2 meint: die Pruefstelle sagt, WO nachgesehen wurde, nicht WORUEBER. Die eigene Messung
   (0 von 291 protokollierten Stapelzustaenden mit vier oder mehr Fliesen, Grundmenge alle Zeilen
   `Mond-Stapel: (...)` in g02-g07) war in Wahrheit die Bestaetigung der Regel und haette der
   Anlass sein muessen, die Behauptung fallen zu lassen, statt sie als "hat nie gegriffen" zu
   fuehren.

2. **Beutel und Turm getrennt.** Der Encoder addiert beide zu EINEM Farbzaehler
   (`(bag_colors[i] + tower_colors[i]) / 13`, `features.rs:265-269`); eine getrennte
   Turmverteilung gibt es nicht. Mein `show` druckt beide Zeilen einzeln
   (`claude_play.py:633`). Der Unterschied ist nicht kosmetisch: Steine im Beutel kommen in der
   naechsten Fuellung, Turmsteine erst, wenn der Beutel leer ist. Ich habe die Beutelzahlen in
   beiden v28-Partien zur Farbknappheit herangezogen. **Deckt sich mit P.9** der Sicht-Prereg
   (dort als "Turm je Farbe, 5" fuer v29-b03 eingetaktet, also noch nicht gebaut).
3. **Anzahl gehaltener Bonuschips.** Der Encoder zaehlt nur Farben ueber alle Chips
   (`features.rs:381-396`); mein `show` listet jeden Chip einzeln (`claude_play.py:648`), ich sehe
   also die Anzahl. Die Vollendungsregel haengt genau daran (2 farbgleiche ODER 3 beliebige je
   fehlender Fliese). In g06 habe ich damit R3 gerechnet und vollendet (+6 mit dem Spezialfeld),
   in g07 R2 und R3 geplant. **Identisch mit P.11.**
4. **Vorderseiten der gezogenen Stapelplatten -- und das ist die einzige Stelle, an der mein
   Fenster gegen die REGEL verstoesst, nicht nur gegen die Sichtgleichheit.** Nutzer-Regelauskunft
   (dort par.16): "die vorderseiten sind nur bekannt nach dem aufhoeren. beim weiterziehen sind
   nur die rueckseiten bekannt." `serialize.rs` serialisiert `pending_stack_draw` trotzdem mit
   voller Vorderseite (eigener Kommentar dort: "hier vereinfacht schon mit voller Vorderseite
   serialisiert"), und mein `show` druckt sie (`claude_play.py:634`, Feld `gezogen:`). Das Netz
   bekommt sie NICHT: `pending_stack_draw` kommt in `features.rs` nur in einem Kommentar vor
   (Z.1435), in keiner Kodierung. In g07 Runde 2 ist das live passiert: nach dem ersten `peek`
   stand `gezogen: #17[#g/br]+3` auf dem Schirm, und ich habe DANACH entschieden weiterzuziehen.
   Benutzt habe ich nur den Typ (Spezial), was regelkonform ist -- gesehen habe ich mehr.
   Nebenbefund in eigener Sache: die am 2026-09-12 gebaute Platzierungs-Vorschau (par.9 P.14a)
   liest denselben Datensatz (`claude_play.py:597`), rechnet also auf einer Information weiter,
   die zu diesem Zeitpunkt nicht offen sein duerfte.
5. **Historie.** Der Encoder hat KEINE (0 Treffer fuer `move_number|history|prev_state` in
   `features.rs`, selbst nachgezaehlt); er sieht eine Momentaufnahme. Ich lese `game.log`, also
   den ganzen Partieverlauf.

   **ENTSCHAERFT 2026-09-14 (Nutzer: "der verlauf ergibt sich aus dem brettzustand sag ich
   mal").** Hier stand, das sei "die einzige [Asymmetrie], die sich nicht am Fenster beheben
   laesst, sondern nur am Netz". Das ist zu stark: das Brett IST weitgehend die Summe der Zuege
   -- gelegte Steine, Wand, Strafleiste, Punktestand, Kuppelplatten. Wer den Zustand liest, kennt
   den Verlauf in allem, was die Bewertung braucht.

   **Die eine Stelle, an der der Zustand den Verlauf NICHT trug, ist inzwischen gebaut:** was ein
   Spieler selbst gezogen und zurueckgelegt hat, stand bis 2026-09-13 in keinem Feld -- ein
   Mensch erinnert sich daran, das Netz konnte es nicht wissen. Das ist P.12
   (`PREREG_stack_top_feature.md`, 18 Design-Bits des EIGENEN Blocks). Die "Erinnerung" ist also
   genau dort nachgeruestet, wo sie nicht aus dem Brett folgte.

   **Was bleibt:** die Zugreihenfolge INNERHALB einer Runde. Sie ist aus dem Zustand nicht
   rekonstruierbar, duerfte aber kaum tragen -- das Ergebnis ist dasselbe Brett. **Ungeprueft**,
   kein offener Punkt im Programm.

### par.11b Das NETZ sieht mehr als ich

1. **Kuppelstapel-Maske und Wild-Anteil.** Der Encoder bekommt 18 Bits "dieses Design liegt noch
   verdeckt im Stapel" (`features.rs:274-277`) plus den Wild-Anteil des Rests als Skalar
   (`features.rs:282-286`). Mein `show` zeigt vom Stapel nur Hoehe und den Typ der obersten Platte
   ("Stapel 12 (oben: wild)", `claude_play.py:633`). Beides ist aus oeffentlicher Information
   ableitbar (18 bekannte Designs minus alle offen gewordenen Fronten), aber ableitbar ist nicht
   gesehen: das Netz bekommt es fertig, ich haette es in jeder Runde von Hand fuehren muessen und
   habe es in sechs Partien kein einziges Mal getan.
2. **Das Rueckgabe-Wissen (elf Werte, seit v28-b02).** `dome_pool_view` traegt unbekanntes
   Praefix, eigene Bloecke mit Reihenfolge und fremde Bloecke als Menge (`serialize.rs:96-133`,
   Encoder `features.rs:744-754`). **`dome_pool_view` kommt in `tools/claude_play.py` null Mal
   vor** -- das sichtkonforme Stapelwissen erreicht mein Fenster ueberhaupt nicht. Genau dieses
   Merkmal ist gegen den v27-Champion frisch eingebaut worden; in g06/g07 spielte also ein Netz
   mit einer Stapelkenntnis, die mein Fenster nicht anzeigt.

**GESCHLOSSEN 2026-09-13 (Nutzer: "die kannst bei dir einbauen").** `show` traegt jetzt beide
Groessen (`stack_lines`, `tools/claude_play.py`):

    Kuppelstapel 13 verdeckt: 9 wild / 4 spezial | Designs: #0 #1 #2 #3 #5 #6 #9 #10 #11 #13 ...
      Stapelwissen (von oben nach unten): 4 unbekannt | EIGEN 2: S W | fremd 1: 1W 0S

Die Design-Nummern kommen aus der Maske, die Aufteilung wild/spezial aus dem Anteil mal Hoehe;
die Farbanordnung steht nur bei Platten dabei, die AKTUELL offen liegen (Auslage, gezogene,
gelegte -- `known_designs`), nie bei einer, die nie zu sehen war. **Waechter:** `dome_pool_view`
wird fuer `state.current_player` gerechnet (`serialize.rs:99`), das `own`-Flag und die
Reihenfolge `types` gehoeren also dem Spieler AM ZUG; ist die KI dran oder ist die Partie zu
Ende, bleibt die zweite Zeile weg -- sonst laese ich die Blockreihenfolge des Gegners mit, was
die Asymmetrie nur umgedreht haette. Fuenf Tests dazu in
`tools/tests/test_claude_play_board_hints.py` (Maske, Wild-Aufteilung, Design nur wenn offen,
Waechter am Zug, Waechter am Partieende); Probe an `gsmoke2` gegengerechnet: 13 verdeckte
Designs, die fuenf fehlenden Ids liegen offen und sind alle Spezialplatten, also 9 wild / 4
spezial -- konsistent mit `dome_stack_count` und dem Anteil.

### par.11c Was NICHT als Asymmetrie zaehlt

Der Encoder bekommt eine Reihe fertiger AGGREGATE (`score_geo`, `line_geo`, `col_f_max`,
`estimated_score`, `cell_reachable_mask`), die mein Fenster nicht druckt. Das ist keine
Information, sondern Rechenhilfe: alles davon steht auf dem Brett. Dieselbe Begruendung traegt
umgekehrt meine eigenen Hilfen (Reihen-Ziele, Spezialfelder, Wertungsplatten-Stand, par.9 P.10/P.14)
-- und `estimated_score` zeigt mein Fenster ohnehin als "Rundenschaetzer". Ebenfalls nicht gezaehlt:
die Aktionsliste. Beide Seiten bekommen von der Engine nur legale Aktionen; dass der Encoder die
Top-down-Sperre nicht kennt (P.14), betrifft seine Bewertung, nicht seine Zugauswahl.

### par.11d Folge fuer par.7

Die sechs Partien bleiben als **Beobachtung** gueltig -- die tragenden Befunde (Plattenblindheit,
Null-Klammer als Werkzeug, Strafleisten-Bilanz) haengen an keiner der sechs Stellen. Als
**Staerkevergleich** sind sie es nicht: der Vorteil aus par.11a.2/3 wirkt in jeder Runde, und
par.11b.2 wirkt gegen mich. Eine Siegquote aus dieser Reihe ist damit auch aus diesem Grund keine
Groesse (par.8.8 nennt schon den Champion-Wechsel). **ENTSCHIEDEN (Nutzer 2026-09-13, woertlich: "nein brauchst nichts machen. wird mit v29
geloest"): am Fenster wird nichts geaendert.** Die vier Stellen aus par.11a bleiben also bis
zur v29-Generation bestehen -- P.9 (Turm je Farbe) und P.11 (Chipanzahl) schliesst der Sicht-Arm
v29-b03 auf der NETZ-Seite (`PREREG_stack_top_feature.md` par.15/par.16), die Vorderseiten der
gezogenen Platten haengen an derselben Aktionsmodellierung wie der dortige Befund par.16 Folge 2,
und die Historie ist ohnehin eine Netzfrage. **Fuer g08-g10 heisst das:** werden sie vor v29
gespielt, tragen sie dieselbe Ungleichheit wie g02-g07, und dieselbe Einschraenkung gilt --
Beobachtung ja, Staerkevergleich nein. Kein Handlungsbedarf, kein offener Punkt.

## par.12 ZUGKLASSEN-DIFFERENTIAL GEMESSEN (2026-09-14) -- und warum es die Frage NICHT beantwortet

**Nummerierung (bereinigt 2026-09-14, Nutzer-Auftrag "dann korrigier diese doppelung"):** die
Nummer par.10 war zweimal vergeben -- Zugklassen-Differential (2026-09-12) und Sichtgleichheit
des Spielfensters (Audit 2026-09-13). **par.10 bleibt das Zugklassen-Differential**, weil fast
jeder auswaertige Verweis dieses meint (`PREREG_v29_window.md` par.7 Punkt 2b und Zeile 1165,
`PREREG_corpus_behaviour_audit.md`, `v29_program_agent_plan.md` Nr. 25, rund zwanzig Stellen in
`tools/probes/move_class_differential.py`). **Die Sichtgleichheit ist auf par.11 gerueckt**, ihre
Unterabschnitte auf par.11a-d; auswaerts hing daran nur "Sicht-Audit par.10b", zweimal
(`tools/claude_play.py`, `tools/tests/test_claude_play_board_hints.py`), beide nachgezogen.
Dieser Ergebnis-Absatz ist dadurch par.12.

Werkzeug `tools/probes/move_class_differential.py`, Artefakt
`evaluations/artifacts/move_class_differential_v29.json`. Lauf 1.343 s Wanduhr (1.326 s CPU,
threads 1), also innerhalb der par.10-Annahme "unter 30 min".

**n, Grundmenge, Einheit:** n = 293 gesuchte Entscheide (226 bewertet, 67 ausserhalb des
Wurzelfensters), Grundmenge alle Claude-Entscheide der Partien g01-g07 in den Runden 1-4,
Einheit Entscheide. par.10s "rund 600" zaehlte BEIDE Seiten; Claudes Haelfte allein sind rund 293.

### Der rohe Befund sah eindeutig aus

| Klasse | n | Abweichungsrate | davon ausserhalb des Fensters | mittlere Delta win% |
| --- | --- | --- | --- | --- |
| `dome_display` (Kuppelplatzierung) | 53 | **1,000** | **36** | **9,82 pp** |
| `stone_row` | 161 | 0,708 | 29 | 5,24 pp |
| `bonus_chip` | 56 | 0,464 | 0 | 3,04 pp |
| `stone_floor_line` | 16 | 0,250 | 0 | 2,91 pp |

Kuppelplatzierung in JEDEM der 53 Faelle anders als das Netz, mit der hoechsten Wurzelwert-
Differenz und 39 Siegen zu 14 Niederlagen: nach par.10 Lesart (a) waere das "der naechste Knopf".

### Normiert traegt er nicht

**Die Abweichungsrate haengt an der Zahl der legalen Zuege, und die ist je Klasse voellig
verschieden** (Median der legalen Zuege je Entscheid, aus dem Artefakt):

| Klasse | Median legale Zuege | blinde Wahl weicht ab mit | beobachtet | Ueberschuss |
| --- | --- | --- | --- | --- |
| `stone_row` | 19 | 0,903 | 0,708 | **-0,195** (SE 0,036) |
| `bonus_chip` | 3 | 0,519 | 0,464 | -0,054 (SE 0,067) |
| **`dome_display`** | **73** | **0,961** | **1,000** | **+0,039** |
| `stone_floor_line` | 1 | 0,250 | 0,250 | 0,000 |

**Bei den Steinzuegen trifft Claude den Netzzug deutlich haeufiger als blindes Waehlen** (5,4
Standardfehler unter der Blind-Erwartung). **Bei der Kuppelplatzierung ist seine Wahl von blinder
Wahl nicht unterscheidbar**: blind erwartet man 50,9 Abweichungen von 53, beobachtet sind 53.
Die 100 Prozent sind also kein Befund ueber Claude, sondern eine Folge der Optionszahl.

**Zweiter Grund, warum die Klasse nichts sagt: das Wurzelfenster.** Die Suche rangt
`m = clamp(round(sims/16), 4, 16)` Kandidaten (`engine/src/net_mcts.rs:3180-3186`), bei @400 also
16 -- gegen Median 73 legale Kuppelzuege. Das Netz prueft dort rund 22 Prozent der Optionen, bei
`stone_row` dagegen 16 von 19, also 84 Prozent. Der Rauschboden zeigt in 96 Netz-Entscheiden
NULL Faelle ausserhalb des Fensters, aber das ist zu einem grossen Teil Konstruktion: die
argmax-Seite spielt aus eben diesem Fenster.

**Dritter Grund -- die Ausgangs-Spalte aus par.10 Punkt 4 ist bei sieben Partien strukturell
blind.** Der Ausgang ist eine PARTIE-Eigenschaft; jeder Entscheid erbt ihn. Anteil der Entscheide
aus Siegpartien: gesamt 0,713, `stone_row` 0,727, `bonus_chip` 0,714, `dome_display` 0,736. Keine
Klasse hebt sich ab, und das kann sie nicht, solange alle Klassen in allen sieben Partien
vorkommen. Eine "Rangliste Haeufigkeit x Ausgang" braucht Varianz im Ausgang, die es hier nicht
gibt.

### Verdikt gegen die vorab festgelegten Lesarten

* **(a) Haeufung in EINER Klasse mit positivem Ausgang: NICHT erfuellt.** Der einzige Kandidat
  (`dome_display`) faellt bei Normierung weg, und seine Ausgangsquote entspricht dem Partiemittel.
  **Es wird also kein Knopf und kein Trainingsziel aus dieser Sonde abgeleitet** -- genau das, was
  par.10 mit "kein Bau aus dieser Sonde heraus" vorgesehen hat.
* **(b) ueber alle Klassen verteilt:** dem naeher, aber die Folgerung "dann fehlt Tiefe" traegt
  nicht, weil die Streuung durch die Optionszahl erklaert ist.
* **(c) Value-Kopf als Luecke:** in 102 von 136 Abweichungen mit Q haelt das Netz Claudes Zug fuer
  schlechter, mittlere Differenz 5,30 pp, und Claude gewinnt 5:2. Das ist der einzige Teil, der
  Substanz hat -- aber auch er ist konfundiert, weil die Differenz nur fuer Zuege INNERHALB des
  Fensters existiert. Das Orakel-Differential aus `PREREG_human_game_oracle_gap.md` bleibt der
  saubere Weg dafuer.

**Was die Sonde dennoch geliefert hat**, und was ohne sie nicht auf dem Tisch laege: der Kontrast
zwischen `stone_row` (-0,195 unter blind, das Netz und Claude denken erkennbar aehnlich) und
`dome_display` (nicht von blind unterscheidbar, das Netz prueft ein Fuenftel der Optionen). **Das
ist eine Aussage ueber die SUCHE, nicht ueber das Zugrepertoire** -- und die Kuppelplatzierung ist
die Stelle, an der die Spalten entstehen.

**Nicht gebaut, nicht entschieden:** ob die Wurzelbreite fuer die Kuppelphase eigens erhoeht
gehoert (`MOSAIC_GUMBEL_TOP_M` liegt als Knopf vor, `net_mcts.rs:3188-3200`), ist ein
Rezept-Entscheid des Nutzers und braucht eine eigene Vorregistrierung mit Kostentor -- eine
breitere Wurzel kostet Sims je Kandidat.

**Wiedervorlage:** par.10s Schlusssatz ("mehr Claude-Partien erhoehen n") ist damit praeziser zu
fassen. Mehr Partien allein heilen weder die Optionszahl noch die Fensterbreite; was n wirklich
braucht, ist Varianz im AUSGANG, also Partien, die Claude verliert.

### Abweichungen vom Bau nach par.10 (alle im Artefakt unter `abweichungen_von_par10`)

1. **Champion-Spec nicht durchgereicht:** `net_search_state_json` hat kein Spec-Argument
   (`engine/src/lib.rs:1022-1028`) und laeuft auf `SearchConfig::from_env()`. Sims, argmax und
   "ohne Wurzelrauschen" treffen zu, die Spec nicht. Kein Umbau dafuer.
2. **Rauschboden ohne Wurzelrauschen:** einen Einstieg, der Netz gegen Netz MIT Rauschen UND
   Partie-Log liefert, gibt es nicht. Gemessen ist damit der Rauschboden des MESSENS, nicht der
   Dirichlet-Anteil.
3. **Startsetzung und Tiling fehlen in der Grundmenge:** `analyze_game_log` orakelt sie nicht
   (`maybe_oracle` steigt ausserhalb des Drafting aus). par.10 Punkt 2 nennt sie; sie fehlen.
   Runde 5 faellt regulaer heraus (Alpha-Beta-Solver).
4. **Kuppel-Rotation nur beschreibend** in der feinen Klasse, vom Orakel nicht bewertet.
5. **Gelesen wird `.engine.log`**, nicht `game.log`: ab g02 traegt nur die erstere den Kopf und
   die Aktions-IDs. Je Partie steht im Artefakt, welche Datei benutzt wurde.

## par.13 WIEDERKEHRENDER BEDIENFEHLER: die Stueckzahl eines Mondzugs steht nirgends (g08-g10, 2026-09-20)

**Befund, gemessen ueber drei Partien:** Aktion C ("alle obersten Steine EINER Farbe ueber
ALLE Mondbereiche") nimmt so viele Steine, wie Mondstapel diese Farbe oben tragen, plus alles
dieser Farbe aus dem Mondpool der grossen Fabrik. **Die Zugliste nennt diese Zahl nicht** --
sie steht nur implizit in den Fabrikzeilen, und der Spieler muss sie vor jedem Zug aus bis zu
fuenf Stapelspitzen selbst zusammenzaehlen.

Kosten in dieser Serie (Grundmenge: alle Ueberlaeufe durch Aktion C, Einheit Strafpunkte):

| Partie | Runde | Zug | Ueberlauf | Strafpunkte |
| --- | --- | --- | --- | --- |
| g08 | R1 | 2 Tuerkis in eine Reihe mit 1 freien Platz | 1 | -2 |
| g08 | R4 | 2 Blau in R0 (Kapazitaet 1) | 1 | -1 |
| g09 | R2 | 4 Tuerkis in R0 (Kapazitaet 1) | 3 | -6 |
| g10 | R2 | 3 Gelb, keine Reihe nahm sie an | 3 | -6 |

**Summe -15 Punkte in drei Partien**, alle vermeidbar durch eine einzige Zahl in der Zugliste.
In g09 und g10 war der Fehler jeweils der groesste Einzelposten der Strafleiste.

**GEBAUT am 2026-09-22** (Nutzer-Auftrag: "bau den anzeige-fix aus par.13 ein und schliesse
das prereg"). Drei Stellen in `tools/claude_play.py`, alle reine Anzeige bzw. Eingabe:

1. `moon_take_count(st, color)` -- die Stueckzahl aus dem Zustand. Zaehlweise am Code
   geprueft, nicht am Handbuch: `execution.rs:262-300` (`execute_moon_take`) laeuft ueber alle
   kleinen Fabriken und danach ueber den Pool der grossen; je kleinem Mondstapel faellt GENAU
   EIN Stein und nur, wenn er OBEN liegt (`factory.rs:86-108`, `stack.last() == color`,
   Index 0 = unten laut `factory.rs:60-61`), aus dem Pool dagegen ALLE der Farbe
   (`factory.rs:196-208`). Die Zahl steht in keinem Zugeintrag -- `serialize.rs:546-552`
   traegt Quelle, Farbe, Reihe und Rueckgabe-Reihenfolge, sonst nichts.
2. `legal_moves_text` haengt sie an die Zeile der Aktion C (`s m tuerkis x4 0-3|floor`) und
   ergaenzt, wo die Zahl den freien Platz einer Zielreihe uebersteigt, die Warnung
   `!! UEBERLAUF auf die Strafleiste: R0 +3, R1 +2`. Sonnenseiten-Zuege bleiben unveraendert:
   dort steht die Stueckzahl ablesbar in der Fabrikzeile.
3. Der Zugparser filtert ein Feld der Form `x<Zahl>` weg, damit eine kopierte Anzeigezeile
   nicht abgewiesen wird; `x<Zahl>` ist an keiner Stelle der Notation ein gueltiges Feld.

**Was der Fix NICHT tut:** er gibt dem Fenster keine Information, die ein Mensch am Tisch
nicht auch haette -- die Mondstapel liegen mit ihrer Spitze offen, und der Pool der grossen
Fabrik ist vollstaendig sichtbar. Er ersetzt nur das Kopfrechnen ueber bis zu fuenf Stapel.
Die Sicht-Bilanz aus par.11 aendert sich dadurch nicht.

**Abgesichert:** neun Tests in `tools/tests/test_claude_play_board_hints.py` (Klassen
`MoonTakeCount`, `OverflowWarning`, `MoveParserTolerance`) -- vergrabene Steine zaehlen nicht,
der Pool zaehlt vollstaendig, die Warnung rechnet mit dem FREIEN Platz einer teilgefuellten
Reihe, sie bleibt weg, wenn alles passt, Sonnenzuege behalten ihre Zeilenform, und ein
kopiertes `x4` wird ignoriert. Gesamtstand der Datei: 28 Tests, gruen.

**RAUCHTEST GEFAHREN am 2026-09-23** (Maschine frei, Artefakt `claude_play/gsmoke3`, Seed
20260923, drei Zuege, keine ganze Partie). Alle drei Teile im Echtbetrieb bestaetigt, jede
Zahl von Hand gegen die Fabrikzeilen und die Musterreihen nachgerechnet:

1. Nach dem ersten Mondstapel (F1 `BT`, oben Tuerkis; Pool der grossen Fabrik leer) stand in
   der Zugliste `s m tuerkis x1 0-5|floor` -- eine Spitze, also 1, und keine Warnung, weil
   R0 (Kapazitaet 1) genau einen Platz hat.
2. Nach einem zweiten Stapel mit Tuerkis oben (F2 `BST`) stand dort
   `s m tuerkis x2 0-1|3-5|floor   !! UEBERLAUF auf die Strafleiste: R0 +1`. Zwei Spitzen,
   also 2; gewarnt wird genau fuer R0 (ein freier Platz, einer faellt), nicht fuer R1 (zwei
   freie Plaetze, passt genau); R2 fehlt in der Zielliste, weil dort schon Gelb liegt.
3. Der Zug `s m tuerkis x2 1` -- die Anzeigezeile mitsamt Stueckzahl kopiert -- wurde
   angenommen und fuehrte zu R1 `T2/2` ohne Strafleiste.

Damit ist par.13 abgeschlossen; es steht nichts mehr aus.

## par.14 SICHT-AUDIT NACHGELESEN UND LETZTE STELLE GEFIXT (2026-10-08, Nutzer: "schau das im code auch wirklich nach")

**Anlass:** Nutzer-Frage, ob ein Agent gegen v35-b10 spielen kann, und die Nachfrage, was an der Sicht
"nicht gleich" sei. Die Antwort aus par.11 (Stand 2026-09-13) war ueberholt; am Code nachgelesen:

| Stelle par.11 | Code 2026-10-08 | Gleich |
| --- | --- | --- |
| Beutel/Turm getrennt (par.11a.2) | Turm je Farbe 5 Werte in Abschnitt 16 (`features.rs:377`, Push `:391-393`); Fenster `claude_play.py:705` | ja |
| Chipanzahl (par.11a.3) | Anzahl je Spieler (`features.rs:378`, `:394-395`, Quelle `unused_chip_count` `:467`); Fenster `:721` | ja |
| Netz sieht mehr (par.11b) | Maske und Rueckgabe-Wissen im Fenster (`stack_lines`, `:653`, Waechter am Zug) | ja |
| Vorderseiten gezogener Platten (par.11a.4) | `serialize.rs:423` liefert `pending_stack_draw` weiter mit Vorderseite; Fenster druckte sie mit Nummer; Netz kodiert nur Anzahl/Wild/Spezial (`features.rs:417-423`) | NEIN, gefixt unten |
| Historie (par.11a.5) | unveraendert, entschaerft (Brett traegt den Verlauf bis auf die Zugreihenfolge in der Runde) | offen, ungeprueft ob tragend |

**Fix am Fenster (nur `tools/claude_play.py`, kein Engine-Bau):** gezogene Stapelplatten zeigen bis zum neuen
Befehl `stop` nur die Rueckseite, also Anzahl und Typ ("gezogen: 2 verdeckt (spezial, wild)"). Auch die
Design-NUMMER bleibt verdeckt (Nutzer-Einwand: "welche nummer willst drucken?"), weil sie ueber den
18er-Katalog die Vorderseite identifiziert. `stop` dreht um (Manifest-Flag `drawn_revealed`, kein Engine-Zug,
zaehlt nicht als Zug), danach zeigt `show` Nummern, Vorderseiten und die `choose`-Zuege; `peek` setzt das Flag
zurueck; `choose` vor `stop` wird abgewiesen; `known_designs` und die Platzierungs-Vorschau lesen die gezogenen
Platten erst nach `stop`. Der Engine-Aufruf `apply_dome_stack_peek` gibt nur den Typ zurueck (`py.rs:396`),
dort gab es kein Leck. Sieben Tests (`DrawnFrontsHiddenUntilStop`, `test_claude_play_board_hints.py`,
Dateistand 35 gruen). Der Rechenweg zur Vorderseite bleibt, wie am Tisch, dem Spieler erlaubt: die Maske der
noch verdeckten Designs steht im Fenster, mehr als am Tisch weiss er damit nicht.

**Damit ist die Sicht Fenster/Netz nach heutiger Code-Lesung gleich** bis auf die Historie (par.11a.5, Zugreihenfolge
in der Runde) und die Aggregate (par.11c, zaehlen nicht). Partien ab g11 taugen darum ueber die Beobachtung hinaus
als Staerkebeobachtung gegen EIN Netz; eine Siegquote ueber die ganze Reihe bleibt aus par.8.8 (wechselnde Gegner)
keine Groesse.

**Registriert (Nutzer 2026-10-08, "dann spielt der agent umgehend", "lass den agent via chip in einer neuen
sitzung spielen"):** g11 und g12 gegen `v35-b10_brierbest` @400 mit der Champion-Spec
`models/v34-b01_brierbest.spec.json` (b10 hat keine eigene; Tor 1 lief unter dieser Spec, Kette Zeile 346),
g11 Claude Spieler 0, g12 Claude Spieler 1, Startspieler jeweils 0, Seeds 20261008 / 20261009. Bericht wie par.7
(Verlauf, Beobachtungen je Runde, Endwertung je Kriterium, die sechs Standard-Kennzahlen aus CLAUDE.md), Ergebnis
als par.14a hier, Kopf nachziehen, Index generieren. Spieler ist eine EIGENE Sitzung (Arbeitsauftrag-Chip), nicht
ein Subagent; Modellwahl beim Nutzer (Wunsch: Sonnet). Nebenlast: die Partien laufen auf Nutzer-Entscheid neben
der b09-Kette (Training, dann Tor 1); die b09-Gating-Laufzeiten werden entsprechend als "mit claude_play daneben"
markiert (CLAUDE.md, Markierungspflicht).

### par.14a ERGEBNIS g11/g12 gegen v35-b10_brierbest @400 (2026-10-08, eigene Sitzung, Auftrag aus par.14)

**Aufbau (Manifeste `evaluations/artifacts/claude_play/g11` und `g12`):** Gegner `v35-b10_brierbest` @400 Sims, Spec
`models/v34-b01_brierbest.spec.json`, Startspieler jeweils Spieler 0. **g11:** Seed 20261008, Claude Spieler 0,
Wertungsplatten Eckplatten, Spezialfelder, Vertikale Reihen. **g12:** Seed 20261009, Claude Spieler 1, Wertungsplatten
Diagonale Reihen, Farbenreiche Reihen, Spezialfelder. Dateien je Partie: `game.log` (Lesefassung), `.engine.log`
(Maschinenstand), `manifest.json`, `notes.md`. **Laufzeit (Wanduhr inklusive Bedenkzeit; Manifest-Start bis letzte
Aenderung von `game.log`):** g11 00:27:08 bis 01:21:08 = 54 min, g12 01:21:29 bis 01:59:07 = 38 min; Manifest-Feld
`moves_claude` 79 und 76 (Zaehlweise ungeprueft). **MIT NEBENLAST (laut Auftrag):** die b09-Kette (Tor 1) lief daneben
(Nutzer-Entscheid, par.14), die Netz-Zuege @400 liefen also unter Last; eine Dauer je Netzzug wurde nicht erhoben.

**Endstand** (Grundmenge: je eine Partie, Einheit Punkte; Quelle `manifest.json` result.scores und `game.log`):

| Partie | Claude | Netz | Margin Claude | vor der Endwertung (Claude : Netz) |
| --- | --- | --- | --- | --- |
| g11 (Claude Spieler 0) | 48 | 54 | -6 | 54 : 45, also +9 |
| g12 (Claude Spieler 1) | 30 | 38 | -8 | 31 : 53, also -22 |

Keine Siegquote ueber die Reihe (par.8.8): n = 2 Partien, ein Gegner, beide Seiten, wechselnde Wertungsplatten.

**Punkte je Wertungsplatte** (Endwertung, `manifest.json` result.end_scoring):

| Partie | Seite | Platte 1 | Platte 2 | Spezialfelder | Summe |
| --- | --- | --- | --- | --- | --- |
| g11 | Claude | Eckplatten +3 | Vertikale Reihen 0 | -9 (3 leer) | -6 |
| g11 | Netz | Eckplatten +11 | Vertikale Reihen +7 | -9 (3 leer) | +9 |
| g12 | Claude | Diagonale 0 | Farbenreiche +8 (Zeile 0 und 1 je 5 Farben) | -9 (3 leer) | -1 |
| g12 | Netz | Diagonale 0 | Farbenreiche 0 | -15 (5 leer) | -15 |

#### Verlauf g11 (Punkte am Rundenende nach Strafleiste, Claude : Netz)

- **R1 9:2.** Netz zieht zweimal vom Stapel (beide Rueckseiten Spezial, 5 auf 3), legt Spezialplatte #7, nimmt den
  Marker und baut sofort lange Reihen (R4 T4/5, R5 B3/6; R3 mit 4 Schwarz aus vier Quellen). Ich lege die Wildplatten
  #14, #13, #9 untereinander in die linke Spalte und fuelle R0 (T), R1 (GG), R3 (RRRR).
- **R2 17:7.** Netz nimmt den Marker (3 Rot in R2), faellt per Stapelzug von 2 auf 0 und zieht dort zwei Platten gratis,
  waehlt Wildplatte #5, vollendet R5 (B5/6) mit 3 Chips; seine Spalte 0 steht danach bei 5 Steinen. Ich nehme 4 Schwarz
  per Mondzug in R3 (vollendet) und vollende R2 mit 3 beliebigen Chips.
- **R3 28:10.** Netz nimmt den Marker zum dritten Mal. Ich lege R0/R1/R2 (+3, +5, +2) und vollende R3 (S3/4) mit 2 Chips
  (+1).
- **R4 47:29.** Mein bester Zug: R2 mit 3 Rot auf (2,2) (+10 inklusive Spezialfeld (3,2) mit +4), dazu R1 +8, R0 +4. Das
  Netz schliesst Spalte 0 (R2-Schwarz auf (1,0): +6 senkrecht, dazu +2 Spezialpunkte) und vollendet R5 per 3 Chips (untere
  linke Eckplatte, +2 und +6 Spezial); bei mir -3 Beifang.
- **R5 54:45, Endwertung 48:54.** Ich lege +17 (R0 +1, R1 +7, R2 +8, R5 per Chips +1), muss aber 7 Reste (T, T, R, T, S, S,
  S) auf die Strafleiste nehmen: -10. Das Netz legt +18, steht bei 45; die Endwertung (+9 gegen -6) dreht 54:45 zu 48:54.

#### Verlauf g12 (Claude : Netz)

- **R1 8:3.** Ich nehme als Nichtstartspieler die Wildplatte #14 als Startplatte und danach #5 und #2; meine Zeilen 0 und
  1 tragen damit die Zielfarben T B G S R * und * G T * T B. Das Netz legt die Spezialplatten #7 (Start) und #6 (2 leere
  Spezialfelder) und baut R4 auf S4/5.
- **R2 12:8.** Ich nehme Wildplatten #16/#11, R0 B, R1 GG; die leere Anzeige zwingt mich auf 3 Schwarz auf die
  Strafleiste (-6). Netz nimmt den Marker, zieht 5 Platten (3 bezahlt, 2 gratis bei Stand 0) und findet dort die Wildplatte.
- **R3 18:22.** Ich lege Wild #3 und Spezial #17 (Slot (2,2)), R0 G, R1 Rot-Paar (dritte Farbe in Zeile 1), R2 per 3 Chips
  auf (2,1) (+5) und nehme den Marker (-2); Netz holt +16 (zwei 5er-Linien, R3 per Chips).
- **R4 25:31.** Ich muss die letzten Spezialplatten #8/#12 nehmen, vollende R3 auf (3,0) (+5, Spalte 0 mit 5 Steinen), R0
  S (+6) und R1 T (+6); die Fuenfernahme Rot erzwingt -10 (eigener Fehler, unten).
- **R5 31:53, Endwertung 30:38.** Ich schliesse Zeile 0 und Zeile 1 mit je 5 Farben (R0 R auf (0,4) +5, R1 B auf (1,5)
  +1, R2 BBB auf (2,2) +6), Beifang -6. Netz holt +24 in der Runde (R4 G5/5 schaltet ein Spezialfeld frei: +8 und +6)
  und nimmt -8 (Marker plus RRR); seine fuenf leeren Spezialfelder (-15) verkleinern den Abstand von 22 auf 8.

#### Die sechs Standard-Kennzahlen (CLAUDE.md), beide Seiten

Quellen: `game.log` (Zeilen `Reihe k -> Kuppel`, `Strafe`, `auf Strafleiste`, `Stapel gezogen`, `Startspielerstein`),
Endbrett aus `show`, `manifest.json`. `tools/analyze_game_log.py --no-oracle` lief auf g11 (Replay besteht, alle 342 Zeilen)
und lieferte nur Rundenstand und Endwertung; die Kennzahlen unten sind von Hand aus Log und Endbrett gezaehlt.

| Kennzahl (Grundmenge, Einheit) | g11 Claude | g11 Netz | g12 Claude | g12 Netz |
| --- | --- | --- | --- | --- |
| 1a Reihenvollendungen je Musterreihe R0..R5 (Tiling-Platzierungen, Stueck) | 5/5/4/3/0/1 = 18 | 5/3/4/1/2/1 = 16 | 5/5/3/1/1/0 = 15 | 4/5/3/3/2/1 = 18 |
| 1b davon per Chips vollendet (Stueck) | 3 | 3 | 2 | 2 |
| 1c Zugziele: Steinaktionen im Drafting mit Zielreihe je Reihe R0..R5 (Aktionen) | 5/6/6/3/2/3 = 25 | 5/4/7/3/9/6 = 34 | 5/8/6/3/3/2 = 27 | 4/6/6/5/8/6 = 35 |
| 1d Steinaktionen direkt auf die Strafleiste (Aktionen) | 6 | 1 | 5 | 1 |
| 1e unvollendete Musterreihen am Ende (Steine) | R4 G2/5 = 2 | R3 R2/4, R4 B2/5, R5 G5/6 = 9 | R4 S1/5, R5 G3/6 = 4 | R2 G1/3, R5 T3/6 = 4 |
| 1f belegte Rasterzellen je Zeile z0..z5 am Ende (Zellen, inkl. gefuellter Spezialfliese) | 5/5/4/4/0/1 = 19 | 5/4/4/1/2/2 = 18 | 5/5/3/1/1/0 = 15 | 4/5/3/3/2/2 = 19 |
| 2a belegte Zellen je Spalte c0..c5 am Ende | 2/4/4/5/2/2 | 6/5/2/3/2/0 | 5/3/3/2/1/1 | 4/6/3/2/2/2 |
| 2b volle Spalten / hoechste Spalte / Spalten mit >= 4 / mit >= 3 | 0 / 5 / 3 / 3 | 1 / 6 / 2 / 3 | 0 / 5 / 1 / 3 | 1 / 6 / 2 / 3 |
| 3a Strafleiste gesamt (Rundenende-Abrechnungen, Punkte) | -14 | -13, davon Marker -10 | -25, davon Marker -2 | -15, davon Marker -8 |
| 3b ohne Marker: Punkte / Steine, die die Leiste erreichten (davon mit Leistenplatz) | -14 / 10 (7) | -3 / 3 (3) | -23 / 13 (11) | -7 / 4 (4) |
| 4 Punkte je Wertungsplatte | siehe Tabelle oben | siehe oben | siehe oben | siehe oben |
| 5a Platzierungspunkte (Zeilen `Reihe k -> Kuppel` plus Spezialpunkte, Punkte) | 59 + 4 = 63 | 51 + 8 = 59 | 51 + 0 = 51 | 63 + 6 = 69 |
| 5b bezahlte / gesamte Stapelzuege (Stueck) | 0 / 0 | 6 / 8 | 0 / 0 | 6 / 8 |
| 5c Endstand (Punkte) | 48 | 54 | 30 | 38 |
| 6 Margin Claude minus Netz (Punkte) | -6 | | -8 | |

Gegenrechnung (jede Zahl aus dem Log): g11 Claude 5 + 63 - 14 = 54 vor der Endwertung (stimmt), Netz 5 + 59 - 13 - 6 = 45
(stimmt); g12 Claude 5 + 51 - 25 = 31 (stimmt), Netz 5 + 69 - 15 - 6 = 53 (stimmt). Zeilenzaehler 1c: Claude hat in g11
31 Steinaktionen, davon 25 mit Zielreihe und 6 direkt auf die Strafleiste, das Netz 35 (34 + 1); g12 Claude 32 (27 + 5),
Netz 36 (35 + 1).

#### Beobachtungen (qualitatives Protokoll par.4 Punkt 4) und Vergleich mit g09/g10

1. **Null-Klammer ist wieder Eroeffnung, aber klein.** In beiden Partien faellt das Netz in Runde 2 gezielt auf 0
   (g11: Wild und Spezial bezahlt, dann zwei Zuege gratis; g12: drei bezahlt, zwei gratis) und sucht dort die Wildplatte
   (g11 `game.log` Zeilen 97-100, g12 Zeilen 99-104). Es zieht aber nur 8 Platten je Partie (g11: 2 + 4 + 1 + 1, g12:
   1 + 5 + 1 + 1; je 6 bezahlt, 2 gratis) gegen 25 (g09) und 28 (g10) mit v31-b01 (par.7). Gleiches Muster, anderes Mass;
   Ursache ungeprueft (anderes Netz, andere Auslagen, Marker im Spiel).
2. **Leere Spezialfelder wie in g09/g10 (Stelle 1 des Protokolls).** Das Netz laesst Spezialfelder leer: g11 3 (-9), g12 5
   (-15); in g09/g10 waren es 3 und 3. Es legt in g11 fuenf, in g12 sechs Spezialplatten (g12 `game.log` Zeilen 3, 7, 173,
   180, 218, 248), obwohl es gezielt die Wildplatten zieht; in g12 waren in R3/R4 nur noch Spezialplatten uebrig (die letzte Wildplatte #3
   nahm ich in R3). In g12
   bedient es damit keine der beiden Platten (Diagonale 0, Farbenreiche 0: Zeile 0 stand bei 4 Farben, Haupt- und Gegendiagonale
   bei 1/6), in g11 dagegen beide (Eckplatten 11 = obere linke und untere linke, Vertikale 7 = Spalte 0). Ob eine
   registrierte Sonde das Muster trifft: ungeprueft.
3. **Unvollendete lange Reihen (Stelle 2).** Am Ende stehen beim Netz in g11 9 Steine in drei unvollendeten Reihen (R5
   G5/6: ein Stein fehlt, es lag kein Gelb mehr auf dem Tisch) und in g12 R5 T3/6, dazu R2 G1/3. Das Netz beginnt R4/R5
   schon in Runde 1 und vollendet per Chips (3 Vollendungen in g11, 2 in g12). Passt zum Bild "Vollendungs-Engpass"; Zuordnung
   zu `column_completion_gap_probe.py` nicht geprueft.
4. **Marker: 9 von 10 Runden beim Netz (Stelle 3)** (g11 5 von 5, g12 4 von 5; je -2). Es nimmt ihn meist mit einem
   Einzelstein aus dem Mond der grossen Fabrik. In par.7 war das nicht erhoben (Vergleich zu g09/g10 offen). Marker plus
   bezahlte Stapelzuege kosten das Netz -16 (g11) und -14 (g12), mich kostet der Beifang -14 und -25 (davon Marker -2): die
   Summen sind aehnlich, die Form verschieden.
5. **Beifang aus globalen Mondzuegen ist mein groesster Posten** (g11 -14 aus 10 Steinen, g12 -23 ohne Marker aus 13
   Steinen; Netz -3 und -7). Ein Mondzug nimmt eine Farbe von ALLEN Stapeln; wer keine offene Reihe fuer die Farbe hat,
   zahlt. Deutung (ungeprueft): das Netz haelt Reihen farboffen (R2/R3 leer) und findet den letzten freien Zug zuerst, die
   Reste bleiben bei mir.
6. **Spalten entstehen als Nebenprodukt.** g12 Netz hat eine volle Spalte (c1) ohne Vertikale-Platte; Linien von 5 und 6 Steinen
   brachten ihm +7, +8 (Platzierung). Meine hoechsten Einzelwerte kamen ebenfalls aus verlaengerten Linien: g11 +10 und +8,
   g12 +6 (Platzierungspunkte je Tile).

**Eigene Fehler (Herleitung, nicht nachgemessen):**

a. **g12 R4 -10:** ich legte ein einzelnes Blau (`m blau x1`) in R2 und sperrte damit die Reihe fuer die spaetere
   Fuenfernahme Rot (alle Rot-Mondstapel plus Pool, nicht teilbar); sie fiel komplett auf die Strafleiste (-10). Mit
   leerer R2 haette sie 3 Rot genommen und 2 Ueberlaeufe gezahlt (-3): Differenz etwa 7 Punkte; die Partie war auch dann bei
   etwa -1 verloren (Herleitung).
b. **g12 R2 -6:** nach drei Wildplatten war die Anzeige leer, die einzigen freien Mondzuege waren Schwarz x3 ohne Zielreihe.
c. **g11 R5 -10:** 7 Reste, kein freier Zug mehr, weil alle meine Reihen farbgesperrt waren. Eine Endspielrechnung (Scratchpad,
   nicht im Baum) ergab, dass die ersten Zuege gleichwertig kosten; vermeidbar waere es nur mit einer offenen Reihe gewesen
   (Herleitung).
d. **g11:** vor der Endwertung fuehrte ich 54:45, die Eckplatten unten und die Vertikalen Reihen des Netzes habe ich nicht
   eingepreist: 15 Punkte Differenz kamen allein aus der Endwertung.

#### Werkzeug-Befunde dieser Sitzung

1. **Replayer-Divergenz bei Netz-Mondzuegen (g11 R2).** Das `#a`-Feld `moon_order` eines Netz-Steinzugs traegt die nach
   Farbindex sortierte Reihenfolge; die wirklich gewaehlte Reihenfolge steht erst in den folgenden `choose_moon_top`-Zeilen
   (Knoten, `engine/src/features.rs:2072`, `PREREG_moon_stack_order.md`). `tools/analyze_game_log.py` (ID-Weg,
   `apply_ambiguous` mit Hinweis- und kanonischer Reihenfolge) kennt nur die sortierte und bricht bei jeder anderen Wahl mit
   "Replay-Divergenz" ab; in R1 stimmten beide zufaellig ueberein. **Umgehung nur in `tools/claude_play.py`:**
   `normalize_moon_hints()` setzt die Reihenfolge vor jedem Replay aus den Knoten (Reste in Hinweisordnung plus umgekehrte
   Knotenfolge) und schreibt sie idempotent in `.engine.log`; Zaehler `moon_hint_normalized` im Manifest: g11 6, g12 10
   umgeschriebene Zeilen. **Ursache offen:** der saubere Fix gehoert in `analyze_game_log.py` (Permutationskandidaten im
   ID-Zweig); nicht gebaut, weil die Datei auch von der laufenden Kette importiert wird und ausserhalb des Auftrags lag. Die
   Testdatei `tools/tests/test_claude_play_board_hints.py` wurde NICHT neu gefahren (kein CPU-Lauf neben der Kette); die
   Aenderung ist durch den Echtbetrieb belegt (zwei Partien, keine weitere Divergenz). Die Aenderung an `tools/claude_play.py`
   ist uncommittet.
   **Behoben 2026-10-08 in `tools/analyze_game_log.py`:** `Replayer.derive_moon_order_from_nodes` leitet die Reihenfolge
   aus den `choose_moon_top`-Zeilen DESSELBEN Spielers ab, die dem Steinhinweis bis zur `Mond-Stapel`-Zeile folgen, und
   `resolve_stone` (ID-Weg) probiert sie vor Hinweis- und kanonischer Reihenfolge; ohne Knotenzeilen ist die
   Kandidatenliste die alte. Regel am Engine-Code geprueft: `PendingMoonOrder::resolved_bottom_up` (`engine/src/moves.rs:132-136`,
   Reste plus umgekehrte Wahlfolge), Entfernen des ersten Vorkommens (`engine/src/game.rs:1145`, `:1154`). Das Log wird nicht
   mehr umgeschrieben: `rebuild_game` ruft `normalize_moon_hints` nur noch hinter dem Schalter
   `NORMALIZE_MOON_HINTS_BEFORE_REPLAY = False` (`tools/claude_play.py`). Abnahme: die 9 Logs mit Netz-Mondknoten in
   `static/log/` laufen ueber die Mondzuege hinweg (5 vollstaendig; 4 brechen spaeter an anderen Stellen ab, je einmal Netz-Stapelzug
   mit Knoten, dreimal Chip-Vollendung, kein Mondzug), g11/g12 weiter vollstaendig (342 bzw. 338 Zeilen). Tests:
   `tools/tests/test_analyze_game_log_moon_nodes.py`. Korrektur zum Befund oben: die kanonische Reihenfolge ist die
   Fabrik-Reihenfolge der Sonnenseite (`engine/src/validation.rs:176-183`), nicht nach Farbindex sortiert (Beleg:
   Hinweis `["türkis","gelb","blau"]` in `game_20261003_113013_seed576020.log`, Zeile 14).
2. **`peek` wurde vom Auto-Modus-Klassifikator abgelehnt** (Grund "Modify Shared Resources"); ich habe den Befehl nicht
   wiederholt und in beiden Partien nie vom Stapel gezogen. Folgen: (i) die `stop`-Logik aus par.14 wurde im Echtbetrieb
   NICHT ausgeuebt; von den Zuegen des Netzes sah ich nur die Rueckseiten ("Rueckseite: Wild/Special"), nie Vorderseiten, was
   zur par.14-Aussage passt; (ii) Claude hatte 0 Stapelzuege gegen 8 des Netzes, besonders in g12 (nur noch Spezialplatten).
3. **Anzeige nach Netz-Tiling:** `show` meldet nach dem letzten Netz-Tiling-Schritt weiter "am Zug: Spieler N (KI)", bis `step`
   laeuft (das Tiling-Ende des Netzes steht nicht im Log); `move` und `step` arbeiten danach richtig.

**Was NICHT gemessen wurde:** die Uebereinstimmung mit dem Netz-Vorschlag @800 (par.4 Punkt 3, nicht freigegeben, par.8);
das Orakel (`--no-oracle`, keine CPU neben der Kette), also kein delta-win% und keine Wendepunkte; keine Dauer je Netzzug und
kein `laufzeit`-Block im Artefakt (die Partien sind kein automatischer Messlauf; Wanduhrzeiten oben mit Bedenkzeit); keine
Stapelzuege durch Claude (Werkzeug-Befund 2); keine Siegquote und keine Staerkeaussage (n = 2, wechselnde Platten, Last durch die
Kette); die Kennzahlen 1a bis 3b sind von Hand aus `game.log` und Endbrett gezaehlt, nicht mit einem Werkzeug, und nur ueber die
Punktesummen gegengerechnet (oben); ob b10 die Endwertung gezielt einpreist, folgt aus zwei Partien nicht.

## par.15 GEPAARTE PARTIEN GEGEN DAS ENTITY-NETZ g4-b01 (registriert 2026-12-24, VOR der ersten Partie)

**Nutzer-Auftrag 2026-12-24, woertlich:** *"mach eine opus subsitzung auf. diese soll gegen den agent (g4-b01)
spielen. regeln sind aehnlich wie in der arena. ein sieg zaehlt nur wenn auf beiden brettern gewonnen wird. das
experiment ist zu ende sobald ein spieler 3x gewinnt"*. Nachtrag desselben Tages zur Suchform: *"mit st."*

### Regeln

- **Paar:** zwei Bretter, derselbe Seed, vertauschte Sitze. Brett A: Claude ist Spieler 0, Brett B: Claude ist
  Spieler 1; auf beiden beginnt Spieler 0.
- **Zaehlweise:** ein Sieg zaehlt nur, wenn eine Seite BEIDE Bretter gewinnt (hoeherer Endstand; bei Punktgleichheit gewinnt nach
  `docs/engine_manual.md` Abschnitt 6 der Inhaber des Startspielersteins, also wer ihn in Runde 5 genommen hat). 1:1: das
  Paar zaehlt fuer niemanden, das naechste Paar nimmt den naechsten Seed.
  *Korrigiert 2026-12-24 auf Nutzer-Einwand ("das ist nicht regelkonform"), vor dem Ende der ersten Partie: hier stand,
  ein Gleichstand der Punkte zaehle fuer niemanden und der Startspieler-Entscheid gelte nicht. Das war ein Fehler der
  Registrierung, keine Nutzer-Vorgabe.*
- **Ende:** sobald eine Seite 3 gezaehlte Siege hat. Kein Abbruch vorher, kein Nachspielen, keine Partie verworfen,
  ausser bei nachgewiesenem Werkzeugfehler (dann hier begruendet und das ganze Paar mit dem naechsten Seed ersetzt).
- **Seeds, feste Liste in dieser Reihenfolge:** 20261224001 bis 20261224012, bei Bedarf fortlaufend weiter. Vor der
  Registrierung gegreppt (Baum und `evaluations/artifacts/**/*.json`): kein Treffer.
- **Partieordner:** `evaluations/artifacts/claude_play/g4p<Paar>a` und `g4p<Paar>b`.

### Gegner

Modell `models/alphazero_g4-b01s1_leafeu.onnx`, c_puct 1,5, native Entity-Inferenz. Spec
`evaluations/artifacts/claude_play/g4-b01s1_st.spec.json` = `models/g4-b01s1.spec.json` plus
`tiling_leaf_enumeration` 1 und `tiling_leaf_round5` 1 (**ST an**, dieselben zwei Felder, die die GUI-Spec gegen die
Arena-Spec traegt, `docs/promotion_checklist.md`). Basis 400 Sims, je Knotenart nach der Spec wie in der Arena:
Hauptentscheid 565, Drehung 64, Mondreihenfolge 96, Stapel-Teilzug 200, nur Slotwahl 400, Runde 5 400.
Die Abnahme von g4-b01 (Commit `493e6432`) lief OHNE ST; der Gegner hier ist also nicht genau der dort gemessene.

### Wer spielt, und mit welcher Sicht

- Jedes Brett spielt ein eigener, frischer Subagent (Modell Opus), der vom anderen Brett, vom Seed und von frueheren
  Paaren nichts erfaehrt ausser allgemeinen Strategielehren. Diese Lehren werden unten je Paar festgehalten. Grund: das
  zweite Brett teilt verdeckte Reihenfolgen mit dem ersten, das Netz hat kein Gedaechtnis.
- Verboten: Netz- und Suchbewertungen, Hinweise, Loeser-Vorschlaege, Probespielen auf Kopien, Lesen von `.engine.log`
  und `.state_exact.json`. Erlaubt: Fensteranzeige, legale Zuege, `game.log`, Handbuch, eigene Rechnung.
- Der "Rundenschaetzer" (`estimated_score`, exakter Tiling-Loeser) steht nicht mehr im Fenster. par.11c zaehlte ihn als
  Rechenhilfe; nach den Regeln dieses Absatzes ist er ein Loeserwert.
- `chips <reihe> [i,j,..]` waehlt die Plaettchen jetzt selbst (par.9 P.13b), wie es das Netz auch darf.

### Werkzeug-Befunde vor der ersten Partie (alle an `tools/claude_play.py`, kein Engine-Bau)

1. **Seiten-Felder der Spec kamen nicht an.** Bis hierher nur der Env-Weg; jetzt `PyGame.load_search_spec` nach jedem
   Neuaufbau (`attach_opponent`), Muster `server.py::_attach_champion_spec`.
2. **Auch mit geladener Spec spielte jeder Knoten mit dem uebergebenen Wert (400):** `py.rs::ai_drafting_net_step` rechnet
   `node_kind_net_sims` und `r5_net_sims` nicht ein, die Arena tut es (`sim_budget.rs::round_adjusted_base_sims`). Jetzt
   rechnet `champion_gui_spec.arena_sims` das Budget je Knoten; das Manifest zaehlt die Entscheide je Knotenart und
   Sims (`opponent_decisions`). Auf Nutzer-Auftrag vom selben Tag ("die gui auf den hauptentscheid anpassen") nutzt
   `server.py` dieselbe Funktion, nur fuer den Champion auf der vollen Stufe (400); die Stufen 60 und 150 bleiben.
3. **Der Replayer bricht am ersten Stapelzug eines Entity-Netzes ab** (`tools/analyze_game_log.py` kennt die Zeile "hoert auf
   zu ziehen" nicht). Partien ab hier werden aus einem exakten Schnappschuss `.state_exact.json` wiederhergestellt. Der
   Replayer selbst ist nicht geaendert, `g4p*`-Logs laufen dort also nicht durch.
4. Ein erzwungener Pass stand nicht in der Zugliste (`can_pass`); jetzt wird er angezeigt.

5. `save_manifest` fing nur `PermissionError`; in der Rauchprobe brach ein Aufruf mit `OSError 22` ab. Jetzt jeder `OSError`,
   sechs Versuche. Die abgebrochene Rauchpartie lief danach aus dem Schnappschuss ohne Verlust weiter.

**Belege vor dem Start:** zwei ganze Rauchpartien eines Zufallsspielers gegen g4-b01 mit ST (Scratchpad, nicht Teil des
Experiments), jeder Zug mit Neuaufbau, beide bis zur Endwertung, inklusive Netz-Stapelzuegen; `opponent_decisions` zeigt dort
main@565, rotation@64, moon_order@96, stack_sub@200, slot_only@400, r5@400. Native Inferenz: Startmeldung "nativer Pfad
aktiv" je Prozess. ST: 6 Stellungen mit hoechstens 3 Resten (Steine plus Chips) vor dem Rundenende, gleicher Such-Seed, 565 Sims:
Wurzelwerte mit und ohne ST in allen 6 verschieden (bis 2,0 Prozentpunkte); in 4 frueheren Stellungen (5 bis 9 Reststeine)
bitgleich, dort erreicht der Suchbaum das Rundenende offenbar nicht (Deutung). GUI: Testpartie ueber den Server, volle Stufe
565 Sims im Hauptentscheid, Stufe "medium" weiter 60.

**Bekannte Rest-Unterschiede zur Arena-Form:** die Startsetzung des Netzes liest nur Env-Felder
(`py.rs::ai_start_tile_json`), also ohne ST und ohne die uebrigen Seiten-Felder, aber mit 565 Sims; die Teilzug-Knoten sind
nur auf der Netz-Seite an, in der Arena auf beiden; Such- und Nachfuell-RNG werden je Aufruf aus Seed und
Schnappschusszahl neu gesetzt.

### Was daraus NICHT folgt

Kein Elo-Knoten, keine Staerkeaussage ueber g4-b01 jenseits dieser wenigen Partien, keine Champion- oder
Generatorentscheidung, kein Trainingsmaterial. Die Zaehlweise (beide Bretter) macht Paare ohne Wertung haeufig, die Zahl
der Paare ist klein und vom Verlauf abhaengig (Stoppregel). Die Partien laufen neben Training und Sonden; die Zuege haengen
nicht davon ab (Suche sim-budgetiert, Loeser aus), die Laufzeiten sind GEBREMST.

### Nachtrag 2026-12-24, waehrend Paar 1 laeuft: Suche nach Unregelmaessigkeiten

Nutzer, woertlich: *"die subsitzung soll wieder schauen ob sie unregelmaessigkeiten im spiel entdeckt die in arena spielen
verborgen bleiben"*. Grund: in der Arena teilen beide Seiten Engine und Weltmodell, symmetrische Fehler kuerzen sich weg.
Jeder Spieler notiert (1) Abweichungen vom Handbuch samt Nachrechnung jeder Runde, (2) Sichtfragen, (3) wiederkehrende
Verhaltensmuster des Netzes, (4) Werkzeugfehler. Exakter Zustand und Engine-Log werden erst nach dem Ende BEIDER Bretter
eines Paares und nur vom Koordinator gelesen. Jeder Fund wird nachgeprueft und bekommt ein Urteil (Regelfehler /
Sichtluecke / Spielschwaeche / Werkzeugfehler / kein Befund), dazu ob er symmetrisch ist und welche Sonde ihn messen koennte.
Engine-Fehler werden gemeldet, nicht behoben. In Paar 1 kam der Auftrag bei den Spielern erst nach Partiebeginn an.

### Nachtrag 2026-12-24, waehrend Paar 1 laeuft: mehrere Paare gleichzeitig

Nutzer: *"du kannst gleich mehr subagents spielen lassen"*. Paar 2 und 3 (Seeds 20261224002 und 20261224003) starten darum
neben Paar 1; mindestens drei Paare braucht die Stoppregel in jedem Fall, es entsteht also keine ueberzaehlige Partie. Folge:
Paar 1 bis 3 spielen alle ohne Lehren aus frueheren Paaren. Gezaehlt wird in der Reihenfolge der Seed-Liste, nicht in
der Reihenfolge des Fertigwerdens. Weitere Paare starten erst, wenn der Stand sie sicher noetig macht.

**Paar 5 vorgezogen (Nutzer 2026-12-24: *"starte paar 5 gleich parallel dazu"*, vor dem Ergebnis von Paar 4):** Seed
20261224005 laeuft neben Paar 4, mit demselben Spielerauftrag. Gezaehlt wird weiter in Seed-Reihenfolge: gewinnt Claude
Paar 4, endet das Experiment dort mit 3 : 0, und Paar 5 wird als Zusatzpaar berichtet, ohne den Ausgang zu aendern.

### Funde der Spieler, einzeln geprueft

1. **Designliste des Kuppelstapels verriet gezogene Platten (g4p1b, `game.log` Z. 41-45). Urteil: Werkzeugfehler, behoben.**
   Nach `peek` und vor `stop` fehlte die eben gezogene Platte in der Zeile "Designs:", ihre Nummer war also ableitbar. Der
   Spieler gibt an, das nicht genutzt zu haben. Bevorteilt war hoechstens Claude. Ursache: das Tor `stack_stop_node` ist nur auf der
   Netz-Seite an; dort und in der GUI zaehlen verdeckt gezogene Platten weiter zur Maske (`state.rs::hidden_drawn_tile_ids`,
   `serialize.rs::dome_pool_mask`, `server.py:1069`). In der Arena also nicht vorhanden. `claude_play.py` fuegt sie jetzt
   selbst hinzu (Test `HiddenDrawStaysInDesignList`). Betroffen koennen alle vor der Aenderung gespielten Stapelzuege Claudes
   sein; Claude zog in g4p1a, g4p1b, g4p2a, g4p3a und g4p3b vom Stapel.
2. **Netz zahlt drei Chips statt zwei passender (g4p1b, `game.log` Z. 307, Runde 5). Urteil: kein Regelfehler, folgenlos.**
   Zwei der drei Chips zeigen Gelb und haetten fuer die eine fehlende Zelle gereicht (Handbuch: 2 passende ODER 3 beliebige).
   In Runde 5 sind Restchips wertlos. Die uebrigen vier Dreierzahlungen des Netzes in Paar 1 und 2 (Stand: g4p2a und g4p2b
   liefen noch) waren noetig, es hatte keine zwei passenden Chips.
3. **Gleichstand ohne Siegerangabe (g4p1a). Urteil: Werkzeugluecke, behoben.** Log und Anzeige nannten bei 87:87 keinen
   Sieger; `show` nennt ihn jetzt (`winner_text`). Die Engine entscheidet richtig (`game.rs::determine_winner`), und das
   Trainingsziel kennt den Fall (`corpus_dataset.py:468`): kein symmetrischer Defekt.
4. **Legereihenfolge folgt dem naechsten Spieler am Zug, nicht dem Startspieler (g4p2a, g4p2b). Urteil: kein Befund.** Das
   Handbuch nennt keine Reihenfolge; die Bretter sind getrennt, das Ergebnis haengt nicht daran
   (`net_mcts/tiling_leaf.rs`, Kopfkommentar "WESSEN Tiling").
5. **Viele Stapelzuege des Netzes bei Stand 0 (g4p3a: 11 in R1, 9 in R2; g4p3b: 7 in R2). Urteil: regelkonform**, Handbuch
   Phase 1: bei Stand 0 kosten weitere Zuege nichts. Ob der Weg dorthin (alle Startpunkte ausgeben) dem Netz nuetzt, ist
   offen; messen liesse es sich ueber Stapelzuege je Runde und Stand in Arena-Logs.
6. **"+3" hinter Spezialplatten der Auslage (g4p2a). Urteil: Werkzeugfehler, behoben.** Die Zahl ist nur die Typkennung der
   Engine (`dome.rs:124-128`); gezahlt wird die Rasterzeile des Spezialfelds (1 bis 6, Handbuch Abschnitt 5). Die Anzeige konnte
   den Wert einer Platte falsch nahelegen; in Paar 4 fiel sie erst waehrend der Partien weg.
7. **Dem Netz gehen die Ablagereihen aus (g4p4b R2: -10, vier Schwarz auf die Strafleiste; g4p5a R2: -12; g4p5b R4: -3).
   Urteil: moegliche Spielschwaeche**, in 3 von 10 Partien von den Spielern gemeldet, nicht systematisch gezaehlt. In g4p4b stand es danach
   bei 0, die Null-Klammer fing dort einen Teil ab. Messbar ueber Strafpunkte je Runde in Arena-Logs.
8. **Ausgabe von `done` laesst Strafe und Rundenstart weg, wenn das Netz zuerst gelegt hat; der Kopf nennt vor der
   Startplatte den falschen Spieler am Zug (g4p4b). Urteil: Anzeigeluecke, NICHT behoben und nicht selbst nachgestellt;** das
   Log ist vollstaendig.

Zu Fund 1: alle sechs Spieler von Paar 1 bis 3 haben die Anzeige gesehen oder haetten sie sehen koennen; fuenf meldeten sie
und geben an, sie nicht fuer Zuege genutzt zu haben (eigene Angabe, nicht pruefbar), g4p2b bemerkte nichts. Die Berichtigung kam,
waehrend Paar 2 und 3 liefen. Ab Paar 4 gilt durchgehend die berichtigte Anzeige.

### Ergebnis: Claude gewinnt 3 : 0 gezaehlte Paare (2026-12-24)

| Paar | Seed | Brett a (Claude Spieler 0), Claude : Netz | Brett b (Claude Spieler 1), Claude : Netz | gezaehlt | Stand Claude : Netz |
| --- | --- | --- | --- | --- | --- |
| 1 | 20261224001 | 87 : 87, Sieg Claude (Startspielerstein R5, `game.log` Z. 280) | 100 : 86 | Claude | 1 : 0 |
| 2 | 20261224002 | 65 : 50 | 78 : 64 | Claude | 2 : 0 |
| 3 | 20261224003 | 70 : 85 | 85 : 67 | niemand (1:1) | 2 : 0 |
| 4 | 20261224004 | 77 : 44 | 67 : 61 | Claude | **3 : 0, Ende** |
| 5 (Zusatz) | 20261224005 | 82 : 66 | 83 : 66 | zaehlt nicht mehr | 3 : 0 |

**Paar 1 haengt an der berichtigten Gleichstandsregel:** nach der zuerst registrierten Fassung haette es fuer niemanden
gezaehlt. Der Nutzer hat sie berichtigt, bevor eine der Partien beendet war.

**Einordnung gegen g01-g12 (Paar 1 bis 3, Einheit Punkte je Partie, aus `manifest.json` und `game.log`):**

| Grundmenge | n Partien | Siege Claude | Claude im Mittel | Netz im Mittel | Strafpunkte Claude | Strafpunkte Netz |
| --- | --- | --- | --- | --- | --- | --- |
| g01-g12 gegen die 2D-Linie (v24-b06 bis v35-b10) | 12 | 6 | 53,2 | 52,6 | 17,7 | 13,3 |
| davon g11/g12 gegen v35-b10 | 2 | 0 | 39,0 | 46,0 | 19,5 | 14,0 |
| Paar 1 bis 3 gegen g4-b01 | 6 | 5 | 80,8 | 73,2 | 8,3 | 9,5 |

Kein Staerkevergleich der Netze: andere Seeds und Wertungsplatten, inzwischen verbesserte Anzeige, anderer Spielerauftrag mit
Strategieteil und seit g01 womoeglich andere Modellstaende des Spielers. Auch das Netz punktet hier hoeher als seine
Vorgaenger.

**Bedienverstoesse der Spieler (eigene Angabe):** alle sechs Spieler von Paar 1 bis 3 haben einzelne `move`-Ausgaben gekuerzt
oder gefiltert. Das nahm ihnen Sicht, gab ihnen keine. Verbotene Dateien oder Bewertungen hat keiner gelesen.

**Lehren im Spielerauftrag ab Paar 4** (allgemein, aus Paar 1 bis 3): kompakt um zwei Nachbarspalten bauen; Wildplatten in R4 frueh
sichern; vor R5 beide Endstaende ausrechnen; Mondreihenfolge fuer Mehrfachnahmen nutzen; Chips fuer lange Reihen sparen;
Tempozuege abzaehlen.

Stellen, an denen das Netz aus Spielersicht falsch spielte (Punktkosten sind Kopfrechnung des Spielers, nicht gemessen):
- **g4p1a Z. 291 (R5):** ein einzelnes Gelb in Reihe 3 (1/3, blieb unvollendet), waehrend 2x Tuerkis auslagen, mit denen
  Claude danach Reihe 3 fuer 8 Punkte vollendete (Z. 294, 316). Bei 87:87 hat das vermutlich die Partie entschieden.
- **g4p1a Z. 71-82 (R2):** fuenf bezahlte Stapelzuege, von 8 auf 3 Punkte; laut Spieler lagen zwei Wildplatten offen aus.
- **g4p1b Z. 201 (R4):** laesst das letzte Tuerkis der grossen Fabrik liegen, das die eigene Reihe 3 vollendet haette, und
  zahlt spaeter drei Chips dafuer (Z. 247).
- **g4p5a Z. 96-133 (R2):** ohne freie Reihe nimmt es ein Schwarz und drei Gelb ganz auf die Strafleiste, -12 am Rundenende.
- **g4p5b Z. 264-266 (R5):** nimmt zwei Rot und laesst das Gelb der grossen Fabrik liegen; Claude vollendet damit Reihe 4.
- **g4p4a Z. 202-204 (R4):** laesst Platte 7 liegen, die Claude auf die Gegendiagonale legt (am Ende 10 Punkte).

#### Verlauf: der Rueckstand entsteht in Runde 1 bis 3

Mittlerer Stand am Rundenende nach Strafen, Grundmenge alle 10 Partien, Einheit Punkte, aus `game.log` nachgerechnet:

| Seite | R1 | R2 | R3 | R4 | R5 | Endstand |
| --- | --- | --- | --- | --- | --- | --- |
| Claude | 8,4 | 19,6 | 34,9 | 49,9 | 73,8 | 79,4 |
| Netz | 4,2 | 7,5 | 18,6 | 40,2 | 62,2 | 67,6 |
| Abstand | 4,2 | 12,1 | 16,3 | 9,7 | 11,6 | 11,8 |

Nach Runde 3 lag das Netz in allen 10 Partien zurueck; danach legen beide gleich viel zu. Ein Teil davon sind bezahlte
Stapelzuege (Netz 4,9 je Partie, Claude 1,9). Der Rest ist nicht zerlegt. Ob die fruehen Ausgaben spaeter zurueckkommen, ist
hier nicht messbar; die Nachmessung an Arena-Logs steht am Ende dieses Paragraphen.

#### Die sechs Standard-Kennzahlen (Mittel je Partie, n = 10 Partien je Seite; Quelle `g4p*_metrics.json`)

| Kennzahl | Claude | Netz |
| --- | --- | --- |
| 1. Vollendete Reihen R0 bis R5 | 4,2 / 4,2 / 4,7 / 2,9 / 1,6 / 0,9 | 4,7 / 4,6 / 3,0 / 1,6 / 1,9 / 0,9 |
| davon per Chips; am Ende unvollendet | 2,9; 1,6 | 2,3; 2,0 |
| 2. Volle Spalten; groesste Hoehe; Spalten >= 4 / >= 3 | 0,6; 5,3; 3,6 / 4,5 | 1,1; 5,7; 2,5 / 3,1 |
| 3. Strafpunkte; Steine auf der Leiste; Startspielerstein | 10,9; 3,8; 2,8 | 9,9; 3,7; 2,2 |
| 4. Endwertung gesamt (je Platte unten) | 5,6 | 5,4 |
| 5. Eigene Punkte | 79,4 | 67,6 |
| 6. Margin | +11,8 | -11,8 |
| Legepunkte; Spezialpunkte | 76,2; 5,4 | 63,4; 8,1 |

Punkte je Wertungsplatte, Claude : Netz (n = Partien mit dieser Platte): Vertikale Reihen 7,0 : 14,0 (2); Spezialfelder -8,5 :
-5,5 (6); Farbenreiche Reihen 1,3 : 0,7 (6); Horizontale Reihen 0 : 3,0 (4); Diagonale Reihen 6,7 : 0 (6); Aeussere Felder
8,8 : 10,8 (4); Mehrfarbige Felder 5,0 : 0 (2).

Lesart (Herleitung): Claude vollendet die mittleren Reihen R2 und R3 oefter und baut breiter, das Netz stapelt zwei hohe
Spalten. Die Endwertung trennt die Seiten nicht, die Legepunkte tun es.

**Eigene Fehler, wiederkehrend:** Spezialplatten, deren Feld leer blieb (-8,5 je Partie, wenn die Platte lag); falsch gezaehltes Tempo mit
erzwungener Strafleiste (g4p4a Z. 227: fuenf Gelb, 9 Punkte); lange Reihen, die nie fertig wurden.

**Laufzeit:** 658 bis 922 s Wanduhr je Partie mit Bedenkzeit, GEBREMST (bis zu sechs Partien zugleich, Nebenlast).

**Grenzen:** 10 Partien auf 5 Seeds; Paar 1 haengt an einem Gleichstand; Paar 1 bis 3 liefen zum Teil mit der fehlerhaften
Designliste (Fund 1). Paar 4 und 5 mit berichtigter Liste gewann Claude auf allen vier Brettern. Keine Elo-Aussage.

### Nachmessung: der fruehe Rueckstand in vorhandenen Arena-Logs (2026-12-24, Nutzer: "Nachmessen")

Nachtraeglich festgelegt, nicht vorregistriert. Keine neue Partie. Skript und Zahlen:
`evaluations/artifacts/claude_play/early_deficit.py` und `early_deficit.json` (Parser aus
`tools/probes/arena_round_breakdown.py`). Quellen: die vier Arenen t120 bis t123, je 400 Partien; g4-b01 (Seeds s1 und s2)
sitzt in jeder Partie auf einem Brett, also n = 1.600 Bretter, je 800 gegen g3-b31 und gegen g4-b02. Waechter: Stand nach
Runde 5 plus Endwertung ergibt auf 3.200 von 3.200 Arena-Brettern und 20 von 20 Claude-Partie-Brettern den Endstand.

**1. Der niedrige Stand ist fuer g4-b01 typisch.** Mittlerer Stand am Rundenende, Einheit Punkte je Brett; SE der Differenz
ueber 5 Claude-Seeds und die Arena-Bloecke:

| Seite | n Bretter | R1 | R2 | R3 | R4 | R5 |
| --- | --- | --- | --- | --- | --- | --- |
| Claude | 10 | 8,4 | 19,6 | 34,9 | 49,9 | 73,8 |
| Netz gegen Claude | 10 | 4,2 | 7,5 | 18,6 | 40,2 | 62,2 |
| g4-b01 gegen g3-b31 | 800 | 6,2 | 11,5 | 22,2 | 39,8 | 61,0 |
| g4-b01 gegen g4-b02 | 800 | 5,7 | 10,4 | 20,8 | 36,7 | 57,8 |
| Claude minus g4-b01 (Arena) | - | 2,5 (SE 0,9) | 8,7 (1,3) | 13,4 (2,4) | 11,6 (5,6) | 14,4 (6,4) |

Nur 5 % der 1.600 Arena-Bretter erreichen nach Runde 3 Claudes Mittel von 34,9. Gegen Claude lag das Netz dort noch rund
3 Punkte unter seinem Arena-Niveau.

**2. Woraus die 13,4 Punkte nach Runde 3 bestehen** (Summe R1 bis R3, Claude gegen Arena-Mittel von g4-b01): Legepunkte
32,6 gegen 24,7 (+7,9); Strafen 4,0 gegen 6,8 (+2,8); bezahlte Stapelzuege 1,1 gegen 2,8 (+1,7); Spezialpunkte 2,4 gegen
1,3 (+1,1). Die Stapelzuege sind also der kleinere Teil. In Runde 1 legt Claude 3,5 Steine, das Netz 2,2 bis 2,3; das Netz
macht dort 3,6 bis 3,7 Zuege in die Reihen 4 bis 6 und 2,4 bis 2,5 in die Reihen 1 bis 3, Claude 2,6 und 3,4.

**3. Ein frueher Rueckstand kommt kaum zurueck.** Steigung der Endmarge (Einheit Punkte) aus Sicht von g4-b01, SE ueber die
Bloecke; ab Runde 2 mit dem Abstand zu Rundenbeginn als Kontrolle:

| Endmarge je ... mehr als der Gegner | gegen g4-b02 (n = 800) | gegen g3-b31 (n = 800) |
| --- | --- | --- |
| Punkt Vorsprung nach R3 | +0,82 (0,06) | +0,86 (0,05) |
| gelegtem Stein in R1 | +5,9 (0,7) | +4,1 (0,7) |
| Zug in die Reihen 4 bis 6 in R1 | -0,6 (0,5) | +0,4 (0,6) |
| bezahltem Stapelzug in R1 | -1,5 (0,5) | -1,5 (0,4) |
| bezahltem Stapelzug in R2 | -2,0 (0,3) | -1,3 (0,3) |
| bezahltem Stapelzug in R3 | -2,1 (0,3) | -2,0 (0,2) |

Siegquote von g4-b01 gegen g4-b02 nach dem Abstand nach Runde 3: 13 % bei 15 oder mehr Punkten Rueckstand (n = 92), 81 % bei
15 oder mehr Punkten Vorsprung (n = 86).

**Lesart.** Der Verdacht traegt: das Netz eroeffnet zu punktarm, und im Schnitt holt es das spaeter nicht auf. Bezahlte
Stapelzuege gehen mit einer schlechteren Endmarge einher (Einordnung im Abgleich unten). Die Kandidaten fuer einen Hebel sind, in dieser Reihenfolge: mehr
fertige kurze Reihen in Runde 1, weniger Strafe in Runde 2 und 3, weniger bezahlte Stapelzuege.

**Grenzen.** Das sind Zusammenhaenge, keine Eingriffe: wer schlechte Auslagen hat, zieht oefter vom Stapel und legt weniger.
Ob eine andere Eroeffnung das Netz staerker macht, zeigt erst ein Arm in der gepaarten Arena. Claude spielte nur 5 Seeds.
Die Arenen liefen ohne ST, die Partien gegen Claude mit ST (`tiling_leaf_enumeration`, `tiling_leaf_round5`). Laufzeit 4,6 s
Wanduhr, ein Thread.

#### Abgleich mit `PREREG_corpus_behaviour_audit.md` Arm B (2026-12-24, Nutzer: "gleich den widerspruch zum korpus-audit ab")

Das Audit fand fuer den Sturz auf 0 in Runde 1 eine Differenz der Siegquote von -0,035, KI -0,103 bis +0,034 (268 Stuerze,
v29-Erzeugung der 2D-Linie), und schloss das Muster ab. Dieselbe Frage an geloggten Arenen der Entity-Linie, je Brett gegen
das Mittel desselben Modells in derselben Arena, SE ueber gemeinsame Seeds (`zero_fall_r1.py`, `zero_fall_r1.json`; Endstand
auf allen 132.800 Brettern nachgerechnet). Sturz = fuenf bezahlte Stapelzuege in Runde 1:

| Grundmenge | n Bretter | Stuerze | Siegquote nach Sturz, Differenz | Endmarge nach Sturz | Endmarge je bezahltem Stapelzug R1 |
| --- | --- | --- | --- | --- | --- |
| alle 166 geloggten `*_fixed200`-Arenen | 132.800 | 1.268 | -0,082 (SE 0,013) | -4,1 (0,5) | -0,66 (0,05) |
| davon t120 bis t123 (beide Seiten) | 3.200 | 24 | -0,286 (0,072) | -14,8 (3,8) | -1,5 (0,3) |

**Kein Widerspruch in den Zahlen:** -0,082 liegt im Intervall des Audits. Das Audit war zu klein, um acht Prozentpunkte zu
sehen; "kein Unterschied nachgewiesen" ist dort belegt, "kostet nichts" nicht. Andere Linie und Self-Play statt Arena
bleiben als Unterschied bestehen.

**Berichtigung der Nachmessung oben:** ein bezahlter Stapelzug in Runde 1 kostet sofort 1 Punkt, am Ende fehlen ueber alle
Arenen im Mittel 0,66. Ein Teil des Preises kommt also zurueck, nicht der ganze. In den vier g4-Arenen ist der Zusammenhang
staerker, dort stuetzen ihn aber wenige Bretter mit vielen Zuegen (24 Stuerze). Stuerze sind selten (1,0 % der Bretter) und
erklaeren den fruehen Rueckstand von g4-b01 nicht. Auch das sind Zusammenhaenge, keine Eingriffe. Laufzeit 52 s Wanduhr,
sechs Prozesse.
