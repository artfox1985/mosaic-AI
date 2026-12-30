# Projekt-Richtlinien für Claude

**Aufbau:** sechs Teile, von allgemein nach speziell. Jeder Abschnitt nennt die
Regel, den Handgriff und kurz das Warum. **Die Vorfälle, aus denen eine Regel
entstanden ist, stehen in `docs/pitfalls.md`, Abschnitt "Herkunft der
CLAUDE.md-Regeln"** (Unterabschnitte heißen wie die Abschnitte hier). Abläufe
stehen in den Skills (Teil 6); bei Widerspruch gilt diese Datei.

Abschnittsnamen werden im Baum wörtlich zitiert (Code-Kommentare, docs,
Preregs): **beim Umbenennen erst die Zitate greppen.**

# Teil 1: Grundregeln

## REGEL 0: Geprüft oder markiert. Kein Drittes. (Nutzer-Anweisung 2026-08-11)

Jede Sachaussage über Code, Regeln, Zahlen oder Messungen ist entweder

- **geprüft in dieser Sitzung**, mit genannter Prüfstelle (`datei:zeile`,
  Handbuch-Abschnitt, Log-Zeile), oder
- **ausdrücklich als ungeprüft / Annahme / Herleitung markiert.**

Eine unmarkierte Behauptung ist ein Regelbruch.

Die vier Auslöser, an denen es jedes Mal schiefging:

1. **Verhalten von Code**: erst lesen, dann sagen. Nicht aus dem Gedächtnis,
   nicht aus dem Dashboard, nicht aus einer Vorregistrierung.
2. **Agenten-Befunde sind Behauptungen**, keine Fakten. Die tragende Zahl selbst
   nachprüfen, bevor sie weitergegeben oder verrechnet wird.
3. **Spielregeln**: in `docs/engine_manual.md` oder in den Code schauen, nie
   ableiten.
4. **Zahlen**: eine ungeprüfte Zahl geht in keine Rechnung. Eine Rechnung, die
   "ungefähr passt", ist kein Beleg, sondern ein Zufall.

Zusatz: **Plan und Zustand nie in derselben Zeitform** – "würde addieren" für
Geplantes, "addiert" nur für Gebautes-und-Aktives.

Zusatz 2 (Nutzer-Anweisung 2026-09-07): **jede tragende Zahl nennt n,
GRUNDMENGE und EINHEIT** – und alle drei werden gegen die des VERBRAUCHERS
geprüft. Eine Prüfstelle sagt, WO nachgesehen wurde, nicht WORÜBER gezählt
wurde. **Wer n, Grundmenge und Einheit nicht alle drei benennen kann, hat nicht
gemessen.** Der Abgleich mit dem Verbraucher ist der eigentliche Handgriff:
"8.025 Entscheide, Grundmenge Drafting, Einheit Aktionen je Entscheidung"
gegen "der Knopf liest `actions.len()` im Drafting" passt; "Halbzüge je
Spieler" gegen "`move_number` zählt beide" passt nicht, und das ist in dem
Moment sichtbar, in dem man es hinschreibt.

## Token-Optimierung & Kommunikations-Regeln

- **Kein Boilerplate:** Wiederhole niemals den gesamten Dateiinhalt. Gib nur den geänderten Funktionsblock oder die spezifischen Zeilen aus.
- **Direktes Schreiben:** Wenn du eine Datei bearbeitest, schreibe die Änderung direkt in die Datei. Verzichte auf die Anzeige des vollständigen Codes im Chat.
- **Diff-Format:** Muss eine Änderung im Chat stehen (z.B. als Vorschlag, der noch nicht geschrieben wird), dann prägnant ("in Datei X, Zeile Y zu Z").
- **Kontext-Fokus:** Antworte direkt auf die Aufgabe. Erkläre nur kurz die Logik, wenn es für das Verständnis der Änderung notwendig ist.

## Workflow-Präferenzen

- Bevor du große Refactorings durchführst, skizziere kurz den Plan (1-2 Sätze).
- Führe Änderungen schrittweise durch (atomare Commits).
- Für Commits gilt: Kurzbeschreibung im Titel, dann in der Beschreibung das warum. Das was steckt im diff der Dateien.
- Wenn Unklarheiten bei den Spielregeln bestehen, frage kurz nach, anstatt Annahmen zu treffen.
- Schau in vorhandene Skripte, ob dort bereits relevante Funktionen vorhanden sind, bevor du etwas Neues baust (z.B. war `arena.py` schon da, und trotzdem wurde eine zweite gebaut).
- Die Skill-Zeiger für Champion, Generationswechsel, Lagebericht und Sitzungswechsel stehen in Teil 6.

## Subagenten: Sonnet als Standard, Aufwand mittel (Nutzer-Anweisung 2026-12-10)

- **Sub- und Coding-Agenten laufen standardmaessig mit Modell Sonnet bei
  mittlerem Aufwand** (`model: "sonnet"`, Reasoning-Effort medium), solange der
  Nutzer nichts anderes angibt. Eine ausdrueckliche Angabe des Nutzers (z.B.
  "nimm Opus dafuer") gilt fuer den genannten Auftrag und geht vor.
- Die Arbeitsteilung bleibt unveraendert: der Koordinator plant, prueft und
  entscheidet; Ausfuehrung (Code-Kartierung, Doku-Entwuerfe, Beleg-Greps,
  Umbauten) geht wo immer moeglich an Subagenten.
- Regel 0 gilt weiter: Agenten-Befunde sind Behauptungen; tragende Zahlen
  selbst nachpruefen.

# Teil 2: Konventionen (Sprache, Form, Repo)

## Bezeichner-Konvention: Code ist ENGLISCH (Nutzer-Anweisung 2026-08-24)

- **Alle Bezeichner im Code sind englisch**: Funktionen, Methoden, Typen,
  Structs, Enums und ihre Varianten, Konstanten, Felder, lokale Variablen,
  Testnamen. Gilt fuer Rust wie fuer Python.
