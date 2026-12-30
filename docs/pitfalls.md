# Fallen (aus echten Vorfaellen)

**Kanonischer Ort seit 2026-08-28** (aus STATUS.md entflochten, Nutzer-Hinweis:
STATUS ist kein Langzeitgedaechtnis); Herkunft der Inhalte: STATUS-Stand
2026-08-28. Wer aendert, aendert HIER -- STATUS.md verweist nur noch.

Jeder Eintrag ist ein VORFALL, keine Vermutung: er ist einmal passiert und hat
Zeit oder eine Messung gekostet. Wo daraus eine stehende Regel geworden ist,
steht sie in `../CLAUDE.md`; hier steht die Herkunft, die sie glaubwuerdig
macht. Wer eine Falle ergaenzt, nennt Datum und Schaden.

- **paired_gating-Default BLOCK_SIZE=25 widerspricht der etablierten
  Blockgroesse 5** (2026-08-29, vom Nutzer im laufenden b05-Gating
  abgefangen; Schaden: ein angerechneter Erstblock, neu gestartet).
  Der Seed faellt JE BLOCK (`paired_gating.py`: `base_seed + block_idx *
  1_000_000`), alle Paare eines Blocks teilen also die Spiel-Population
  (Block-Korrelations-Lehre 2026-08-04). Mit dem Default gaebe es bei
  200 Paaren nur 8 unabhaengige Bloecke; die Praezedenz-Gatings liefen
  mit `--block-size 5` (Champion-Gating 2026-08-07: 37 Bloecke a 5).
  Behoben am selben Tag (Nutzer-Entscheid): der Default ist seit
  2026-08-29 `BLOCK_SIZE = 5`.
- **Dieselbe Falle ein zweites Mal, anderes Werkzeug** (2026-09-01):
  `paired_arena_env_ab.py` hatte weiter Default 25; die b05/b01-Arena lief
  damit 80 Partien in Bloecken 25/25/25/5, vom Nutzer nach dem ersten Lauf
  abgefangen (Schaden: ein Lauf von 16 min verworfen, Kette neu gestartet).
  Lehre: ein Default wird in ALLEN Werkzeugen derselben Familie umgestellt,
  nicht nur im gerade benutzten. Seit 2026-09-01 steht 5 in allen fuenf
  gepaarten Arena-Werkzeugen (`working_rules.md`, "Blockgroesse 5"), und der
  Messlauf-Skill fragt es vor dem Start ab.
- **CPU-Nebenlast verstuemmelt Arena-Partien** (2026-08-20). Derselbe
  8-Partien-Smoke lieferte unter Last zwei verschiedene Ergebnisse (eine
  Partie endete 3:1), ohne Last dreimal byte-identisch. **Arena-Messungen
  laufen EXKLUSIV** -- keine zweite Arena, keine Sonde mit Suchlauf, kein
  Training, auch kein `cargo`-Lauf. Determinismus-Checks zaehlen nur unter
  denselben Lastbedingungen wie die Messung.
  Regel dazu: `CLAUDE.md`, Abschnitt "Messungen laufen EXKLUSIV -- und ein
  Build ist Nebenlast".
  **UEBERHOLT fuer die Entity-Arenen (2026-12-05):** 20 Partien exklusiv und
  neben einer `cargo build`-Schleife wiederholt, beide Male GLEICH mit dem
  Originallauf (`tools/probes/arena_load_bytecheck.py`). Die Ursache des
  Vorfalls vom 2026-08-20 ist nicht nachtraeglich geklaert worden; der Befund
  gilt fuer sim-budgetierte Suche ohne Runde-5-Loeser, nicht darueber hinaus.
- **"Erste N je Datei" ist ein stiller Rundenfilter** (2026-08-25). Sonden,
  die je Datei die ersten N qualifizierenden Datensaetze nehmen, ziehen
  Fruehspiel-Stellungen -- Datensaetze stehen in Zugreihenfolge.
  `floor_action_aversion_gate.py` hatte dadurch 268 von 280 Stellungen in
  Runde 1 und ein daraus abgeleitetes Verdikt, das nur fuer Runde 1 galt;
  repariert (`rounds=`/`seed=`, Bestandsauswahl byte-identisch erhalten).
  **Gleiches Muster, gleiche Wirkung, NICHT repariert:
  `long_row_init_knob_effect.py` misst ausschliesslich Runde 1** (alle 240
  Stellungen). Gegenprobe: `long_row_prior_gate.py` hat dasselbe Muster, aber
  einen groesseren Deckel und ist unauffaellig (12/105/82/61) -- die Falle
  haengt am Verhaeltnis Deckel zu Trefferdichte.
- **Jede .py-Aenderung im Baum startet den Spielserver neu -- auch eine, die
  er nie importiert** (2026-08-29, 23:21:45; Schaden: die laufende
  Mensch-gegen-Netz-Partie des Nutzers wurde mitten im Spiel unterbrochen,
  eine Doku-Berichtigung an einer SONDE hat gereicht). `server.py:1656` ruft
  `app.run(debug=True, port=5000)`, damit laeuft der Werkzeug-Reloader.
  Belegkette, gemessen: PID 22944 ist der Reloader-Waechter (seit 23:11:36),
  sein Arbeits-Kind wurde um 23:21:45 durch PID 29076 ersetzt; die mtime von
  `tools/probes/column_completion_legality_probe.py` ist auf die Sekunde
  dieselbe, und ab 23:23:30 laeuft ein neues Spiellog. Die Datei wird von
  `server.py` NICHT importiert (gegengeprueft, kein Treffer), `watchdog` ist
  NICHT installiert.
  **Gegenprobe im selben Zeitfenster:** eine Aenderung an dieser Datei hier
  (`docs/pitfalls.md`, 23:19:28) hat KEINEN Reload ausgeloest -- das Kind von
  23:11:36 lief unveraendert weiter. `.md`/`.json` sind unbedenklich, `.py`
  ist es nicht.
  Mechanismus HERGELEITET, nicht geprueft (die Werkzeug-Quellen liegen
  ausserhalb des Projektordners, dort wird nicht nachgelesen -- Nutzer-Regel
  2026-08-28): der Stat-Reloader beobachtet ueber `sys.path` offenbar den
  ganzen Baum, und `sys.path[0]` ist das Projektverzeichnis.
  Regel daraus, zwischen parallelen Sitzungen abgestimmt: **solange eine
  Server-Partie laeuft, keine `.py`-Aenderung irgendwo im Projektbaum** --
  auch keine reine Kommentar- oder Docstring-Korrektur. Wer eine plant,
  fragt vorher, ob gespielt wird.
  Entschaerft am selben Abend (Nutzer-Auftrag, Commit a4e1fb0): der Reloader
  ist per Default aus, Opt-in ueber `MOSAIC_SERVER_RELOAD=1`, `debug=True`
  bleibt fuer Tracebacks. **Die Entschaerfung hat sich beim Einbau selbst
  vorgefuehrt**: der Edit an `server.py` loeste um 23:38:15 den naechsten
  Reload aus (Kind 29076 durch 32316 ersetzt, Waechter 22944 unveraendert).
  Sie wirkt erst nach einem MANUELLEN Serverneustart -- ob der noch laufende
  Waechter von 23:11 bis dahin weiter watcht, ist NICHT geprueft (waere nur
  durch eine absichtliche `.py`-Aenderung pruefbar, und die verbietet sich
  bei laufender Partie).
  **Sperre aufgehoben am 2026-08-30, am Code geprueft:** `use_reloader`
  haengt an `MOSAIC_SERVER_RELOAD == "1"` und geht so an `app.run`
  (server.py:1775/1778) -- ohne die Variable ist der Reloader AUS. Der
  manuelle Neustart ist am 2026-08-30 erfolgt (STATUS). `.py`-Aenderungen
  bei laufender Partie sind damit wieder unkritisch, solange der Server
  ohne diese Variable laeuft. Die oben genannte Fundstelle `server.py:1656`
  ist der Stand des Vorfalls und beschreibt nicht mehr den heutigen Code.
- **Emoji-Fortschrittszeilen killen Hintergrundlaeufe auf cp1252**
  (2026-08-30, `tools/build_cache_incremental.py --watch`; Schaden: der
  Cache-Co-Bau der v22-b05-Erzeugung starb nach Sekunden, der erste
  Produktionstest des Watch-Modus waere ohne Kontrolle ausgefallen).
  `UnicodeEncodeError: 'charmap' codec can't encode character
  '\U0001f4e6'` beim ERSTEN Fortschritts-print: im Hintergrundlauf ohne
  `-X utf8` ist stdout cp1252, und die Werkzeuge dieses Projekts drucken
  Emoji. Zwei Ausweege, beide gebaut: `PYTHONIOENCODING=utf-8` bzw.
  `python -X utf8` beim Aufruf, UND dauerhaft
  `sys.stdout.reconfigure(encoding="utf-8", errors="replace")` am
  Modulanfang (in build_cache_incremental seit 2026-08-30). Wer ein neues
  Werkzeug mit Emoji-Ausgabe schreibt, macht das gleich mit -- sonst
  faellt es genau dann aus, wenn es unbeaufsichtigt laufen soll.
  Verwandt, aber NICHT dasselbe: `subprocess text=True` dekodiert
  EINGEHENDE Ausgabe als cp1252 (naechster Eintrag).
- **`subprocess.run(text=True)` ohne `encoding=` dekodiert unter Windows
  cp1252** (2026-08-11), unabhaengig von `PYTHONIOENCODING` (das steuert nur
  Pythons EIGENES stdio). In diesem UTF-8-Repo immer `encoding="utf-8"` (bei
  Diagnose-/stderr-Pfaden zusaetzlich `errors="replace"`); Hausmuster:
  `tools/check_conventions.py` (Z.114/123, in dieser Sitzung gelesen). Zwei
  Ausfallarten: (1) lauter Crash bei in cp1252 undefinierten Bytes (0x81, 0x8D,
  0x8F, 0x90, 0x9D) im Reader-Thread; `subprocess.run` selbst wirft nicht,
  `.stdout` bleibt `None`, der sichtbare Fehler (`TypeError: data must be str,
  not NoneType`) zeigt nicht auf die Ursache; (2) stille Verfaelschung zu
  Mojibake (ein Halbgeviertstrich plus "ue" wird zu Zeichensalat), Umlaute sind
  also kein Fruehwarnsystem. Besonders kritisch, wo `proc.stderr[-2000:]` in
  eine Fehlermeldung geht (`paired_arena_*`-Orchestratoren). Unkritisch nur bei
  beweisbar reiner ASCII-Ausgabe (`git rev-parse HEAD`). Beide Ausfallarten und
  die Byte-Liste stammen aus der Memory-Notiz vom 2026-08-11, nicht neu
  nachgestellt (ungeprueft).