- Das gilt auch fuer NEUEN Code in Modulen, deren Bestand noch deutsch heisst.
  Wer an so einem Modul arbeitet, benennt die beruehrten Bezeichner im selben
  Zug mit um; ein englischer Neubau neben deutschem Bestand ist der Zustand,
  den diese Regel abschafft.
- **Unberuehrt bleibt die Inhaltssprache**: Kommentare, Doc-Kommentare,
  Commit-Nachrichten, Dashboard, Preregs und Chat bleiben deutsch, README
  bleibt englisch. Dateinamen bleiben englisch (naechster Abschnitt).
- Fachbegriffe des Spiels werden uebersetzt, nicht durchgereicht:
  Musterreihe -> `pattern_line`, Kuppel(platte) -> `dome (tile)`,
  Wertungsplatte -> `scoring_tile`, Strafleiste -> `floor_line`,
  Spalte/Zeile -> `column`/`row`, Zielzelle -> `target_cell`,
  Vorzug(szug) -> `preference`, Bauer -> `builder`.

## Dateinamen-Konvention (Nutzer-Anweisung 2026-08-13)

- **Neue Dateien und Verzeichnisse werden IMMER englisch benannt** (Code,
  Tools, Docs, Preregs, Messprotokolle). Der Alt-Bestand deutscher Namen
  wird auf Englisch migriert.
- Die Sprachregel für INHALTE bleibt unberührt (vorheriger Abschnitt).

## Gedankenstrich-Regel (Nutzer-Anweisung 2026-08-21, gelockert am selben Tag)

- Der Geviertstrich (U+2014, "langer" Gedankenstrich) ist im CHAT
  weiterhin erlaubt, in DOKUMENTEN und Repo-Dateien (README, Dashboard,
  Preregs, docs/, Kommentare, diese Datei) nicht mehr.
- Der Halbgeviertstrich (U+2013, "–") ist ueberall OK (Nutzer-Lockerung
  2026-08-21; so umgesetzt in docs/engine_manual.md).
- Ersatz fuer U+2014 je nach Kontext: Halbgeviertstrich, Komma,
  Doppelpunkt, Semikolon oder Klammern. Zahlenbereiche bekommen den
  einfachen Bindestrich (z.B. 10-273).
- Bestand wird bei Gelegenheit mit-migriert (README ist am 2026-08-21
  bereinigt), keine Grossaktion ueber alle Altdateien.

## Diagramm-Format: SVG (Nutzer-Anweisung 2026-08-21)

- Diagramme werden als **SVG** erstellt, nicht als PNG.
- PNG-Exporte stoesst der Nutzer bei Bedarf selbst an; nicht ungefragt
  mitgenerieren.

## Öffentliches Repo: keine Rechnerstruktur (Nutzer-Entscheid 2026-08-17)

Das Repo ist öffentlich. **Neue Dateien enthalten keine absoluten Pfade und
keinen Nutzernamen.** Wo ein maschinenabhängiger Pfad gebraucht wird, kommt er
aus der Umgebung, mit Ableitung als Fallback – Vorbilder im Baum:
`MOSAIC_PYTHON_DIR` (tools/hooks/pre-push, sonst aus `sys.executable`),
`MOSAIC_BACKUP_DIR` (tools/mosaic_backup.ps1, sonst `$env:OneDrive`),
`MOSAIC_MODELS_DIR` (engine/examples, sonst relativ zum Crate).

**Die Historie wird NICHT umgeschrieben** (`filter-repo` plus Force-Push würde
jeden Klon invalidieren). Nutzer-Abwägung: mehr Kosmetik als Nutzen. Nicht neu
vorschlagen.

**Prüfbefehl** vor dem Pushen neuer Dateien:

```
git ls-files -z | xargs -0 grep -lIE "Patrick|OneDrive.(Documents|Backups)"
```

Beim Bereinigen solcher Pfade per Regex: eine Zeichenklasse braucht ZWEI
Backslashes vor dem Schrägstrich (`[\/]`). Mit einem escapt er den
Schrägstrich, trifft nur Vorwärtsschrägstriche und lässt jeden Windows-Pfad
still stehen.

## Push- und Commit-Stand gehoeren nicht in Dokumente (Nutzer-Anweisung 2026-12-02)

*"es interessiert keinen ob gepusht ist oder nicht. dass muss nirgends wo stehen"*, dann *"auch ob es committet
ist braucht in keiner prereg oder sonstigen notizen stehen. im chat kannst mich darueber informieren"*:
- **Push-Stand:** nirgends, auch nicht im Chat (kein "nicht gepusht", kein "N Commits vor origin"); nur auf
  Nachfrage. Gepusht wird weiterhin nur auf ausdrueckliche Anweisung.