- **Der Replayer raet die Chip-Auswahl -- und raet sich Partien kaputt**
  (2026-08-29, an `static/log/game_20260823_085652_seed546483.log`; Schaden:
  eine Mensch-Referenzpartie galt als unreplaybar, die Orakel-Messung lief
  auf 11 statt 12 Partien). Symptom: `ValueError: Reihe 6 nicht mit Chips
  komplettierbar` (`engine/src/py.rs:343`) mitten in einer Partie, deren Zug
  real gespielt und geloggt wurde.
  Ursache ist eine Pfad-Asymmetrie, KEINE Engine-Aenderung: die KI waehlt
  ihre Chip-Allokation exakt (`py.rs:911` -> `apply_bonus_chips_with`,
  `round_end.rs:590`, beliebige gueltige Teilmenge), der Replayer spielt
  JEDE geloggte Vollendung -- auch die der KI -- ueber den Menschen-Einstieg
  `apply_tiling_chips` (`analyze_game_log.py:926`), und der ist GREEDY
  (`round_end.rs:458` -> `:525` -> `:487`: ohne zwei farbgleiche nimmt er
  `pool.iter().take(3)`, die ersten drei der Hand). Die Chip-Logzeile
  (`py.rs:925`) nennt nur die Reihe, nie die verbrauchten Chips -- die
  Divergenz ist damit UNSICHTBAR und schlaegt erst Runden spaeter zu.
  Nachgerechnet an der Partie: greedy verbrennt in R2 den Chip
  türkis+gelb, dem in R4 der zweite gelb-Traeger fehlt (3 statt 2 Chips
  bezahlt), und in R5 fehlt der KI genau ein Chip fuer Reihe 6 (Hand
  4 Chips, davon 1 rot-tragend, 2 fehlende Zellen -> unter
  `chips_complete`, `round_end.rs:514`, unmoeglich). Mit freier
  Allokationswahl ist dieselbe Partie unter der HEUTIGEN Regel vollstaendig
  konsistent (erschoepfende Suche ueber alle drei KI-Vollendungen).
  Mehrzellige Vollendungen sind normal, nicht der Ausloeser: ueber die 13
  Server-Logs 36x eine fehlende Zelle, 10x zwei, 1x drei.
  **Wer diese Abbrueche zaehlt, darf sie in DIESER Partie nicht
  `maybe_silent_chip_complete` zuschreiben** -- der stille Pfad hat hier
  nachweislich NICHT ausgeloest, der Abbruch kommt aus dem regulaeren
  `apply`-Pfad.
  **Diese Zuschreibung gilt aber NUR fuer Logs mit Chip-Zeilen** (Mensch- und
  Server-Partien). Nachgemessen am 2026-08-30 an 20 Arena-Partien aus
  `paired_arena_env_imm_netvnet.json`: dort laufen **alle** Chip-Vollendungen
  still (in den drei abbrechenden Partien 14 stille, 0 geloggte), denn der
  KI-Pfad loggt nicht -- die Abbrueche kommen dort also sehr wohl aus
  `maybe_silent_chip_complete`. Die Korrektur vom 2026-08-29 war fuer die
  eine untersuchte Partie richtig und als PAUSCHALE Aussage falsch; die
  gemeinsame Ursache ist nicht der Einstieg, sondern das Raten
  (`greedy_chip_indices`) hinter BEIDEN.
  Repariert am 2026-08-30 (Commit cf53aab): `apply_tiling_chips_with` wendet
  eine explizite Auswahl an, `chip_allocations_json` zaehlt die zulaessigen
  auf -- die Regel bleibt in der Engine, der Replayer waehlt nur aus und
  faehrt ohne Plan weiter greedy (Bestandsverhalten). Bei einem Fehlschlag
  sucht er rueckwaerts, orakelfrei, und laeuft dann einmal in voller
  Bestueckung. Abnahme: 14 von 14 Server-Logs, vorher 13.
  **Zwei Dinge bleiben stehen.** Erstens ist die rekonstruierte
  Chip-Historie eine PLAUSIBLE, nicht die tatsaechliche -- sie erfuellt
  dieselbe Regel und dasselbe Log, aber welche Chips real lagen, gibt das
  Log nicht her; relevant, weil das Netz Chips als Merkmal sieht
  (`features.rs`). Zweitens erbte das nur, wer ueber `run()` geht.
  **Beide offenen Enden am 2026-08-30 nachgezogen** (zweiter Punkt erledigt,
  erster bleibt eine Eigenschaft der Rekonstruktion und kein Fehler):
  `tools/probes/column_completion_legality_probe.py::replay_arena_game` baut
  `Replayer`/`_run_loop` nicht mehr selbst, sondern faehrt
  `_replay_once`/`_search_chip_plan` -- DIESELBEN Funktionen wie `run()`,
  nur mit `header`/`lines` aus dem Arena-Adapter statt aus `load_log` (`run()`
  selbst ist datei-basiert und fuer Arena-JSON nicht nutzbar).
  Das allein reichte NICHT: die Plan-Suche hing nur an `apply_chip_completion`,
  also am geloggten Pfad, und Arena-Partien haben davon keinen einzigen
  (siehe Messung oben). Darum haengt jetzt auch `maybe_silent_chip_complete`
  am selben `chip_plan` -- ohne Plan-Eintrag weiter greedy, Bestandsverhalten
  byte-gleich, nur der Fehlerfall bekommt eine zweite Chance. Der Logtext
  beider Engine-Einstiege ist zeichengleich (`py.rs:353` vs `:398`), die
  Zeilen-Gegenprobe sieht den Unterschied also nicht.
  Abnahme: dieselben 20 Arena-Partien 17 -> **20 von 20** (gerettet: seeds
  1000, 1006, 1015); `static/log/*.log` ueber `run()` weiterhin 12 von 12,
  und `game_20260823_085652_seed546483` findet unveraendert den Plan
  `{0: [0, 2, 3]}` -- die Abnahme aus cf53aab bleibt bitgleich.
- **Eine neue Diagnosezeile im Partie-Log bricht den Replayer** (2026-09-17).
  Commit 42167aef haengt je Partie `[rt_leaf] leaves= pseudo= applied=` ans
  Log (`engine/src/self_play.rs:4275-4281`, nur bei gesetztem Knopf
  `MOSAIC_ROUND_TRANSITION_LEAF`). Die Zeile steht zwischen "Das Spiel ist
  beendet!" und der Endwertung und gehoert zu keinem `apply_*`-Aufruf -- der
  Replayer kann sie nie selbst erzeugen und brach mit `ReplayDivergence:
  Zeile 339 (Runde 5) nicht als primaere Aktionszeile erkannt`. Schaden:
  **0 von 360 Partien replaybar** in
  `evaluations/artifacts/arena_columns_rt_leaf_on_vs_off_s20261152.json`,
  gegen 40 von 40 im Lauf ohne den Knopf
  (`arena_columns_rt_leaf_kosten_ohne_s20261151.json`).
  Die aeltere Zeile `[moon_order] applied= changed=` (`self_play.rs:4256-4261`)
  war NICHT harmlos, sondern nur nie gefahren: sie sitzt an genau derselben
  Stelle (`moon_order_diagnostics_s20261110.json`, `games[0]["log"]` Zeile 308,
  direkt vor `🏆 ... Endwertung`) und haette denselben Abbruch erzeugt, sobald
  jemand ein Log mit gesetztem Knopf nachspielt.
  **Loesung: eine LISTE statt eines Sonderwegs.**
  `analyze_game_log.DIAGNOSTIC_LINE_MARKERS` (heute `[moon_order]`,
  `[rt_leaf]`) plus `is_diagnostic_log_line(text)`; `_run_loop` ueberspringt
  solche Zeilen vor der Klassifikation. Der Skip sitzt bewusst im Loop und
  nicht in `load_log()`, damit auch die Replay-Wege mitgeheilt sind, die ihre
  `LogLine`-Liste selbst aus Arena-JSON bauen
  (`tools/probes/column_completion_legality_probe.py::lines_from_arena_log`).
  **Wer eine neue Diagnosezeile in die Engine schreibt, traegt ihren Marker im
  selben Zug dort ein** -- sonst ist die naechste Nacht-Auswertung wieder
  leer. Festgenagelt in `tools/tests/test_replayer_skips_diagnostic_lines.py`.
- **Kanonische gegen gewaehlte Mondreihenfolge im Log** (2026-10-08). Bei
  einem Netz-Steinzug mit Mondknoten traegt das `#a`-Feld `moon_order` nur die
  KANONISCHE Restfolge (Fabrik-Reihenfolge der Sonnenseite,
  `engine/src/validation.rs:176-183`); die gespielte Reihenfolge steht in den
  folgenden `#a`-Zeilen vom Typ `choose_moon_top` desselben Spielers (oberster
  Stein zuerst). Wer `moon_order` aus dem Hinweis fuer die gespielte haelt,
  liegt bei jeder abweichenden Wahl falsch: der ID-Weg des Replayers brach
  daran mit "Divergenz" ab (9 von 9 Logs mit Netz-Mondknoten in `static/log/`
  hatten mindestens eine abweichende Wahl). Regel: unten -> oben = Reste in
  Hinweisfolge ohne die gewaehlten Farben (je Wahl das erste Vorkommen) plus
  die Knotenfolge UMGEKEHRT (`PendingMoonOrder::resolved_bottom_up`,
  `engine/src/moves.rs:132-136`). Behoben in
  `analyze_game_log.py::Replayer.derive_moon_order_from_nodes`; Tests in
  `tools/tests/test_analyze_game_log_moon_nodes.py`. Die Logs selbst bleiben
  unveraendert; die Text-Zeile `Mond-Stapel:` zeigt die gespielte Folge.
- **Python schreibt auf Windows still CRLF** (2026-08-25). Ein Skript mit
  `write_text` wandelte in 137 Dateien LF in CRLF; in einer Datei waren das
  971 Byte Zuwachs bei zwei geaenderten Zeilen. `git diff` zeigte wegen der
  Normalisierung weiter zwei Zeilen -- aufgefallen ist es nur an der
  Datei-Groessen-Ratsche. Wer so ein Skript schreibt: `newline` auf LF setzen.
- **Totes Wheel: Zahlengleichheit bei gleichen Seeds ist ALARM** (2026-08-25).
  Eine gepaarte 200-Partien-Arena lieferte NULL diskordante Paare, Block fuer
  Block identisch. Das war kein "kein Effekt", sondern ein Wheel ohne den
  gemessenen Knopf: Wheel 13:14, Knopf-Einbau 13:28. Neun Minuten Messzeit auf
  totem Code. Wer einen Knopf misst, prueft VORHER, ob das installierte Modul
  ihn kennt -- und zwar mit `knob_registry_json()`, nicht mit
  `engine_config_json()`: letzteres listet nur ausgewaehlte Werte und meldete
  auch nach korrektem Neubau "nicht bekannt". **Ein negatives Ergebnis aus
  einem ungeprueften Instrument ist kein Befund.**
- **Prereg-Koepfe veralten gegen ihren eigenen Koerper** (2026-08-25, zweimal
  an einem Tag). `PREREG_chance_nodes` behauptete ein Merkmal, das es nicht
  gibt; `PREREG_heuristic_v2_long_rows` fuehrte par.11 als "ungemessen",
  waehrend par.11.1 laengst das Ergebnis trug. Beide Male hat der Kopf einen
  Leser in die Irre gefuehrt. Die Pflegeregel ist nicht Kosmetik.
  Regel dazu: `CLAUDE.md`, Abschnitt "Prereg-Statuskopf und Index".
- **Wheel nach Engine-Aenderung neu bauen.** `cargo test` gruen heisst nicht,
  dass Python den neuen Code sieht. `maturin develop` scheitert hier (kein
  Virtualenv); der Weg ist `maturin build --release` plus
  `pip install --force-reinstall --no-deps`.
- **Backticks in doppelten Quotes** werden von der Shell ausgefuehrt --
  Markdown-Code-Spans verschwinden spurlos aus Text, der ueber `python -c`
  oder `git -m` geschrieben wird. Heredoc mit einfachen Quotes benutzen.
- **Ein fehlendes Flag meldet sich nicht -- es ist ein Default** (2026-08-26).
  In drei Reproduktionslaeufen fehlte `--heuristik-variante hv2`; der
  Default ist `hv1` (`self_play.py`). Gemessen wurde `hv1` gegen einen
  `hv2`-Korpus, der falsche Befund wurde committet (`b54b41d`) und an die
  Parallelsitzung gemeldet. Der Kontrollmechanismus war da: `self_play.py`
  schreibt `cli_args` ins Manifest neben die Daten. **Regel daraus: vor der
  Auswertung das erzeugte Manifest gegen das Referenz-Manifest halten.**
- **Die falsche Referenz ist so teuer wie die falsche Messung** (2026-08-26).
  Das Anker-Tor wurde zuerst gegen `play_arena_game` gemessen statt gegen
  `unified_game_loop` -- Ergebnis 0/6 und die Fehldeutung "die Umstellung
  verschiebt den Anker". Es gibt DREI In-Process-Pfade, und nur einer traegt
  den Anker (siehe `architecture_reference.md`).
- **Aus dem Vorhandensein eines Feldes folgt nicht seine Wirksamkeit**
  (2026-08-25/26, fuenfmal an einem Tag). `tiling_net: Some(net)` heisst nicht
  "das Netz steuert das Tiling"; `--heuristik-variante` in der Signatur heisst
  nicht, dass die Variante ankommt; "kein Schreiber im Baum" heisst nicht "von
  Hand erzeugt". Gegenmittel jedes Mal: Default, Reichweite und Aufrufer
  ansehen.
- **Eine reine Verschiebung laesst Altbestand als "neu" erscheinen**
  (2026-08-27). Der Bezeichner-Linter (Regel 7) schlug beim A-Commit an
  `PARTIE_GEWICHT`/`conj_breite` an, obwohl nichts Neues entstand. Das ist
  kein Fehlalarm: verschobener Altbestand kommt so ueberhaupt erst einmal
  unter die Regel.
- **Ein umgangenes Tor erzieht zum Umgehen** (Bilanz 2026-08-27). Die
  Datei-Groessen-Ratsche hat 10-mal die Basislinie neu gelegt und **null**
  Zerlegungen bewirkt; sie ist deshalb WARNUNG statt Blocker. Waechter an
  Ausloesungen-gegen-Wirkung messen, nicht am blossen Vorhandensein.
- **Eine Herleitung aus dem Code ist eine Hypothese, kein Befund**
  (2026-08-25; Schaden: vier Herleitungen lagen am selben Tag im VORZEICHEN
  falsch, drei in der Parallelsitzung und eine hier). Der Fall hier: Kriterium
  6 "startet bei -27" -- falsch, `special_empty` zaehlt nur Spezialfelder auf
  bereits GELEGTEN Platten, das Konto startet bei 0. Die Code-Seite steht in
  `architecture_reference.md`, Abschnitt "Konstanten mit Fallstrick"; hier
  steht der Vorfall. Regel daraus: wer aus dem Code ableitet, markiert es als
  Herleitung, bis eine Messung oder ein zweiter Leser sie bestaetigt.
- **Cache-Bloecke sind nach ihrem INHALTSSCHLUESSEL benannt, nicht nach
  ihrer Quelldatei** (2026-08-30, Nutzer-Einwand "das ist fuer mich so
  nicht handelbar"; Schaden: 100 verwaiste Bloecke mit 83 MB lagen
  unauffindbar in data/, nachdem die zugehoerigen Messkorpora geloescht
  waren). `.filecache_<key>.h5` -- die Zuordnung steht NUR in den
  HDF5-Attributen (`mosaic_files_first`/`_last`, `mosaic_cache_key_full`).
  Wer Korpusdateien loescht, hinterlaesst damit Bloecke, die niemand
  mehr zuordnen kann und die nie wieder getroffen werden.
  **Werkzeug dafuer seit 2026-08-30: `tools/cache_inventory.py`** --
  listet Zuordnungen (`--list`), findet Waisen (`--orphans`) und druckt
  auf Wunsch die Loeschliste (`--print-delete-list`); es loescht
  NICHTS. Nach jeder groesseren Korpus-Loeschung einmal laufen lassen.

- **Ein Harness-Stopp trifft Hintergrundaufgaben ungleich (2026-09-05, 19:39,
  ohne Nutzeraktion):** ein direkt in der Hintergrund-Shell gestartetes
  `python train.py` starb (Epoche 9/12), waehrend `bash tools/<kette>.sh`-
  Skripte als verwaiste Prozesse WEITERLIEFEN und weiter in ihre
  Ausgabedateien schrieben, obwohl der Harness "[killed]" gemeldet hatte.
  Folgen: (1) nach einer Stopp-Meldung ZUERST die Prozessliste pruefen
  (`Get-CimInstance Win32_Process`), sonst startet man eine laufende Kette
  doppelt; nur wartende Ketten beenden und neu starten, laufende Messungen
  stehen lassen. (2) Trainings per `--resume` fortsetzen (Zwischenstand je
  Epoche, working_rules "Abgebrochenes Training FORTSETZEN") -- hier eine
  halbe Epoche Verlust statt zwei Stunden. (3) Lange Trainings eher ueber ein
  Ketten-Skript starten als nackt (Beobachtung aus einem Fall, kein Beleg).
  Wahrscheinliche Ursache (Nutzer, nicht belegt): die Sitzung lief als
  Hintergrundauftrag einer parallelen Bedienanwendung, die geschlossen wurde;
  deren Kindprozesse gingen mit. Solange Laeufe an einer Sitzung haengen,
  die Anwendung offen lassen.

**NACHTRAG 2026-09-07 (Nutzer):** die Chip-Zeile traegt seither das Symbol 🎴 (vorher
🎫; 🎴 stand schon fuer "Bonusplaettchen aufgedeckt", execution.rs) UND die verbrauchten
Plaettchen in Klammern -- `🎴 <Name> komplettiert Reihe N mit Bonus-Chips (3 Plättchen:
rot, gelb+blau, schwarz)!`. Damit ist der oben beschriebene Schaden an der Wurzel behoben:
welche Chips real verbraucht wurden, steht jetzt im Log. Altlogs tragen weder Symbol noch
Zusatz; `tools/analyze_game_log.py` traegt dafuer zwei datierte Toleranzen
(`chip_symbol_toleriert`, `chip_zusatz_toleriert`) und einen Regex, der beide Symbole trifft.

- **Der Modell-Snapshot aus `train.py` scheitert reproduzierbar mit 0xC0000142**
  (2026-09-08 bei `v25-b01`, 2026-09-09 bei `v26-b01`; Schaden: zweimal stand der
  Champion ohne eigenen restic-Stand da, gemerkt hat es beide Male nur eine
  Warnzeile im Trainingslog). `0xC0000142` ist `STATUS_DLL_INIT_FAILED`: das Kind
  kommt nicht bis zu seiner `main()`. Dasselbe Skript von Hand nach dem Training:
  **4 Sekunden, Rueckgabe 0**.
  **Was geprueft ist:** die Umgebung ist NICHT die Ursache -- ein PowerShell-Kind
  mit der geerbten Umgebung aus derselben Shell laeuft mit Rueckgabe 0 durch
  (2026-09-09). **Was Vermutung bleibt:** der Trainingsprozess haelt an dieser
  Stelle noch das ganze Fenster (13 GB RSS, 17,8 GB Commit), und das Kind bekommt
  seine DLLs nicht mehr initialisiert.
  **Handgriff, wenn es wieder passiert:** `powershell -NoProfile -File
  tools/snapshot_models.ps1 -Version <name>`. Seit 2026-09-09 legt `train.py` bei
  Fehlschlag zusaetzlich `models/.snapshot_pending_<name>.txt` mit genau diesem
  Befehl ab, raeumt vorher auf (gc + CUDA-Cache) und wiederholt einmal -- die
  Vermutung ist damit nicht bewiesen, aber der Snapshot geht nicht mehr verloren.
  **Vorsicht bei der eigenen Reparatur:** der erste Entwurf reichte dem Kind eine
  handgebaute Weissliste als Umgebung durch und haette es damit erst richtig
  kaputtgemacht -- unter Windows sind die Schluessel in `os.environ`
  GROSSGESCHRIEBEN, `SystemRoot` und `OneDrive` fielen still heraus, PowerShell
  scheiterte in der Trockenprobe mit 0x8009001d. Die Trockenprobe hat den Fix
  gerettet, nicht das Nachdenken.


- **Eine Kette, die per Heredoc geschrieben UND im selben Befehl gestartet wird,
  wartet auf sich selbst** (2026-09-16, 30 Minuten Stillstand, zwei Sitzungen).

  Die Wartebedingung jeder Nachtkette fragt
  `Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -match '[t]rain\.py|...' }`.
  Wird das Skript als `cat > kette.sh <<'SCRIPT' ... SCRIPT` geschrieben und
  danach im GLEICHEN Befehl gestartet, traegt der Wrapper-bash den kompletten
  Skripttext in seiner eigenen Kommandozeile -- am 2026-09-16 waren das 6.554
  Zeichen, darin woertlich `train.py`, `paired_gating.py` und
  `build_cache_incremental.py`. Der Filter findet diesen Wrapper und meldet
  "belegt", fuer immer.

  **Die uebliche Haertung hilft hier NICHT.** Die Zeichenklasse (`[t]rain` statt
  `train`) schuetzt gegen den eigenen SUCHBEFEHL; hier traegt aber ein fremder
  Prozess den Suchbegriff als NUTZLAST. Ebensowenig hilft "leere Antwort gilt als
  belegt" -- die Antwort ist nicht leer, sie ist falsch positiv.

  **Zwei Handgriffe, beide noetig:**

  1. Im Filter zusaetzlich auf den Prozessnamen pruefen:
     `-and $_.Name -match 'python'`. Eine Messung ist ein Python-Prozess, kein
     bash. Nachgezogen in `night_v29_b04_moon_played_v2.sh`,
     `night_v29_envelope_value_ab.sh`, `night_v29_generate.sh`.
  2. Kettenskripte **als Datei starten** (`bash tools/kette.sh` als eigener
     Aufruf), nie Schreiben-und-Starten in einem Befehl.

  **Warum das hier steht und nicht als Einzelfall durchgeht:** es war der DRITTE
  Vorfall derselben Familie (2026-09-09: 35 Minuten Stillstand; Nacht auf
  2026-09-13: die wartende Leiter-Kante startete gar nicht). Der Kommentar in
  `night_v29_generate.sh` sagte zu diesem Zeitpunkt "GEHAERTET" und meinte die
  ersten beiden Stufen -- ein Schutzversprechen, das die dritte Bauform nicht
  deckte.

  **Schaden ueber die eigene Spur hinaus:** der blockierende Wrapper enthielt auch
  `build_cache_incremental`, und die Kette einer PARALLELSITZUNG filterte darauf.
  Sie wartete ebenfalls seit 15:45 leer und lief binnen Sekunden an, nachdem der
  Wrapper beendet war. Wer eine haengende Kette findet, prueft deshalb nicht nur
  die eigene.

  **Erkennungszeichen:** in den Hintergrundaufgaben steht im Minutentakt
  "belegt", waehrend `Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' }`
  NICHTS zurueckgibt. Den Filter dann woertlich nachfahren und ausgeben lassen,
  WELCHER Prozess ihn ausloest -- die Laenge der Kommandozeile verraet den
  Wrapper sofort.

  **Und beim Aufraeumen:** `TaskStop` beendet den Wrapper, das bereits gestartete
  Skript laeuft verwaist weiter (bekannt aus dem Harness-Stopp 2026-09-05). Das
  ist hier sogar erwuenscht -- ohne den Wrapper findet seine Wartebedingung
  nichts Falsches mehr -- kostet aber die Fortschrittsanzeige im Harness. Den
  Stand liest man dann an den Artefakten ab.