- **Commit-Stand:** kein "nicht committet" / "committet als ..." in Dashboard, Preregs, docs oder sonstigen
  Notizen; im Chat darf ueber Commits informiert werden. Commit-Hashes als BELEG einer Bauform (z.B. "Bau: Commit
  `abc123`") bleiben erlaubt, sie sind Fundstellen, kein Stand.

# Teil 3: Code bauen (Architektur, Engine, Git)

## Entwicklungs-Standards (Brettspiel-Logik)

- **Modularität** Halte Spiellogik, KI-Entscheidungen und Spielzustand strikt getrennt.
- **Zustandsverwaltung** Änderungen am Spielbrett müssen immer validiert werden, bevor sie den Zustand aktualisieren.
- **Fehlerbehandlung** Implementiere defensive Programmierung für alle Benutzer- und KI-Eingaben.
- **KI-Gegner** Priorisiere Lesbarkeit und Wartbarkeit der Heuristiken gegenüber komplexen, schwer debugbaren Optimierungen.

## Saubere Architektur ist ein eigener Grund (Nutzer-Anweisung 2026-12-30)

*"geht nicht immer darum ob es schneller oder besser spielt. ich will ebenfalls eine saubere nachvollziehbare aufbau
der architektur. keinen spagetti code oder wild zusammengesteckte module weil das halt funktioniert hat."* Gilt fuer
den Code UND fuer die Netzform.

- **Struktur zaehlt fuer sich.** Ein Umbau, der Ordnung bringt, braucht keinen Gewinn bei Tempo oder Spielstaerke. "Bringt keine Elo"
  ist kein Gegenargument; "hat halt funktioniert" ist kein Grund, zusammengesteckte Module oder Altteile zu behalten.
- **Der Aufbau muss erklaerbar sein:** ein Modul, eine Zustaendigkeit, ein Weg je Aufgabe. Was das Spiel fest vorgibt (etwa: die Nummer
  einer kleinen Fabrik ist egal), gehoert nach Moeglichkeit in die Bauform, nicht in angelernte Beispiele.
- **Kosten offen nennen** (Warmstart weg, Engine-Umbau, neues Leitersegment); abwaegen und entscheiden tut der Nutzer.
- **Die Pruefungen bleiben:** Tests, Anker-Invarianz, bitgleich, wo sich nichts aendern soll, und eine Arena gegen Rueckschritt,
  wo sich das Spiel aendert.

## Ausfuehrungsdateien wachsen nicht mit jedem Arm (Nutzer-Anweisung 2026-12-13)

**Ausfuehrungsdateien** sind die Ablaufsteuerungen: `train.py`, `self_play.py`,
`server.py`, `engine/py/corpus_dataset.py`, `engine/src/net_mcts.rs`,
`engine/src/self_play.rs`. Ein Trainings-, Such- oder Korpus-Arm legt seine
Logik NICHT als Zweig in deren Funktionen, sondern in einen eigenen Baustein.
Das ist Hausverstand, und es gilt erst recht fuer VERSUCHSARME: solange
niemand weiss, ob ein Arm uebernommen wird, ist er Gast in der
Ausfuehrungsdatei, nicht Bestand. Erst ein Arm, den eine Prereg in die Linie
uebernimmt, darf (muss aber nicht) in den Hauptpfad wandern.

- **Baustein statt Zweig:** Verlust, Gewichtung, Ziel, Suchvariante kommen in
  ein eigenes Modul (`engine/py/<arm>.py`, in Rust ein eigenes Modul). Die
  Ausfuehrungsdatei bekommt nur: die Option, EINE Vorab-Pruefung aus dem Modul
  (`<arm>_config_error`) und EINEN Aufruf an der Einsatzstelle. Richtwert:
  hoechstens ~15 Zeilen je Arm in der Ausfuehrungsdatei. Vorbild:
  `engine/py/entity_row_info.py` (`entity_row_info_config_error`).
- **Parser-Optionen lesen keine importierten Namen** (`tools/tests/source_parser.py`
  baut den Parser ohne Importe).
- **Rueckbau gehoert zum Verdikt:** wer einen Arm per Prereg negativ oder
  abgeschlossen registriert, entfernt im selben Zug seinen Knopf aus der
  Ausfuehrungsdatei (samt Tests, Manifest-Ausnahmen, Rezept-Pruefungen) oder
  traegt ihn mit Begruendung als "bleibt" in die Prereg ein. Ein toter Zweig,
  der stehen bleibt, ist die Vorlage fuer den naechsten.
- **Default aus heisst bitgleich:** ein neuer Knopf belegt, dass ohne ihn das
  Training unveraendert bleibt (SHA-256 der Gewichte nach einer Epoche mit
  festem Seed, vorher/nachher).

Die Groessen-Ratsche (`tools/check_conventions.py` Regel 1) warnt nur; diese
Regel setzt beim Bauen an, nicht bei den Bytes.

## Symmetrische Defekte sieht keine Arena (Nutzer-Anweisung 2026-09-09)

Selfplay, Arena, Gating und die Offline-Metriken vergleichen zwei Agenten **im selben
Weltmodell**. Ein Fehler im geteilten Modell wirkt auf beide Seiten gleich und kuerzt sich
weg: er kostet null Elo, bei jeder Partienzahl. Mehr Sims, groessere Netze, mehr Korpus
sind dagegen blind. Solche Funde sind Korrektheitsfragen, keine Elo-Fragen.

**Die Liste dagegen steht in `docs/architecture_reference.md`**, Abschnitt "Wo der Code
Information ABSICHTLICH vernichtet": jede Mischstelle, jede Kuerzung auf verdeckten
Bestand, mit Urteil. **Wer eine neue einbaut, traegt sie dort ein** und beantwortet zwei
Fragen: wessen Informationsmenge modelliert sie, und was nimmt sie weg, das der Spieler
rechtmaessig HAT? Ein `shuffle`, der das nicht sagen kann, ist ein Bug in Wartestellung.

Die drei anderen Kanaele, mit denen solche Fehler ueberhaupt auffindbar sind (Sicht-Audit,
Orakel-Differential, Anomalie-Report), stehen in
`evaluations/PREREG_dome_stack_information_sets.md` par.11.

## Nach jeder Engine-Aenderung: Anker-Invarianz pruefen (Nutzer-Anweisung 2026-08-31)

Die Elo-Leiter haengt an EINEM Fixpunkt, und der ist seit der Neuverankerung am
2026-09-12 das eingefrorene Artefakt `models/frozen_heuristics/hv1_anchor_seg2`
(Leitersegment 2, `ANCHOR_NAME` in `tools/elo_tracker.py`). Der lebende
Heuristik-Pfad ist eine ENTWICKLUNGSUMGEBUNG, kein Vergleichswert: er wird
weiterentwickelt und darf sich bewegen. Ein Fixpunkt, der sich bewegen darf,
ist keiner.

**Regel: Wer die Spiel-Engine aendert und das Wheel neu baut, vergleicht
danach den Anker ZUG FUER ZUG** -- `hv1_anchor_seg2` auf dem Live-Wheel gegen
dasselbe Rezept auf dem Artefakt-Wheel, gleiche Seeds, Record fuer Record. Ein
Match der beiden gegeneinander taugt NICHT: zwei identische Spieler ergeben per
Konstruktion 50 Prozent. Kosten gemessen (`hv1_anchor_seg2`, 1.763 Schritte,
2026-10-01): Drift 23,0 s, Konservierung unter 30 s
(`docs/measured_runtimes.md`, Generationswechsel v33 -> v34).

ROT heisst nicht "reparieren", sondern Nutzer-Entscheid: Anker bewusst neu
setzen und ein neues Leitersegment aufmachen, oder die Aenderung
zuruecknehmen. Praezedenz ist die R5-Fix-Grenze, ueber die nie gemischt wird.

**Der Ablauf dazu: `/mosaic-anchor-invariance`.**

## Versionsnummer der Engine: wann und wie gebumpt wird (Nutzer-Anweisung 2026-12-24)

Die Version (`X.Y.Z`) sagt, ob zwei Staende DASSELBE SPIEL und DENSELBEN Netz-Vertrag haben. Einzelne Wheels
unterscheidet weiter die SHA-256, nicht die Version.

| Stufe | Ausloeser seit dem letzten Release |
| --- | --- |
| **X** (Major) | Spielregel-Verhalten aendert sich: erlaubte Zuege, Ziehen und Nachfuellen, Wertung, oder was ein Spieler sehen darf |
| **Y** (Minor) | Regeln gleich, aber der Vertragshash (Ein-/Ausgabe des Netzes) oder das Default-Verhalten der Suche aendert sich |
| **Z** (Patch) | gleiches Spiel, gleicher Vertrag, gleiche Zuege: Tempo, Umbau, Fehler ausserhalb des Spielpfads |

- **Einmal je Release-Abstand:** gebumpt wird bei der ersten Aenderung einer Stufe seit dem letzten Release-Tag
  (`git describe --tags --match "v*"`); weitere Aenderungen derselben oder einer niedrigeren Stufe bumpen nicht noch
  einmal, eine hoehere Stufe hebt an.
- **Im selben Zug** kommt eine Zeile in `CHANGELOG.md`, Abschnitt "Unreleased" (englisch), mit Commit-Hash.
- **Wo:** `engine/Cargo.toml` UND `engine/pyproject.toml` (maturin liest die eine, `CARGO_PKG_VERSION` die andere),
  dazu `engine/Cargo.lock`. Dann Wheel bauen und Anker pruefen (`/mosaic-anchor-invariance`).
- **Wann:** zusammen mit dem naechsten Wheel-Bau, nie mitten in einer Messreihe: die Version steht im Dateinamen des
  Wheels, laufende Anleitungen und Vergleiche haengen daran. Bis dahin steht der faellige Bump unter "Unreleased".
- **Eingefrorene Artefakte** behalten Wheel und Version ihres Einfriertags.
- **Release-Name:** `Mosaic-AI_v<X.Y>-alpha-g<Generation>` baut `tools/build_release.py` aus `engine/pyproject.toml`;
  vor dem Release prueft man "Unreleased" gegen die Tabelle und gibt dem Abschnitt Version und Datum.

## Push scheitert am pre-push-Hook: examples/ und benches/ (wiederkehrend)

Der pre-push-Hook laeuft `cargo test --release`, und das kompiliert **auch
`engine/examples/*.rs` und `engine/benches/*.rs`**. Ein Signaturwechsel an
einem oeffentlichen `run_*`- oder `net_search_*`-Einstieg bricht darum den
Push, obwohl `cargo build` und der Wheel-Build gruen waren.

**Regel: Wer eine oeffentliche Engine-Signatur aendert, sucht im SELBEN Zug
alle Aufrufer in `engine/examples/` und `engine/benches/` und zieht sie nach.**
Pruefbefehl vor dem Push (aus `engine/`):

```
cargo test --release --no-run
```

Fuer neue Pflichtparameter, die Bestandsverhalten erhalten sollen, ist in den
Beispielen `SearchConfig::from_env()` der richtige Wert (`impl SearchConfig`
in `engine/src/net_mcts.rs`: kein Cache, byte-identisch zum frueheren
Env-Getter) – nicht `default()`.

**Zweite Stolperfalle beim selben Befehl:** `cargo test --release` bricht mit
`STATUS_DLL_NOT_FOUND` (0xc0000135) ab, wenn die Python-DLL nicht im PATH ist.
Vorher in der Shell voranstellen:

```
$env:PATH = "$(python -c 'import sys,os;print(os.path.dirname(sys.executable))');" + $env:PATH
```

## Worktrees & git-crypt (Stolperfalle)

`git worktree add` scheitert in diesem Repo am git-crypt-Smudge-Filter
(git-crypt findet seinen Schlüssel unter `.git/worktrees/<name>/` nicht).
Workaround – Worktree mit umgangenem Filter anlegen:

```
git -c filter.git-crypt.smudge=cat -c filter.git-crypt.clean=cat -c filter.git-crypt.required=false worktree add <pfad> <branch>
```

Im Worktree enthält `player_profiles.json` dann Ciphertext – für Engine-/
Tool-Arbeit egal, aber die Datei dort NIE bearbeiten oder committen.

# Teil 4: Messen

**Der Ablauf zu allen Messlaeufen (Arena, Self-Play, Gating, Sonde,
Training): `/mosaic-measurement-run`**, vor dem Start UND beim Auswerten.

## Messungen laufen EXKLUSIV – und ein Build ist Nebenlast (2026-08-25; gelockert 2026-12-05)

**STAND 2026-12-05 (Nutzer-Auftrag, gemessen): Nebenlast VERFAELSCHT die
Partien der Entity-Arenen nicht mehr, sie kostet nur Laufzeit.** Beleg: Sonde
`tools/probes/arena_load_bytecheck.py`, dieselben 20 Partien exklusiv und neben
`cargo build`-Schleife plus GPU-Training jeweils GLEICH zum Originallauf. Grund im Code: die Suche
ist sim-budgetiert, der Runde-5-Loeser ist in den Specs aus (`r5_net_solver`
0), das 50-ms-Budget des Rundenuebergangs ist toter Code
(`pub const ROUND_TRANSITION_SAMPLING: bool = false` in
`engine/src/net_mcts.rs`).

Was daraus folgt, und was NICHT:

- **Erlaubt neben einer Arena dieser Bauform:** Builds, Tests, Sonden,
  Commits, Auswertungsskripte. Der Staffelstab entfaellt dafuer.
- **Pflicht bleibt:** jede unter Nebenlast gemessene Laufzeit wird im Artefakt
  bzw. in `docs/measured_runtimes.md` als GEBREMST markiert; Laufzeit-Messungen,
  die als Planungsgroesse dienen sollen, laufen weiter exklusiv.
- **Weiter exklusiv:** jede Konfiguration mit Wanduhr im Spielpfad (Loeser an:
  `r5_net_solver` 1 mit Not-Deckel `round5::TIME_BUDGET`; jeder neue
  Zeit-Cutoff). Wer so etwas einschaltet, wiederholt die Sonde vorher.
- **Nicht gemessen:** native Inferenz (`MOSAIC_ENTITY_NATIVE` 1), Self-Play-
  Erzeugung, Speicherdruck. Worker-Abstuerze durch `cargo` neben einer Arena
  sind einmal vorgekommen (`docs/measured_runtimes.md`, Champion-2-Kante
  v30-b02); ein Absturz ist sichtbar, kein stiller Messfehler.

### Fuer die Faelle "weiter exklusiv" und "nicht gemessen" (Stand 2026-08-25/31)

Alles in diesem Unterabschnitt gilt NUR fuer die beiden letzten Punkte der
Liste oben (Wanduhr im Spielpfad; nicht gemessene Bauformen). Fuer Arenen der
gemessenen Bauform gilt die Liste oben.

**GPU und CPU duerfen parallel ausgelastet werden** (Nutzer, 2026-08-31): ein
Training auf der GPU und EIN CPU-Auftrag daneben (Arena, Sonde, Relabeling,
Cache-Bau). Zwei CPU-Messungen gegeneinander bleiben verboten.
Thread-Budget, Beleg und die Markierungspflicht fuer gebremste Laufzeiten:
`docs/working_rules.md`, Abschnitt "Auslastung: GPU und CPU duerfen parallel
laufen".

**Während ein solcher Lauf (Self-Play, Konfiguration mit Wanduhr, nicht
gemessene Bauform) läuft, darf nichts anderes Rechenlast erzeugen.**
CPU-Nebenlast verstümmelt Partien nichtdeterministisch (Signatur: absurde
Endstände wie 3:1). Determinismus-Prüfungen gelten nur unter den
Lastbedingungen, unter denen gemessen wurde.

**Nebenlast heißt CPU-Last, nicht Absicht.** Ein Build ist Volllast über
viele Kerne – er zählt. Dazu gehören ausdrücklich:

- `cargo build` / `cargo test` (rayon, viele Kerne)
- `python -m maturin build`, `pip install` des Wheels
- jede Sonde, jedes Trainings- oder Auswertungsskript
- auch „nur schnell" – die Dauer ändert nichts an der Art

**Nicht davon betroffen:** Dateien lesen und schreiben, Dokumentation, greps.
Ein `git commit` ist ein Grenzfall (der pre-commit-Hook scannt das Repo) –
im Zweifel bis nach dem Lauf aufheben.

**Bei parallelen Sitzungen gilt ein ausdrücklicher Staffelstab.** Wer misst,
sagt es an; wer wartet, fasst nichts an; wer fertig ist, gibt die Maschine
in EINER Nachricht frei. Und wer die Zusage bricht, meldet es SOFORT und
ungefragt – die andere Sitzung muss entscheiden können, ob ihr Lauf
kontaminiert ist. Ein wiederholter Lauf ist billiger als ein stiller
Messfehler im Artefakt.

**Spurenlage, falls es doch passiert ist:** Kompilier-Überlappung lässt sich
an `target/release/.fingerprint` mit `find -newermt` datieren. Ein `cargo
test` aus dem Cache erzeugt dagegen CPU-Last OHNE Spur im Dateisystem – der
Verdacht ist dadurch nicht ausräumbar, nur durch Wiederholung. Byte-gleiche
Artefakte belegen dann beides auf einmal: keine Kontamination und
Determinismus unter sauberen Bedingungen.

## Lange Läufe NIE in eine Pipe (Nutzer-Anweisung 2026-08-25)

**Kein `| tail`, `| head`, `| grep`, `| Select-Object` hinter einem Build, Test,
Training oder Messlauf.** Drei Schäden derselben Bauform:

- **Die Pipe puffert**, bis der Prozess endet: solange sieht man NICHTS, auch
  keine Fortschrittszeilen, auch nicht mit `python -u`.
- **Der Exit-Code verschwindet.** In der Pipe zählt der Status des LETZTEN
  Glieds; ein abgestürzter Build hinter `| tail` sieht grün aus.
- **PowerShell bricht die Pipeline früh ab.** `... | Select-Object -First N`
  stoppt das native Programm, sobald N Zeilen da sind; Ergebnis ist ein
  Phantom-Fehler.

**Stattdessen:** `run_in_background` OHNE Pipe und OHNE Umleitung starten.
Dann landet die Ausgabe direkt in der Aufgaben-Datei des Harness, und der
Nutzer sieht in den Hintergrundaufgaben, dass sich etwas tut. Eine eigene
Umleitung (`> datei.log`) ist genauso schlecht wie eine Pipe -- sie nimmt dem
Harness die Ausgabe weg. Richtig ist, mit `run_in_background` gestartet:

```
python -u tools/probes/x.py
```

Falsch sind `python -u tools/probes/x.py > logs/x.out 2>&1` und jede Pipe.

**Nutzer-Anweisung 2026-08-25: in den Hintergrundaufgaben muss Fortschritt
SICHTBAR sein.** Wer einen Lauf über mehr als ein paar Minuten baut, gibt ihm
einen Fortschrittszähler mit `flush=True`; eine Sonde, die nur am Ende druckt,
ist auch bei sauberem Start blind.

## Self-Play fortsetzen: nächster freier Seed aus dem Protokoll (Nutzer-Anweisung 2026-12-29)

**Nie "Basis + fertige Chunks" rechnen.** Der Seed zählt VERSUCHE, nicht fertige Chunks. Nach einem Retry
und einem späteren Abbruch liefen sonst schon benutzte Seeds noch einmal, und dieselben Partien lägen
doppelt im Korpus. Das fällt später kaum auf.

- **Handgriff:** den nächsten freien Seed je Klasse (`<version>`) aus dem Seed-Protokoll nehmen:
  `python selfplay_seed_log.py <version> --data-dir data`. Einen kleineren oder schon benutzten Seed lehnt
  `self_play.py` bei ausdrücklichem `--seed` ab; das nicht umgehen.
- **Kein Protokoll vorhanden** (Lauf vor 2026-12-29, andere Maschine): nicht raten, sondern die benutzten
  Seeds aus dem Lauf-Log belegen. Das Protokoll `seedlog_<version>.jsonl` wandert mit den Korpusdateien mit.
- **Neue Erzeugungswege** (Kette, Skript, zweite Maschine) schreiben jeden Versuch VOR dem Speichern ins Protokoll.

Ablauf: `docs/generation_loop.md`.

## Laufzeiten messen, nicht schätzen (Nutzer-Anweisung 2026-08-25)

**Jeder Messlauf schreibt seine Dauer in sein eigenes Artefakt.** Geschätzte
Restzeiten sind wertlos. Pflichtfelder im Ergebnis-JSON jedes Laufs:

```
"laufzeit": {"wanduhr_s": ..., "cpu_s": ..., "threads": ..., "s_je_partie": ...}
```

`threads` gehört dazu, weil dieselbe Zahl in zwei Arena-Einstiegen
Verschiedenes bedeutet (`run_heuristic_v1_vs_v2_arena`: `0` = alle Kerne;
`run_net_vs_heuristic_v2_arena`: `<= 1` = sequenziell). Ohne sie ist
`wanduhr_s` nicht vergleichbar.

**Warum ins ARTEFAKT und nicht (nur) in ein Übergabedokument:** Übergabedokumente
werden regelmässig gekürzt; Laufzeiten dort verrotten oder verschwinden. Im
Artefakt des Laufs können sie nicht von ihm driften.

**`docs/measured_runtimes.md` trägt davon nur die Planungsgrösse** – eine kurze
Kostentabelle "welcher Aufbau kostet wie lange", damit die nächste Sitzung einen
Lauf einplanen kann, ohne ihn erst zu starten.

**Dazu Pflicht bei allem, was länger als ein Werkzeugaufruf dauert:** ein
Fortschrittszähler mit `flush=True` (Abschnitt "Lange Läufe NIE in eine
Pipe"). Eine Dauer, die man erst am Ende erfährt, hilft beim nächsten Lauf,
aber nicht beim laufenden.

## Standard-Kennzahlen jedes Messberichts (Nutzer-Anweisung 2026-08-23)

**Zusaetzlich** zu dem, was die jeweilige Prereg verlangt, will der Nutzer in
JEDEM Messbericht (Arena, Sonde, Gating, Self-Play-Abnahme) diese sechs
Kennzahlen sehen – je Seite und, wo sinnvoll, als Differenz zwischen den Armen:

1. **Reihenauslastung** – wie weit die Musterreihen/Brett-Zeilen gefuellt
   werden (Verteilung der Zugziele und Fuellstaende, nicht nur Vollendungen).
2. **Spaltenauslastung** – volle Spalten, maximale Spaltenhoehe, Teilspalten
   (>= 3 / >= 4) je Partie.
3. **Strafleistenauslastung** – wie oft und wie stark die Strafleiste bedient
   wird (Ueberlaeufe, Strafpunkte).
4. **Erreichte Punkte je Wertungsplatte** – aufgeschluesselt je aktivem
   Kriterium, nicht nur k1.
5. **Eigene Punkte** – absolutes Score-Niveau (Task-#18-Lehre: die Siegquote
   allein verdeckt Niveau-Verschiebungen).
6. **Margin zum Gegner** – Punktedifferenz, nicht nur Sieg/Niederlage.

Warum: die Kampagne hat mehrfach Effekte erst ueber diese Randgroessen
verstanden (Gegner-Spezifitaet des Minimax-Knopfs, der Vollendungs-Engpass,
die Reihen-Praeferenz). Sie kosten nichts extra, wenn die Partien ohnehin mit
`--log-games` laufen.

**Vorhandene Quellen (erst pruefen, dann bauen):** `tools/analyze_game_log.py`
(Regexe fuer Reihe/Strafleiste-Ziele, Ueberlauf, Endwertung),
`tools/plate_points_from_arena.py` (Punkte je Kriterium),
`tools/probes/column_build_structural_probe.py` und
`column_completion_gap_probe.py` (Spaltenauslastung, Vollendungsluecken),
`tools/probes/row_preference_probe.py` (Reihenwahl); Punkte/Margin stehen in
den Arena-Artefakten (`scores`, plus `scores_unclamped` in Self-Play-Records).
Fehlt eine Groesse im konkreten Kontext, wird sie ergaenzt oder ihr Fehlen im
Bericht begruendet – stilles Weglassen ist ein Regelbruch.

## Infrastruktur bewerten: Irrtumskosten, nicht Elo (Nutzer-Anweisung 2026-08-25)

Wenn ein Vorschlag den Spieler nicht stärker macht, ist „wie viel Elo bringt
das?" die falsche Frage. Die richtige lautet: **wie viel billiger macht es,
sich zu irren?** Der Nutzen von Messinfrastruktur zeigt sich darin, dass ein
falscher Weg früher, mit weniger Partien und weniger Rechenzeit als falsch
erkennbar wird (Präzedenzfall: `PREREG_search_rng_split.md`). Das trägt, weil
der Engpass hier beim Messen sitzt: der Seed bewegt die Metrik 4- bis 6-mal
stärker als jeder Knopf.

**Die Gegenprobe, damit die Regel nicht jede Infrastrukturarbeit
schönredet:** genau so kann man sich in Messgenauigkeit einrichten und die
härtere Frage vermeiden, ob überhaupt Ideen da sind, die stark genug sind, um
gemessen zu werden. Ein Infrastruktur-Vorschlag braucht deshalb einen
BENANNTEN Nutznießer – eine konkrete Messung, die dadurch möglich oder
schärfer wird –, nicht „hilft künftig allgemein".

# Teil 5: Dokumente pflegen

## Das Dashboard ist das Übergabedokument (Nutzer-Entscheid 2026-12-14, löst "STATUS.md ist das Übergabedokument" vom 2026-08-17 ab)

`docs/dashboard.html` ist die **einzige** Quelle für den aktuellen Stand – keine
Kopie, keine zweite Ansicht, **kein handgepflegtes Statusdokument** (die frühere
`evaluations/STATUS.md` ist gelöscht, ihr letzter Stand steht in
`archive/history.md`, Kapitel "Vollstaendiger STATUS-Stand vom 2026-12-14").
Überholte, aber plausible Zweitquellen haben nachweislich Zeit gekostet.

**Das Dashboard wird erzeugt, nicht gepflegt.** `tools/generate_dashboard.py`
liest Prereg-Köpfe, `tools/chains/*`, `logs/*.status` und die Arena-Artefakte;
der pre-commit-Hook erzeugt die Seite bei jedem Commit neu und stagt sie
(`python tools/generate_dashboard.py --watch 60` hält sie live). Daraus folgt
der Handgriff, und er ist KEIN Extra-Schritt:

- **Aufgabe anlegen** = eine Prereg mit Zeile-1-Kopf `OFFEN` (Frage) und/oder
  eine Kette in `tools/chains/` mit Kommentarkopf, der `PREREG_<name>.md`
  nennt, und einer Statusdatei `logs/<muster>.status` im Skript. Die Kette
  erscheint, sobald ihre Statusdatei existiert (Kette ohne Status: bis 24 h).
- **Aufgabe abschließen** = Verdikt in der Prereg registrieren (Kopf auf
  `ENTSCHIEDEN`/`UEBERHOLT`) bzw. die Kette schreibt `fertig`. Die Aufgabe wandert
  in den Tab "Abgeschlossen".
- **Restaufgaben und Nutzer-Entscheide einer offenen Prereg** stehen in Zeile 2
  als `<!-- OFFEN: Punkt; Punkt -->` (Semikolon-getrennt, kein `|`); ein Punkt, der
  ausdruecklich wartet ("wartet auf Nutzer", "Nutzer-Entscheid offen", "Nutzer-Freigabe"),
  erzeugt im Dashboard das Kennzeichen "wartet auf Nutzer" -- ein Zitat mit Datum
  ("Nutzer 2026-12-20") ist ein gefallener Entscheid und zaehlt nicht. Wer ein
  Ergebnis registriert, zieht die Zeile im selben Zug nach (wie den Kopf). Ohne
  die Zeile wertet der Generator nur Stichwörter im Kopf aus ("wartet auf Nutzer ?").
- **Die OFFEN-Zeile traegt NUR Offenes** (Nutzer 2026-12-21): hoechstens 8 kurze
  Punkte, Erledigtes, Entschiedenes und Messstaende stehen im Dateikoerper; ein
  ENTSCHIEDENER Kopf hat die Zeile `<!-- OFFEN: keine -->`. Der pre-commit-Hook
  prueft das an jeder beruehrten Prereg (`tools/check_conventions.py` Regel 9,
  Pruefung in `tools/prereg_todo_line.py`), das Dashboard zeigt Verstoesse als
  "OFFEN-Zeile unsauber".
- **Zuordnung zu Teilen des Tessa-Vergleichs** (Runde, Tiling, Spalten, ...):
  Stichwort im Prereg-Kopf, oder optional Zeile 2 der Prereg
  `<!-- DASHBOARD: teile=tiling,spalten -->` (Namen: `PART_KEYWORDS` in
  `tools/generate_dashboard.py`).

**Pflege-Regel:** Wer einen Befund erzeugt, trägt ihn in der **Prereg** nach
(Kopf und Körper, Abschnitt "Prereg-Statuskopf und Index") und prüft dabei, ob
ein *anderer* Abschnitt dadurch falsch wird. Für einen Menschen ist ein solcher
Widerspruch ein Schönheitsfehler, für die nächste Sitzung eine Falschaussage.
Prozesswissen gehört nach `docs/`, Chronik nach `archive/history.md`. **Der
Dashboard-Text bleibt bewusst kurz**; Herleitungen stehen in den Preregs.

## Rückwärts-Prüfung: wer ein Ergebnis registriert, sucht seine Konsumenten (Nutzer-Anweisung 2026-09-07)

Die Pflege-Regel oben greift nur INNERHALB einer Datei. Sie muss über den
ganzen Baum gelten, denn eine Zahl wird nicht dort falsch, wo sie steht,
sondern dort, wo sich jemand auf sie berufen hat.

**Handgriff, verbindlich:** wer ein Messergebnis registriert, greppt im
selben Zug nach dem NAMEN der Messung (und nach ihren tragenden Zahlen) über
`evaluations/`, `docs/` und den Code – und liest jede Fundstelle. Kostet
einen Werkzeugaufruf.

**Eine Konstante nie auf einer Reihe verankern, von der man WEISS, dass ein
Punkt fehlt.** Wer so etwas trotzdem festlegen muss, markiert den Wert als
vorläufig und trägt die Wiedervorlage ein.

**Die Linie prüfen, nicht nur die Stelle:** jedes Stück gegen seine eigene
lokale Begründung zu prüfen findet Widersprüche INNERHALB einer Stelle, aber
keine Brüche in der Linie (Beispiel: Abzweig gemessen, Länge aus einer
Analogie gesetzt).

## Prereg-Statuskopf und Index (Nutzer-Anweisung 2026-08-23)

**Der Ablauf dazu: `/mosaic-prereg`.** Die Regeln stehen HIER, der Skill
ist nur der Handgriff -- bei Widerspruch gilt dieser Abschnitt.

- Jede `evaluations/PREREG_*.md` traegt in Zeile 1 den parsebaren
  Status-Kopf (`<!-- STATUS: ... -->`); `evaluations/PREREG_INDEX.md`
  wird daraus GENERIERT (tools/generate_prereg_index.py). Der
  Tabellenteil des Index wird NIE von Hand editiert.
- **Wer ein Ergebnis oder Verdikt in einer Prereg registriert, zieht
  IM SELBEN ZUG den Zeile-1-Kopf nach** (der Kopf speist Index UND
  Dashboard; ein vergessener Kopf lässt die Aufgabe im falschen Tab stehen).
- **Der Kopf ist ein STATUS, keine Chronik.** `HEADER_SEARCH_LIMIT = 4096`
  (tools/generate_prereg_index.py): waechst Zeile 1 darueber hinaus, faellt
  die Datei STILL aus dem Index -- der Generator meldet nur "ohne parsebaren
  Status-Kopf". Wer ein Ergebnis nachtraegt, ERSETZT den ueberholten Teil,
  statt ihn zu ergaenzen; die Herleitung steht ohnehin im Dateikoerper.
- **Kurz und knackig (Nutzer-Anweisung 2026-08-28):** der Beleg-Teil ist EIN
  Verdikt-Satz plus Absatz-Verweise (par.X), hoechstens ein oder zwei
  tragende Zahlen. Richtwert: Gesamtzeile unter ~600 Zeichen. Herleitungen,
  Nebenbefunde, Chronologie: NUR im Dateikoerper. Beim Kuerzen sicherstellen,
  dass jedes gestrichene Faktum im Dateikoerper steht (sonst dorthin
  verschieben, nicht loeschen).
- **Sobald sich ein Prereg-Kopf aendert: sofort
  `python tools/generate_prereg_index.py` laufen lassen** – nicht erst
  auf den pre-commit-Hook warten (der prueft nur, blockt aber erst
  beim Commit). Gilt auch fuer Agenten-Auftraege: die Regel gehoert in
  jeden Prompt, der Prereg-Registrierungen schreibt.

# Teil 6: Abläufe (Skill-Zeiger)

Ein Skill wird NICHT automatisch ausgeloest -- der Harness zeigt nur Name und
Beschreibung, das Zugreifen ist eine Einschaetzung. Deshalb stehen die Zeiger
hier, wo sie in jedem Zug mitgelesen werden. Sie tragen ABLAEUFE; die Regeln
bleiben in dieser Datei. Dass ein genannter Skill auch existiert, prueft
`tools/check_conventions.py` (Regel 6).

| Anlass | Skill |
| --- | --- |
| Vor dem Start und beim Auswerten jedes Messlaufs | `/mosaic-measurement-run` |
| Prereg anlegen oder Ergebnis registrieren | `/mosaic-prereg` |
| Nach jeder Engine-Aenderung / jedem Wheel-Neubau | `/mosaic-anchor-invariance` |
| Bevor ein Kandidat amtierender Champion wird (kanonische Liste: `docs/promotion_checklist.md`) | `/mosaic-champion-promotion` |
| Generationswechsel, VOR dem Self-Play der naechsten Generation | `/mosaic-generation-turnover` |
| Lagebericht je Generation zum Ziel Elo 2000 | `/mosaic-generation-gap-report` |
| Release bauen und veroeffentlichen (Windows-Paket) | `/mosaic-release` |
| Sitzungswechsel (Kontext fast voll, Nachtprogramm laeuft weiter) | `/mosaic-handover` |

Was die Skills nicht selbst tragen, aber hier gilt:

- **Generationswechsel** (Nutzer-Auftrag 2026-09-05): Maschine frei,
  Einfrieren, daily-Snapshot mit restic-Beleg, obsolete Ketten-Skripte,
  tote Self-Plays/Bloecke/Monolithe, Modelle nur nach Ruecksprache,
  Chronik-Kapitel nach archive/history.md (Dashboard braucht keine Neufassung).
- **Lagebericht** (feste Marke Elo 2000, Nutzer 2026-12-09): nach den
  Abnahme-Arenen und VOR dem Festlegen der naechsten Aeste. Abstand zu Tessa,
  Zerlegung, Hebel nach Beleg, Versuchsplan mit hoechstens 16 Laeufen,
  Mindestaufloesung IV, bis zu 8 Faktoren. **Ein Lauf ist eine ZELLE des Plans
  mit 2 Seeds** (Nutzer 2026-12-10: *"mit 8 läufen mein ich eigentlich 8x
  jeweils 2 seeds"*), nicht ein einzelnes Training.
- **Sitzungswechsel:** eine neue Sitzung ist ein Arbeitsauftrag-Chip im
  Projektordner, KEIN Subagent (Nutzer-Anweisung 2026-09-03); vorher Dashboard
  erzeugen, die Uebergabe (Freigaben, Verbote, offene Entscheide) in den Prompt
  des Chips, Scratchpad-Skripte in den Baum, eigene Wecker aus.