- **Dateien, die ein laufender Lauf nachlaedt, nie waehrend des Laufs aendern**
  (2026-09-03, zweimal; 2026-09-10). Ein Messlauf ist kein Snapshot seiner
  Eingaben: Spec-JSONs (`models/*.spec.json`), Modellpfade, Dateilisten,
  Traeger-Manifeste und das laufende Bash-Skript selbst gehoeren waehrend des
  Laufs zum Lauf. Eine Arena (`paired_arena_env_ab`) las die Spec je 5er-Block
  neu mit dem INSTALLIERTEN Wheel; ein neues Pflichtfeld brach sie mit
  "unbekanntes Feld" ab (35 Partien und eine Arena-Richtung verloren; Zahl aus
  der Memory-Notiz, nicht nachgezaehlt). Bash liest Skripte inkrementell nach
  Datei-Offset; ein Edit am laufenden `night_v27_freeze.sh` erzeugte einen
  Syntaxfehler am Skriptende. Handgriff: vor jedem Patch an Spec/Liste/Manifest
  pruefen, ob ein Hintergrundlauf sie liest; wenn ja, neue Datei unter neuem
  Namen anlegen und die alte bis zum Ende unangetastet lassen (auch bei
  Kettenskripten: Kopie, nicht das Original). Spec-Pflichtfelder sind besonders
  tueckisch (alte Datei fuer neues Wheel UND neue Datei fuer altes Wheel
  ungueltig). Beleg-Chronik: `archive/history.md` (nicht neu geprueft).
- **`$TMPDIR` ist im Bash-Tool LEER** (2026-09-16 gefunden). `$TMPDIR/x.py`
  wird zu `/x.py`, in Git Bash die Git-Installationswurzel, also ausserhalb des
  Projekts, still. 18 Streudateien aus 8 Sitzungen lagen dort (Zaehlung aus der
  Memory-Notiz, ungeprueft). Scratchpad-Pfad ausgeschrieben angeben oder TMPDIR
  im Befehl setzen. (`$TMP`/`$TEMP` ungeprueft.)
- **cargo "os error 32" in `engine/target` (OneDrive-Sperre), 2026-09-12:**
  `cargo test --release` scheiterte beim Schreiblauf der Paritaets-Fixture mit
  "failed to remove ...rcgu.o ... (os error 32)"; der sofort folgende zweite
  Aufruf lief gruen (Ursache vermutlich OneDrive-Sync, ungeprueft). Ein
  Ketten-Skript mit Abbruch-Tor wertete das als roten Bau und stoppte die Nacht
  (30 min verloren, Memory-Angabe; der Vorfall steht auch in
  `measured_runtimes.md`). **Regel:** bei os error 32 den cargo-Aufruf einmal
  wiederholen, den Code nicht suchen; cargo-Schritte in Ketten vertragen
  `cargo ... || cargo ...`.
- **Dateien verschwinden aus dem OneDrive-Arbeitsbaum, ohne Papierkorb
  (2026-07-29):** 42 getrackte Dateien unter `evaluations/` (u.a.
  `frozen_v1_oracle_labels.json`, alle `paired_gating_result_*.json`) plus zwei
  ungetrackte `.h5`-Caches waren mitten in einer Sitzung weg, rund 30 Minuten
  nachdem sie noch gelesen wurden; OneDrive lief mit hoher CPU (n=42+2 Dateien,
  ein Vorfall; Zahlen aus der Memory-Notiz, ungeprueft). Ein fehlender Pfad ist
  darum kein Beleg, dass nie etwas geschrieben wurde: erst
  `git status --short | grep '^ D'` und `git diff --cached --diff-filter=D`
  ansehen. **Wiederherstellen NUR je Datei** (`git checkout -- <datei>` fuer
  jede ` D`-Zeile), nie `git checkout -- evaluations/`: der
  Verzeichnis-Checkout verwarf am selben Tag uncommittete, legitime Aenderungen
  an `elo_history.csv` und `arena_trends.csv` (Vorfall: `archive/history.md`
  um Z.6370). Messungs-CSVs nach dem Schreiben zeitnah committen. Ungetrackte
  Artefakte (`models/`, `data/`) nach einem Verdacht gesondert pruefen; sie
  schuetzt nur das restic-Backup (`backup_restore.md`). Die
  ReparsePoint-Pruefung vor `git worktree remove` ist unter Files-On-Demand
  verfaelscht: auf nicht leeres `Target` filtern.
- **FLOP-Rechnungen ueberschaetzen tract-Wanduhr-Gewinne** (2026-08-02). Zwei
  Umbau-Ideen fuer die 2D-Inferenz (Netz `v19_2d_best` gegen `v18_best`, 400
  Sims) wurden vor dem Bau als Minuten-Prototyp gemessen; alle Zahlen aus der
  Memory-Notiz, in dieser Sitzung nicht nachgemessen (der dort genannte Commit
  ist im Repo nicht auffindbar). (a) `eval_batch(N)` plus `BATCH_ROOT_EXPANSION`:
  bitgleich korrekt, Kostenverhaeltnis 1,01, weil nur rund 16 von rund 600
  Netz-Aufrufen je Zug (Gumbel-Top-M-Erstexpansion) buendelbar sind;
  Tiefenbesuche haengen kausal am Vorgaenger. Schalter bleibt aus. (b)
  Statik-Kanal-Faltung (Kanaele 32-75 je Partie konstant, Conv1 linear
  zerlegbar): Prototyp Faktor 0,726 statt gerechnet 0,645, Ende-zu-Ende 1,8x auf
  rund 1,58x (rund 14 % Self-Play-Durchsatz) bei 3-5 Tagen Umbau; NICHT gebaut.
  **Regel:** FLOP-/Theorie-Rechnungen ueberschaetzen tract-Gewinne systematisch
  (im2col-Packing, Cache); vor jedem Umbau Prototyp messen (n: 2 Prototypen,
  Grundmenge Netz-Aufrufe je Zug, Einheit Wanduhrfaktor).
- **Ein Knopf, der die EINGABEN aendert, gehoert in BEIDE Cache-Schluessel**
  (2026-09-14, v29). `file_cache_key.per_file_cache_key` (Block je Korpusdatei)
  UND `corpus_dataset.window_cache_key` (Fenster; daraus Trainings-Monolith UND
  Validierungs-Cache). `MOSAIC_SPECIAL_PLANES_OFF` stand nur im Block-Schluessel:
  b02 (an) und b03 (aus) trafen denselben Fenster-Schluessel, der Val-Cache wurde
  STILL wiederverwendet. b03 trainierte MIT den Kanaelen 77/78 und validierte
  OHNE sie (Planes im Cache exakt 0,0000); sein Brier lag 0,0018 schlechter und
  wurde als Armunterschied gelesen (n=1 Lauf, Einheit Brier der Val-Menge;
  Zahlen aus `PREREG_v29_window.md`, nicht neu gelesen). Kein Absturz, kein roter
  Test. Regel: eine Komponente im Fenster-Schluessel nur ANHAENGEN, wenn der
  Knopf aktiv ist (Muster "+carriers:"), dann bleibt der Default-Schluessel
  bitgleich (gegen `git show HEAD:...` rechnen). Gegenprobe fuer Bestand:
  Kanaele direkt im .h5 nachmessen (`planes_packed`), nicht aus Zeitstempeln
  schliessen. Verwandt: der naechste Eintrag (env-gekoppelt statt Parameter).
- **Ein Cache-Knopf als Parameter mit Sachwert-Default: der Default IST der
  Schluessel eines fremden Datensatzes** (2026-09-16, 1,15 GB ueberschrieben).

  `corpus_dataset.window_cache_key` hatte fuer `moon_target_source` den Default
  `"label"`. Von den SIEBEN Aufrufern der Funktion reichten ihn **fuenf** nicht
  durch, darunter `tools/window_train_split.py` und
  `tools/build_cache_incremental.py`. Der Arm `v29-b04` (`played`) errechnete
  dadurch den Fenster-Schluessel des Arms `v29-b03` (`label`) und hat dessen
  Monolithen ueberschrieben. Nichts hat gewarnt; aufgefallen ist es einem
  Menschen an der Dateigroesse.

  **Warum die drei Alt-Knoepfe das Problem nie hatten:**
  `MOSAIC_CARRIER_MANIFEST`, `MOSAIC_SPECIAL_PLANES_OFF` und
  `MOSAIC_DATA_EXCLUDE` liest die Schluesselfunktion SELBST aus der Umgebung.
  Das ist eine Holschuld an einer Stelle. Ein Parameter ist eine Bringschuld an
  sieben Stellen -- und eine davon vergisst es.

  **Regel fuer jeden neuen datenwirksamen Knopf:** entweder gar kein Parameter
  (die Funktion liest die Umgebung), oder Parameter mit Default `None` =
  "frag die Umgebung". Ein Sachwert als Default ist der Vorfall oben.
  Festgenagelt in `tools/tests/test_cache_key_knobs_are_env_coupled.py`; die
  drei Altfaelle stehen dort mit Begruendung, die Liste darf nur schrumpfen.

  **Zweiter Schutz, unabhaengig davon:** `build_cache_parallel.merge` bricht ab,
  wenn die Zieldatei einen ANDEREN eingepraegten Schluessel traegt als den, den
  dieser Lauf aufpraegen wuerde, und nennt Besitzer und Umgebung der Datei
  (`tools/tests/test_cache_overwrite_guard.py`). Geprueft wird gegen den
  eingepraegten Schluessel, nicht gegen den Dateinamen -- der Name kann aus
  harmlosen Gruenden abweichen, das Attribut ist die Selbstauskunft der Datei.

  **Was den Datensatz gerettet hat:** der am 2026-09-15 eingefuehrte
  Umgebungs-Fingerabdruck (`mosaic_env_fingerprint`). Nur weil im Cache
  `MOSAIC_MOON_TARGET_SOURCE=played` stand, war am naechsten Tag entscheidbar,
  WELCHER der beiden Datensaetze in der Datei lag -- ohne ihn haette man beide
  neu bauen muessen.

  **Und die unangenehme Beobachtung am Rande:** der Schluessel liess sich von
  aussen nicht nachrechnen. Ein Nachbau ueber `window_cache_key` mit derselben
  Dateiliste und denselben Knoepfen ergab zwei WEITERE Werte
  (`e4c2a9df4754` / `9f2f1e01004c`), nicht die beiden echten. Solange das so
  ist, kann niemand einen Cache-Namen pruefen, ohne den Bau zu wiederholen.
  Offen, Wiedervorlage beim naechsten Anfassen des Schluessels.

  **Dritte Variante derselben Familie, 2026-09-17: nicht ein vergessener Knopf,
  sondern eine geaenderte FORMEL hinter einer gespeicherten Groesse.** Der
  A2-Phantom-Fix vom 2026-09-12 hat `provocation::remaining_colors` geaendert;
  davon haengen `cell_reachable_mask` (Planes-Kanal 76) und `col_f_max` ab, die
  in den Records STEHEN. Der Python-Zwilling liest sie, `features.rs` rechnet sie
  neu -- also entscheidet `MOSAIC_FEATURES_FROM_RUST` ueber den Inhalt der
  gecachten Merkmale, und er stand in keinem Schluessel (Begruendung "beide Bauer
  sind bit-identisch", auf Alt-Records seit dem 2026-09-12 hinfaellig). Weil
  Bloecke MEMOISIERT werden, erbt ein Arm die Semantik dessen, der den Block
  zuerst gebaut hat. Behoben auf Nutzer-Entscheid: beide Schluessel tragen seit
  dem 2026-09-17 `+featfmt_<config.FEATURE_FORMULA_VERSION>` und
  `+featsrc_rust`/`+featsrc_record`
  (`tools/tests/test_cache_key_feature_formula_version.py`,
  `PREREG_rust_data_layer.md` par.9b; seit dem Rueckbau 2026-12-28 gibt es nur
  noch den Rust-Bauer und `+featsrc_rust`). **Die Lehre ueber den Einzelfall hinaus:**
  ein Knopf im Schluessel reicht nicht, wenn sich die FORMEL unter einem
  gespeicherten Feld bewegen kann -- wer eine solche Formel anfasst, zieht die
  Formelversion hoch, sonst adressieren zwei Semantiken denselben Namen.

- **Der Fenster-Cache-Schluessel haengt an der PFADFORM der Dateiliste, nicht
  nur am Datensatz** (gemessen 2026-09-16). Das ist die Wurzel der
  Cache-Verwirrung, nicht der einzelne vergessene Knopf.

  Dieselben 2800 Dateien, dieselben Knoepfe, dieselbe Umgebung -- und
  `window_cache_key` liefert DREI verschiedene Schluessel, je nachdem, wie die
  Eintraege der Liste geschrieben sind:

  | Form der Eintraege | Schluessel |
  | --- | --- |
  | `selfplay_x.pkl` (Basename) | `9f2f1e01004c` |
  | `data/selfplay_x.pkl` | `4a038a9eecbf` |
  | `D:\...\data\selfplay_x.pkl` (absolut) | `be157f1118c0` |

  **Folgen, alle am 2026-09-16 eingetreten:**

  * `train.py` und `window_train_split.py` rechnen mit ABSOLUTEN Pfaden, also
    haengt der Schluessel jedes Monolithen am Installationsort des Projekts.
    Wer das Projekt verschiebt, entwertet damit jeden Cache.
  * `build_cache_incremental.py` rechnet mit einer anderen Listenform und
    schreibt deshalb einen Monolithen, dessen eingepraegter Schluessel nicht
    zu seinem Dateinamen passt: das Bau-Artefakt
    `evaluations/artifacts/cache_build_incremental.json` fuehrt `merge_out`
    `.cache_fd13f54061cd.h5` und gleichzeitig `cache_key` `4dd9f020b232`.
  * EIN Datensatz trug dadurch nacheinander VIER Namen
    (`fd13f54061cd`, `4dd9f020b232`, `9f2f1e01004c`, `be157f1118c0`).
  * `train.py` fand seinen eigenen, kurz zuvor gebauten Monolithen nicht und
    baute ihn EINFAEDIG neu -- drei Stunden, ein Kern, GPU im Leerlauf, kein
    Modell. Genau so sah der gescheiterte b04-Lauf aus.
  * Ein zweiter Fall liegt seit dem 2026-09-14 im Baum:
    `.cache_35c6bd2b9bd2.h5` traegt intern `41bfd55372ea`. Das Problem ist
    also aelter als der Vorfall, der es sichtbar gemacht hat.

  **Diagnose in einem Griff:** `python tools/cache_doctor.py` zeigt je Cache,
  ob Dateiname und eingepraegter Schluessel uebereinstimmen, wem er gehoert und
  was verwaist ist.

  **NOCH NICHT REPARIERT.** Die naheliegende Behebung ist, die Dateiliste im
  Schluessel auf Basenames zu NORMALISIEREN (der Datensatz ist durch seine
  Dateinamen bestimmt, nicht durch seinen Ablageort). Das entwertet allerdings
  JEDEN vorhandenen Monolithen auf einen Schlag -- die Umstellung gehoert
  deshalb an einen Generationswechsel und ist ein Nutzer-Entscheid. Bis dahin
  gilt: wer einen Cache von Hand adressiert, nimmt `--cache-file` und laesst
  `verify_cache_file` pruefen, statt sich auf den Dateinamen zu verlassen.
  Seit dem 2026-09-16 prueft auch der NAMENSPFAD (Cache ueber den errechneten
  Schluessel gefunden, `corpus_dataset.py` vor dem Ladeblock) den eingepraegten
  Schluessel und bricht bei Abweichung hart ab, statt dem Dateinamen zu glauben
  (`tools/tests/test_name_path_cache_key_guard.py`) -- die Pfadform-Reparatur
  selbst bleibt damit unberuehrt und offen.

  **Zweiter Vorfall derselben Familie, 2026-09-17 01:19 (Arm v29-b06):** `window_train_split.py`
  rechnete fd13f54061cd (absolute Pfade), `build_cache_incremental.py --merge-out` stempelte in
  DIESELBE Datei 4dd9f020b232 (Form `data/x.pkl`, `os.path.join(data_dir, basename)`), und der
  `--cache-file`-Waechter in `train.py` lehnte den frisch gebauten Monolithen ab -- korrekt, die
  Selbstauskunft passte nicht zum Verbraucher. Ohne den Waechter haette der Lauf still geladen.
  **Behoben an der Quelle:** beide Zusammenfueger (`build_cache_incremental.py`,
  `build_cache_parallel.py`) rechnen den Stempel seit dem 2026-09-17 aus ABSOLUTEN Pfaden, also in
  der Form von `train.py` (`glob(str(DATA_DIR / "*.pkl"))`) und `window_train_split.py`; beide
rechnen den Stempel seither durch EINE gemeinsame Funktion
(`build_cache_parallel.window_key_for_entries`), und dass Stempel und Verbraucher-Schluessel
uebereinstimmen, ist festgenagelt in `tools/tests/test_cache_key_path_form.py` (dort auch die
drei Pfadformen als drei verschiedene Schluessel, und der Rest-Zacken: `abspath` loest Basenames
gegen das ARBEITSVERZEICHNIS auf, nicht gegen `data_dir`). Die
  Normalisierung auf Basenames (die eigentliche Reparatur, entwertet alle Monolithen) bleibt
  offen und Nutzer-Entscheid. Die falsch gestempelte Datei `data/.cache_fd13f54061cd.h5`
  (1,15 GB, Stempel 4dd9f020b232) liegt zur Loeschung; der Ersatz heisst
  `data/.cache_fd13f54061cd_b06.h5`.

  **Behoben 2026-12-03 (Nutzer-Entscheid, Anlass zweite Maschine):** `window_cache_key` nimmt nur noch
  die DATEINAMEN der Liste (Reihenfolge der Liste bleibt), derselbe Monolith heisst damit auf jeder
  Maschine gleich. Bestands-Caches werden nicht neu gebaut, sondern mit
  `tools/migrate_cache_key_to_names.py` umgepraegt: das Werkzeug rechnet den ALTEN Schluessel aus
  Liste und Umgebung nach (`_legacy_full_paths=True`), praegt nur bei Uebereinstimmung den neuen auf
  und benennt die Datei um. Caches ohne bekannte Liste sind unter dem neuen Schluessel nicht mehr
  adressierbar (Kandidaten fuer `tools/cache_inventory.py --orphans`).

## Modell-Lader: Policy-Breite aus dem Checkpoint, nicht aus config (2026-09-18)

Nach dem Kontraktwechsel NUM_ACTIONS 406 -> 414 (Weg A + R3) scheiterte `tools/platt_fit.py` am
Champion-Checkpoint b09 mit `size mismatch for policy_head.2.weight` (406 gegen 414):
`neural_net.build_model_from_checkpoint` baute den Kopf mit `config.NUM_ACTIONS`. Seither wird die Breite
aus dem Checkpoint abgeleitet (Standard `num_actions=None`), wie schon Eingangsbreite und Kanalzahl; die
Engine liest sie ohnehin aus dem ONNX. Werkzeuge, die `num_actions=NUM_ACTIONS` EXPLIZIT uebergeben
(`tools/offline_diagnosis.py`, `tools/oracle_metrics.py`, `tools/probes/*_gate.py`), laden Alt-Checkpoints
weiterhin nicht -- dort den Parameter weglassen, sobald sie gebraucht werden.

Zweiter Nachzuegler derselben Stunde: der Python-Zwilling liefert nach INPUT_SIZE 888 einen 888er-Vektor, ein
884er-Netz (b09) rechnete damit `1x888 and 884x512`. Die Engine schneidet den Flachteil auf die MODELL-Breite
(`net.rs::split_planes_flat_batch_src`), Python tat es nicht. Seither schneiden `Mosaic2DNet.forward` und
`MosaicNet.forward` zu breite Eingaben auf `input_size` -- die additive Eingabe-Regel gilt damit in beiden
Welten. Regel daraus: **nach jedem INPUT_SIZE- oder NUM_ACTIONS-Wechsel die Python-Werkzeuge einmal am
Alt-Champion laufen lassen** (`platt_fit.py` ist der billigste Test, 12 s), bevor eine Kette sie braucht.

## Self-Play-Records sind gzip-komprimiert: `pickle.load` auf der Datei liefert `invalid load key, ''` (2026-09-18)

Zweimal am selben Tag: die Abnahme-Kette (`night_v30_wheel_acceptance.sh` Stufe 7) und die Erzeugungskette
(`night_v30_generate.sh`, `first_record_check`) oeffneten `data/selfplay_*.pkl` mit `open(...,'rb')` und
`pickle.load` -- beide brachen mit dem gzip-Magic 0x1f ab; die Erzeugungskette haette daraufhin das Self-Play
GETOETET (Wrapper rechtzeitig beendet, Self-Play lief verwaist weiter). Regel: Records IMMER mit `gzip.open`
lesen (Muster in `tools/cache_inventory.py`, `engine/py/corpus_dataset.py`), und eine Pruefung, die einen
laufenden Erzeuger stoppen darf, vorher an einer echten Datei trocken fahren -- ein Werkzeugfehler darf
nie wie ein Befund wirken.

## Gating-Artefakt: die Felder in `blocks[]` sind KUMULATIV, nicht je Block (2026-09-19)

`tools/paired_gating.py` schreibt je Block einen Eintrag mit `a_wins_total`, `b_wins_total` und
`done_pairs` -- diese Zahlen sind der Stand SEIT LAUFBEGINN, nicht das Ergebnis des einzelnen
Blocks. Der letzte Eintrag traegt deshalb exakt die Gesamtzahlen des Artefakts.

**Der Fehler, wenn man es uebersieht:** wer `a_wins_total - b_wins_total` je Eintrag als
Blockdifferenz nimmt, mittelt lauter Zwischenstaende und bekommt eine Zahl, die dem Gesamtstand
widersprechen kann. Am 2026-09-19 ergab das fuer Tor 1 von `v30-b01` eine mittlere Siegdifferenz
von **-0,600 je Block (z = -0,614)**, waehrend der Lauf mit **203:197 fuer A** endete. Richtig
differenziert sind es **+0,150 (z = +0,279)** -- dasselbe H0, aber mit umgekehrtem Vorzeichen.

**Handgriff:** vor dem Mitteln differenzieren und mit einer Summenprobe absichern.

```python
pa = [b["a_wins_total"] for b in d["blocks"]]
da = [pa[0]] + [pa[i] - pa[i-1] for i in range(1, len(pa))]
assert sum(da) == d["a_wins_total"]
```

Die Block-Ebene bleibt die richtige Auswertungsebene (`feedback_arena_block_correlation`: der
Seed faellt je Block, die Partien innerhalb eines Blocks sind korreliert) -- sie muss nur aus den
kumulativen Feldern erst hergestellt werden.

## Kontraktwechsel: die Ladebreite reparieren reicht nicht, die ZIELE haengen auch an `config` (2026-09-19)

Nachtrag zum Eintrag vom 2026-09-18. Nach dem Wechsel NUM_ACTIONS 406 -> 414 wurde in sechs
Werkzeugen der feste `num_actions=NUM_ACTIONS` aus `build_model_from_checkpoint` entfernt
(`tools/offline_diagnosis.py`, `tools/oracle_metrics.py`, `tools/probes/policy_teacher_fidelity_probe.py`,
`floor_action_aversion_gate.py`, `long_row_prior_gate.py`, `saturating_score_utility_gate.py`);
die Breite kommt jetzt aus dem Checkpoint.

**Das behebt das LADEN, nicht die Auswertbarkeit.** Die Ziel- und Maskenarrays derselben
Werkzeuge werden weiterhin mit `np.zeros(NUM_ACTIONS)` gebaut (`offline_diagnosis.py` Z.186/194/
270/278, `oracle_metrics.py` Z.335, `policy_teacher_fidelity_probe.py` Z.485) -- und das ist
richtig so, weil die Ziele aus den RECORDS kommen und der v30-Korpus 414 Aktionen kodiert. Ein
406er-Netz laedt danach zwar, liefert aber Logits, die nicht zur Zielbreite passen.

**Folge fuer die Netz-Gesundheit:** der Vergleichspartner auf einem 414er-Korpus ist NICHT der
Champion `v29-b09` (884/406), sondern `v29-b11` (`models/alphazero_v29-b11.pth`, 888/414) -- der
auf den neuen Kontrakt gepolsterte b09 ohne Trainingsschritt. Genau dafuer gibt es ihn. Wer
`PREREG_v30_window.md` par.3 Punkt 7 liest ("gegen `v29-b09`"), muss das mitlesen.

## Einen gestarteten Messlauf ANSEHEN, nicht nur auf seine Fertigmeldung warten (2026-09-19)

Am 2026-09-19 liefen die Promotions-Kanten von `v30-b02`. Der Koordinator hat den Anlauf geprueft
(erste acht Zeilen), danach bis zur Fertigmeldung nicht mehr hingesehen -- und in diesem Fenster
zweimal `cargo build --release` gefahren. Ergebnis: **vier `panicked at ... failed to allocate`**
in den Worker-Threads der Kante. Gemeldet hat es der NUTZER, nicht die Sitzung.

**Zwei Fehler, die zusammengehoeren:**

1. **Der Build waehrend der Messung.** Die Exklusivitaets-Regel (CLAUDE.md) nennt Builds
   ausdruecklich als Last. Vor einem Commit hatte der Koordinator die Prozessliste geprueft, vor
   dem Build nicht -- weil der Einbau als "Textarbeit" eingeordnet war und das Kompilat als
   Nebensache mitlief. **Ein `cargo build` ist nie Nebensache.**
2. **Das Nicht-Hinsehen.** Eine Hintergrundaufgabe meldet sich erst am ENDE. Wer nur darauf
   wartet, erfaehrt von einem Absturz in Minute drei erst nach vierzig Minuten -- oder gar nicht,
   wenn der Lauf trotzdem mit Exit 0 endet.

**Handgriff, verbindlich:**

* **Vor JEDEM `cargo`, `maturin`, `pip install` oder Sonden-Start:** Prozessliste pruefen, nicht
  nur vor Commits.
* **Bei laufender Messung mindestens einmal je Etappe in die Ausgabe sehen**, insbesondere nach
  dem Start eigener Last. Ein `grep -ciE "panic|error|warn|abbruch"` ueber die Aufgabendatei
  kostet einen Werkzeugaufruf.
* **Ein Absturz in einem Worker macht den Lauf nicht automatisch rot, aber verdaechtig:** danach
  zaehlen, ob das Artefakt die volle Partienzahl traegt. Fehlt eine, wird wiederholt -- ein
  wiederholter Lauf ist billiger als ein stiller Messfehler (CLAUDE.md).

## `self_play.py` UEBERSCHREIBT die Knopf-Umgebung aus seinen CLI-Defaults (2026-09-19)

Die v31-Erzeugung lief 32 Minuten und 45 Dateien weit, bevor auffiel, dass die
Rueckgabe-Streuung nichts tat: **0 von 120 Partien** mit gestreuter Reihenfolge, erwartet
waren rund 15 Prozent.

**Ursache:** die Kette exportierte `MOSAIC_RETURN_ORDER_RANDOM_P=0.81`, aber `self_play.py`
setzt dieselbe Variable in Z.236-240 aus seinem eigenen CLI-Wert NEU -- und dessen Default
ist `0.0` (Z.1031-1032). Dasselbe gilt fuer `MOSAIC_START_SLOT_RANDOM_P` und
`MOSAIC_EXCURSION_PROFILE` direkt daneben. Der Export wird stillschweigend ueberschrieben;
es gibt keine Warnung.

**Warum die Vorpruefung der Kette das nicht fing:** sie rief
`mosaic_rust.engine_config_json()` in einem EIGENEN Python-Prozess auf, ohne `self_play.py`.
Dort stand der exportierte Wert noch, die Abfrage meldete brav `return_order_random_p 0.81`
-- und der eigentliche Lauf fuhr mit 0.0. **Eine Knopf-Abfrage ausserhalb des Laufs
beweist nichts ueber den Lauf.**

**Regel:** Knoepfe, die `self_play.py` als CLI-Flag kennt, gehoeren als FLAG in den Aufruf,
nicht als `export`. Wer unsicher ist, ob ein Knopf ein Flag hat:
`grep -n "os.environ\[\"MOSAIC_" self_play.py` zeigt jede Stelle, an der das Skript die
Umgebung selbst setzt.

**Und die Gegenprobe, die den Fund abschliesst:** mit `--return-order-random-p 1.0` greift
die Streuung in 4 von 20 Partien (20 Prozent), passend zur gemessenen Obergrenze von 17,75
Prozent. Die 45 Dateien des Fehlanlaufs liegen unter
`data/_verworfen_v31_ohne_streuung/` -- nicht geloescht, weil sie denselben Namensstamm
tragen wie die Neuerzeugung und den Korpus sonst still verunreinigt haetten.

## Welches Netz gatet eine Kette? `_brierbest` gibt es nicht immer (2026-10-02)

`train.py` schreibt `_brierbest` nur, wenn die Brier-beste Epoche weder die letzte noch `best_epoch`
(val_combined) ist. Faellt sie mit `best_epoch` zusammen, ist `_best` das Brier-beste Netz, faellt sie auf
die letzte Epoche, der finale Stand. Bei `v34-b02` (E2) lag das Brier-Minimum in Epoche 1 = `best_epoch`;
eine Kette, die nach `_brierbest.onnx` sucht und sonst das finale Netz nimmt, haette Epoche 12 gegatet
(Code-Review 2, Befund 1). **Handgriff:** das Netz nie aus dem Dateinamen raten, sondern
`python tools/brier_best_checkpoint.py <name> --ext onnx` (liest `epoch_history` aus dem Trainings-Manifest,
dieselbe Regel wie train.py, Exit 2 wenn die Datei fehlt).

## Wartescripte: kein geratener Dateiname, immer Deckel, Artefakte statt Prozesse zaehlen (2026-09-14)

Die Kette `night_v29_tor1_b01.sh` (seit dem Generationswechsel v29 -> v30 aus dem Baum
entfernt, Commit `c617e5f9`) wartete auf `models/alphazero_v29-b01_brierbest.onnx`, die nie
entsteht (Ursache im Abschnitt oben); kein Fehler, keine Ausgabe, von Arbeit nicht zu
unterscheiden. Der Name stand auch im registrierten Befehl (`PREREG_v29_window.md`, par.6
Punkt 7, Beleg: dort der Absatz "`alphazero_v29-b01_brierbest` EXISTIERT NICHT"): ein Name in
einer Prereg ist eine Annahme ueber die Zukunft.

- Vor dem Gating `ls models/alphazero_<arm>*.onnx` lesen; Wahl `_brierbest` vor finalem Modell.
  `_best` ist der val_combined-beste, NICHT der value-optimale (anderer Spieler).
- Jedes Wartescript bekommt Deckel/Abbruchbedingung und meldet, worauf es wartete.
- Prozessfilter `Get-CimInstance Win32_Process | Where-Object CommandLine -match '<muster>'`
  trifft den EIGENEN PowerShell-Aufruf mit; ein Monitor meldete so dauerhaft "Blockbau
  laeuft". Immer `-and $_.Name -notmatch 'pwsh|powershell'` anhaengen (die `[p]attern`-Maskierung
  hilft nur gegen grep). Zweite Bauform desselben Filterproblems (Wrapper-bash als Nutzlast):
  Eintrag "Eine Kette, die per Heredoc geschrieben UND im selben Befehl gestartet wird" oben.
- Robuster: erwartete Ergebnisdateien ZAEHLEN; ein Monitor, der Artefakte zaehlt, trifft sich
  nicht selbst.

## Ein Knopf an der ZUGWAHL der Erzeugung braucht einen Arm, der der Erzeugungs-Spieler selbst ist (2026-10-04)

**Fund:** der tau-Zweig der Self-Play-Zugwahl (`argmax_index`, self_play.rs:559, gebaut 2026-08-07 fuer
`MOSAIC_TAU_ARGMAX_FROM_MOVE`) nimmt bei Gleichstand der Besuche den ERSTEN Eintrag und dokumentierte das als
Vorteil ("stabil, reproduzierbar, kein RNG-Verbrauch"). Der Arena- und GUI-Pfad hatte seit dem Regelbuch-Audit
vom 2026-07-21 (Fund 2 B2) den Stichentscheid "Besuche, dann Q"; der tau-Zweig uebernahm ihn nicht. Seit die
Erzeugung am 2026-09-07/08 (v25) auf argmax ab Halbzug 1 wechselte, spielte jeder Generator mit diesem Fehler
(v25 bis v35-Schwarm). Gemessen (`PREREG_asymmetric_selfplay.md` par.5e2/5e3): Gleichstand auf der maximalen
Besuchszahl in 14,8 Prozent der Drafting-Entscheide (n = 2.833); dieselbe Suche mit Q-Stichentscheid gewinnt
gegen den Bestand 74,5 Prozent (Modus 1) bzw. 75,5 Prozent (Modus 2, n = 200 Partien je Modus), +16 bis +18
Punkte je Partie.

**Warum kein Tor es sah:** (1) symmetrischer Defekt, beide Seiten im Self-Play waehlen gleich; (2) Tor 1,
Promotion und Elo-Leiter messen auf dem Arena-Pfad, also einen Spieler, der in der Erzeugung nie spielte; (3) das
Policy-Ziel (completed-Q) war korrekt, nur Trajektorien und Wertziele waren betroffen, deshalb blieben alle
Offline-Metriken unauffaellig; (4) Gleichstand galt als Randfall, ist aber unter Gumbel mit Sequential Halving
die Regel, weil die Ueberlebenden der letzten Stufe gleiche Budgets bekommen; "erster Eintrag" heisst dort:
hoechstes Gumbel plus Logit, also entscheidet der Prior statt Q. Gefunden durch Zufall ueber die Konfundierung
des Stoerers B (par.5c1), der gegen das hoechste Q unter den Ueberlebenden mass und damit 77 bis 81 Prozent gewann.

**Regel:** wer einen Knopf baut oder aendert, der die GESPIELTE Aktion der Erzeugung bestimmt (Stichentscheid,
Temperatur, argmax-Umschaltpunkt, Abweichung), misst ihn in der Anordnung von par.5e1: asymmetrisches Self-Play,
eine Seite je Partie mit dem Knopf, die andere mit dem Bestand, Erzeugungs-Rezept, Siegquote der Knopf-Seite
gegen 0,50 mit Block-CI. Eine gepaarte Arena taugt dafuer NICHT, sie laeuft ueber `net_arena_choose_action`
(self_play.rs:4975) und nie durch die Erzeugungs-Zugwahl. Und: ein Zweig, der einen bestehenden Zweig
"deterministisch nachbaut", kopiert dessen Stichentscheid mit, oder begruendet, warum nicht.

## `MOSAIC_DATA_EXCLUDE` ist EIN Regex, keine Kommaliste; und ohne Traeger-Manifest traegt JEDE Datei Policy (2026-10-04)

**Fund 1:** alle drei Leser wenden den Wert per `re.search` auf den Basename an (`engine/py/corpus_dataset.py:521`,
`train.py:1391`, `tools/build_cache_incremental.py:164`). Die v34-Kette (`tools/night_v34_chain.sh:42`) setzte
`'selfplay_v29-b11-probe_,selfplay_depth,selfplay_s4states,selfplay_tor2a'`; als Regex ist das ein Literal MIT
Kommas und trifft keinen Dateinamen (Python-Probe: `re.search(<v34-Wert>, 'selfplay_depth_x.pkl')` ist `None`).
Der Ausschluss war in v34 wirkungslos; folgenlos nur, weil `--file-list` das Fenster definiert und die
Protokollzeile "0 von N Dateien ausgeschlossen" niemand als Befund las. **Regel:** Praefixe mit `|` trennen
(`'a|b|c'`), und die Zeile "X von N ausgeschlossen" gegen die Erwartung pruefen; "0 von N" bei gesetztem Knopf und
vorhandenen Sonden-Dateien ist ein Fehler, kein Erfolg. v35 setzt die Alternation (`tools/night_v35_chain.sh`).

**Fund 2:** `corpus_dataset._is_policy_carrier` (`corpus_dataset.py:126-158`) gibt bei `carrier_set is None`, also
ohne gefundenes Manifest, fuer JEDE Datei True. "Ohne Traeger-Manifest trainieren" heisst darum nicht "keine
Alt-Traeger", sondern "alles traegt Policy", auch Weg-C- und Ausflug-Klassen, die seit v23 nie Policy trugen
(v34-Manifest: `v33-b01-value-*` 0 Traeger). Die Uebergabe vom 2026-10-04 sagte "ohne Traeger-Manifest", gemeint
war "ohne Alt-Generationen"; gebaut wurde ein Manifest mit genau den Sockel-Klassen (`PREREG_v35_window.md` par.11).
**Regel:** jede Trainingskette benennt ihre Traeger ausdruecklich (Manifest mit Soll-Zahlen und Abbruch bei
Abweichung), und der Diff des Trainings-Manifests liest `policy_carriers.traeger_dateien_je_praefix`, nicht nur
`cli_args`. Siehe auch die Memory-Regel "Traeger-Status pruefen" (2026-08-16, Ownership-Korpus komplett maskiert).

## Neue train.py-Flags brauchen LITERALE Defaults: der Parser wird im Test per exec nachgebaut (2026-10-06)

`tools/tests/source_parser.py` (`parser_from_main_block`) schneidet den argparse-Block aus `train.py` aus und fuehrt ihn
per `exec` in einem engen Namensraum aus: nur `argparse`, die Modul-Konstanten von train.py selbst und die vom Test
uebergebenen `extra_names`. Ein `choices=` oder `default=`, das einen IMPORTIERTEN Namen traegt (hier
`WEIGHT_AVERAGE_MODES`, `DEFAULT_WEIGHT_AVERAGE_DECAY` aus `weight_average.py`), ist dort ein NameError, und sieben
Tests in `test_train_recipe.py` und `test_margin_thresholds.py` fallen auf einmal. Dazu liest
`test_train_signature_defaults` die Defaults der `train()`-Signatur per `ast.literal_eval`; ein Name statt eines
Literals bricht auch ihn.

Handgriff: Parser- und Signatur-Defaults als Literale schreiben (`("none", "ema", "swa")`, `0.75`, `2`) und die
Modulkonstanten per `assert` daneben festnageln (train.py, direkt unter dem Import), damit beides nicht auseinanderlaeuft.
Und: die Suite laeuft mit `python -X utf8 -u -m unittest discover -s tools/tests -p "test_*.py"` (kein pytest installiert),
513 Tests in rund 15 s; ein neuer atomarer Checkpoint (`_avg`) muss im Zaehltest `test_result_checkpoints_are_written_atomically`
nachgezogen werden.

## `python` zeigt auf den Store-Stub, Push bricht mit "no Python 3.x interpreter found" (2026-10-09)

Symptom: `python` im Terminal meldet "Python wurde nicht gefunden; ... aus dem Microsoft Store
installieren", der pre-push-Hook bricht in `cargo test --release` mit `error: no Python 3.x
interpreter found` ab (pyo3 sucht `python`/`python3` ueber PATH), waehrend `py -0` und
`pymanager list` die installierte 3.14 normal zeigen.

Ursache (AppX-Ereignisprotokoll 18:46:52): der Microsoft Store hat den Python Install Manager
(`PythonSoftwareFoundation.PythonManager`) auf 26.4 aktualisiert und neu registriert. Zwei Pakete
deklarieren den App-Ausfuehrungsalias `python.exe`/`python3.exe`: der Install Manager UND der
App Installer (`Microsoft.DesktopAppInstaller`, winget). Nach der Neuregistrierung gehoerte der Alias
dem App Installer, dessen Stub nur auf den Store verweist. `py install --refresh` registriert die
Manager-Aliase neu, gewinnt den Konflikt aber nicht; den entscheidet die Windows-Einstellung
"Apps > Erweiterte App-Einstellungen > App-Ausfuehrungsaliase" (die Eintraege des App Installers fuer
python.exe/python3.exe abschalten, die des Python Install Managers anlassen). Alternativ
`MOSAIC_PYTHON_DIR` per `setx` auf das Verzeichnis mit `python3*.dll` setzen.

Der Hook (`tools/hooks/pre-push`) ist seitdem gehaertet: findet `python` kein Verzeichnis, fragt er
`py`, und er setzt `PYO3_PYTHON` auf die Exe, damit pyo3 nicht ueber den Alias stolpert. Fuer
Sitzungen in diesem Harness gilt bis zur Einstellung: den Interpreter mit vollem Pfad oder mit
vorangestelltem Verzeichnis im PATH aufrufen.

## h5py 3.16 / HDF5 2.0: lzf-Datei schliessen = Stack-Overflow, Prozess stirbt mit Exit 127 (2026-11-21)

**Symptom:** der pre-commit-Hook meldet "Python-Tests (tools/tests) rot", ohne einen
fehlgeschlagenen Test zu nennen. `unittest -v` endet mitten in
`test_cache_overwrite_guard.test_no_window_key_means_no_guard`, Exit 127, kein Traceback.
Mit `python -X faulthandler`: `Windows fatal exception: stack overflow` in
`h5py/_hl/files.py` `close`.

**Ursache (geprueft):** die Umgebung, nicht der Code. h5py 3.16.0 mit HDF5 2.0.0 auf Python
3.14.5 (Windows) stuerzt beim Schliessen jeder Datei ab, die einen lzf-komprimierten
Datensatz traegt. Minimal-Nachbau ohne Repo-Code: unkomprimiert und gzip laufen, lzf stirbt.
Damit waere auch jeder Cache-Bau fuers Training abgestuerzt, nicht nur der Test.

**Behoben:** alle Cache-Schreibstellen nehmen `corpus_dataset.CACHE_COMPRESSION` (gzip,
Stufe 1) statt `compression='lzf'`, auch `tools/build_cache_parallel.merge`. Der Filter
aendert nur die Ablage, nicht den gelesenen Inhalt. Ob h5py 3.16 alte lzf-Caches noch
LESEN kann, ist nicht geprueft (kein lzf-Cache im Baum). Wer einen findet und er stuerzt
beim Lesen ab: neu bauen, nicht h5py raten.

**Handgriff:** ein Testlauf, der ohne Traceback mit Exit 127 endet, ist ein nativer
Absturz. Erst `-X faulthandler`, dann raten.

## Ein neues Record-Feld muss VOR der Erzeugung im Wheel sein (2026-09-13)

Ein Encoder-Merkmal, das aus einem NEUEN Record-Feld liest, ist nur so gut wie der Korpus. Das
Feld muss im installierten Wheel stecken, BEVOR die Erzeugung startet; ein Wheel-Wechsel
waehrend der Erzeugung ist ausgeschlossen. Vorfall: P.12 (`PREREG_stack_top_feature.md`
par.17): `dome_pool_view.blocks[].designs` wurde bei laufender v29-Erzeugung nachgetragen; im
Sicht-Arm v29-b03 stehen 18 der 39 Werte des Abschnitts 16 konstant auf 0 (gelesen in
`PREREG_stack_top_feature.md`, Absatz "BEFUND, zeitkritisch"; Grundmenge: Werte des
Abschnitts 16, Einheit Encoder-Spalten), Wirkung erst ab v30. Die Prereg hatte die Falle fuer
`tiled_max_row` vorhergesehen, fuer P.12 nicht.

Handgriffe:

1. Vor jedem Encoder-Bau je Merkmal die QUELLE im Korpus nachzaehlen (einen Record oeffnen,
   Feld suchen), nicht in der Prereg nachlesen.
2. Record-Felder buendeln und frueh ins selbe Wheel, additiv, "Feld fehlt = Merkmal aus".
3. Ein neues Record-Feld bricht IMMER die Netz-Paritaets-Fixture (`net_parity_champion.txt`
   hasht FNV-1a ueber die Record-JSONs, nicht ueber die Netz-Eingaben; `net.rs::build_inputs`
   kuerzt den Flachblock auf Modellbreite; Praezedenz im Kopf von
   `engine/tests/fixtures/feature_contract_v1.txt`, Eintrag 2026-09-11, aus der Memory-Notiz,
   nicht neu gelesen). Das Tor "Fixture unveraendert" ist auf die EINGABEN gemuenzt und am
   Beleg zu entscheiden.
4. Gegenprobe: eine reine Encoder-Aenderung (Normierung) laesst den Hash unveraendert
   (`3c02ed8c7c55c603` vor und nach der P.11-Korrektur, gelesen in
   `PREREG_stack_top_feature.md`, Absatz "DRITTER Beleg").

Verwandt: `working_rules.md`, "Knopf-A/B nur, wenn das Netz gelernt haben KANN, worauf der Knopf
wirkt" (dieselbe Struktur, dort als KNOPF statt als Record-Feld).

**Abnahme auf dem Pfad, fuer den der Umbau gebaut wurde** (2026-08-25, Variante `v2huelle`,
`PREREG_bootstrap_horizon.md` par.9g): eine Abnahme laeuft auf der Self-Play-Aufzeichnung, nicht
auf dem bequemsten Pfad (Arena); sonst bleibt der Verbraucher ungeprueft (der Lehrer kam in der
Erzeugung nie an, volle Spalten in beiden Armen identisch).

## Herkunft der CLAUDE.md-Regeln (ausgelagert aus CLAUDE.md am 2026-12-13)

Die Regeln stehen in `../CLAUDE.md`; hier steht, was sie ausgeloest hat. Abschnittsnamen wie
dort.

### REGEL 0: Geprüft oder markiert

- Entstanden 2026-08-11 nach sieben Flüchtigkeitsfehlern an einem Tag, die jeweils ein einziger
  Grep verhindert hätte; einer davon hätte zu einer "Reparatur" am Elo-Anker geführt.
- Zusatz 2 (2026-09-07), die drei Fehler eines Tages, die durch die Lücke "Prüfstelle sagt WO,
  nicht WORÜBER" gingen:
  - die Aktionszahl über Drafting UND Tiling gemessen, während der Knopf nur im Drafting wirkt:
    Median 4 statt 10, und die Anker einer gebauten Kurve standen darauf;
  - die Ausflugslänge je Spieler gezählt, während `move_number` beide Spieler zählt: Faktor 2
    in einer Design-Aussage;
  - eine Konstante auf einer Reihe verankert, von der ein vorregistrierter Punkt noch fehlte,
    und das im selben Absatz sogar geschrieben.

### Prereg-Statuskopf und Index

- 2026-08-23: ein Audit fand vier Preregs, deren Koepfe noch "OFFEN / nichts gebaut" sagten,
  waehrend der Dateikoerper laengst das registrierte Ergebnis trug.
- 2026-08-25: eine Datei fiel still aus dem Index, nach einer Nacht, in der bei jedem neuen
  Ergebnis hinten angehaengt wurde (Zeile 1 mit 4229 Zeichen, ueber `HEADER_SEARCH_LIMIT`).
- 2026-08-28 ("kurz und knackig"): der Index war mit Koepfen bis 3.892 Zeichen praktisch
  unlesbar.

### Bezeichner-Konvention: Code ist ENGLISCH

Der Layer um `plate_builder.rs`, `column_build.rs` (heute `completability.rs`) und `provocation.rs` war zu grossen Teilen
deutsch benannt (86 von 113, 43 von 73, 34 von 51 Funktionen), und neu gebaute Bausteine haben
die Konvention fortgeschrieben statt sie zu brechen.

### Saubere Architektur ist ein eigener Grund

2026-12-30: gemeinsame Gewichte fuer die vier kleinen Fabriken wurden nur danach beurteilt, ob sie Tempo oder Spielstaerke
bringen; restliche Altteile der Suche blieben "wegen geringen Nutzens" liegen. Der Nutzer: Ordnung ist selbst der Nutzen.

### Ausfuehrungsdateien wachsen nicht mit jedem Arm

`train.py` wuchs von 168.532 Bytes (2026-09-01) auf 386.386 Bytes (2026-12-13), `train()` allein
auf 2.978 Zeilen, weil fast jeder Arm seinen Knopf als Zweig in `train()` und die
Epochenschleifen legte, auch abgeschlossene. Die Groessen-Ratsche (`tools/check_conventions.py`
Regel 1) meldet das nur als Warnung (Nutzer-Entscheid 2026-08-27) und hat es nicht aufgehalten;
die Regel setzt beim Bauen an, nicht bei den Bytes. Bruch der Parser-Regel: Commit `b7e10fd5`.

### Laufzeiten messen, nicht schätzen

In der Nacht vom 2026-08-25 lagen drei geschätzte Restzeiten daneben, während ein
814-Partien-Lauf über 99 Minuten ohne ablesbaren Fortschritt lief. STATUS.md wird regelmässig
gekürzt (damals 882 auf 659 Zeilen); Laufzeiten dort verrotten oder verschwinden.

### Infrastruktur bewerten: Irrtumskosten, nicht Elo

- Präzedenzfall: `PREREG_search_rng_split.md` hat keinen einzigen Zug verbessert, aber vorher
  galt "gleicher Spielindex, gleiche Startbedingungen" nur bis zur ersten Suche; gepaarte
  Arenen waren nominell gepaart, nicht tatsächlich.
- Beleg, dass der Engpass beim Messen sitzt: 5,75 Prozentpunkte Streuung bei n=400 für
  IDENTISCHE Konfiguration, und der Seed bewegt die Metrik 4- bis 6-mal stärker als jeder Knopf.

### Symmetrische Defekte sieht keine Arena

2026-09-09: die Suche mischte bei jeder Suche den ganzen Kuppelstapel und vergass damit die
Reihenfolge, die sie beim Zuruecklegen selbst gewaehlt hatte. Gefunden hat es der Nutzer beim
Spielen, nicht die Messkette. Nutzer dazu: *"es ist einfach falsch implementiert und nicht
vergleichbar mit der Sicht, die ein Mensch hat. Das gehoert korrigiert"*.

### Messungen laufen EXKLUSIV

- 2026-08-20: zwei parallele `paired_arena_env_ab.py` (je `--threads 10`); eine Partie endete
  3:1 (abgewuergt). Das ist die Signatur verstuemmelter Partien.
- 2026-08-25: `cargo test --release` und `cargo build` wurden als "nur Bauen, keine Messung"
  verbucht und liefen gegen den Lauf einer Parallelsitzung.
- Beleg der Lockerung 2026-12-05: zweimal dieselben 20 Partien (10 Paare, 2 Bloecke,
  `paired_gating.py` @400 ueber tract, `--board-calls parallel`, 14 Threads) gegen das Artefakt
  des Originallaufs verglichen, das neben einem GPU-Training entstanden war: exklusiv GLEICH
  (23,8 s je Partie), neben sechs `cargo build --release` in Schleife plus GPU-Training GLEICH
  (31,4 s je Partie). Sonde `tools/probes/arena_load_bytecheck.py`, Artefakte
  `evaluations/artifacts/arena_load_bytecheck_{exclusive,cargo_build}.json`.

### Lange Läufe NIE in eine Pipe

- 2026-08-25: der Lehrer-Test lief 27 Minuten ohne jede ablesbare Zwischeninformation, weil er
  als `python -u ... 2>&1 | tail -26` gestartet wurde. Die Regel stand vorher nur im Gedächtnis
  und hat dort nicht gegriffen.
- Der PowerShell-Fruehabbruch (`| Select-Object -First N`) erzeugte einen Phantom-Fehler, der
  dreimal falsch diagnostiziert wurde.

### Nach jeder Engine-Aenderung: Anker-Invarianz pruefen

Der Fixpunkt war von 2026-08-31 bis zur Neuverankerung am 2026-09-12 `hv1_anchor`; dieses
Artefakt ist am 2026-09-13 geloescht worden und liegt nur noch im restic-Repo.

### Das Dashboard ist das Übergabedokument

- 2026-08-17: an einem einzigen Tag haben drei überholte, aber plausible Quellen Zeit gekostet
  (ein Code-Kommentar statt der Primärquelle, ein "GÜLTIG"-Etikett an einer Messung, deren
  Voraussetzung weggefallen war, und eine Sonden-Skala, die zu 88 % im Trainingssatz lag).
- Zweimal stand oben in STATUS.md noch "beide Wege negativ", während weiter unten schon der
  Befund stand, der das widerlegt.
- 2026-12-14 (Nutzer: *"ich will ein dashboard statt dem status.md"*): die handgepflegte STATUS.md
  veraltete mit mehreren parallelen Sitzungen schneller, als sie nachgezogen wurde. Seither
  `docs/dashboard.html`, erzeugt aus Prereg-Köpfen, Ketten, Statusdateien und Arena-Artefakten.

### Rückwärts-Prüfung

2026-09-07, zweimal vom Nutzer gefunden: um 03:15 wurde die Ausflugslänge von Weg B
(`MOSAIC_EXCURSION_TAU_MOVES`, Default 12) unter anderem damit begründet, 12 sei "der
Umschaltpunkt, der bei uns am besten gemessen hat (Messung 3-V)". Um 06:00 kam der Punkt bei
k = 1 dazu und lieferte 0,5325 gegen 0,4225: die Reihe ist monoton, es gibt kein
Zwischenoptimum. Der neue Befund wurde sauber registriert, aber niemand las nach, wer sich auf
den alten gestützt hatte. Die Begründung stand danach fast einen Tag falsch im Baum und wanderte
in einen Knopf-Default. Im selben Absatz stand wörtlich "der noch fehlende Punkt bei k = 1".

Die fehlende Blickrichtung: beim Ausflug steuern zwei gemessene Verteilungen, wo er abzweigt
(Rundenprofil × Aktionszahl, `PREREG_start_position_seeding.md` par.9g), während seine Länge
eine feste Zahl aus einer Analogie zu einem anderen Spiel war. Kein einzelner Absatz war falsch;
die Linie war gebrochen.

### Öffentliches Repo: keine Rechnerstruktur

Der Regex-Fehler mit nur einem Backslash vor dem Schrägstrich in der Zeichenklasse ist am
2026-08-17 zweimal passiert. Die Historie bleibt ungeschrieben: ältere Commits enthalten noch
Vorname und einen Python-Installationspfad; ein `filter-repo` plus Force-Push würde jeden Klon
invalidieren, und bei atomaren Commits müsste man gezielt danach suchen. Nutzer-Abwägung: mehr
Kosmetik als Nutzen.

### Subagenten: Sonnet als Standard

Die Sonnet-Vorgabe vom 2026-12-10 ersetzt die Opus-Vorgabe vom 2026-08-26, die ihrerseits die
Sonnet-Vorgabe vom 2026-07-21 ersetzt hatte.

### Skill-Zeiger in CLAUDE.md

Die Umbenennung mosaic-messlauf -> mosaic-measurement-run am 2026-08-31 liess einen Verweis
still ins Leere zeigen; seitdem prueft `tools/check_conventions.py` (Regel 6), dass jeder
genannte Skill existiert.
