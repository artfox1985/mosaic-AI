---
name: mosaic-release
description: Ablauf fuer einen Release von Mosaic-AI - Version und Changelog, Pruefungen, Bau des Windows-Pakets (PyInstaller, laeuft ohne Python), Abnahme am entpackten Paket, Tag und Veroeffentlichung. Nutze das, wenn der Nutzer "Release", "externer Build", "Paket bauen", "EXE" oder "ZIP zum Weitergeben" sagt. Deckt ab - was vor dem Bau stimmen muss (Champion, Wheel, Erklaervideo, Schwierigkeitsstufen, README), der Baubefehl, was am fertigen Paket geprueft wird, und welche Schritte ein ausdrueckliches Nutzer-Wort brauchen.
---

# Release: vom Baum zum Paket

**Die Regeln stehen in `CLAUDE.md`**, Abschnitt "Versionsnummer der Engine": wann X, Y oder Z steigt, wie der
Release heisst. Diese Datei ist nur der Handgriff.

**Ein eigenes Nutzer-Wort brauchen:** Commit pushen, Tag pushen, Release veroeffentlichen, eine vorhandene ZIP
ueberschreiben oder loeschen. "Mach einen Release" deckt Pruefen und Bauen ab; vor dem Veroeffentlichen Name,
Groesse und Text zeigen und fragen.

## 1. Vor dem Bau

- [ ] **Maschine:** keine Messung und kein Training laeuft (Tests und Bau sind Volllast).
- [ ] **Baum:** `git status --short`. Uncommittete Aenderungen an `server.py`, `static/`, `dist/` oder der Engine
      gehoeren vor dem Bau geklaert, sonst enthaelt das Paket etwas, das kein Commit kennt.
- [ ] **Version:** letzten Tag holen (`git describe --tags --match "v*"`), Abschnitt "Unreleased" im `CHANGELOG.md`
      gegen die Tabelle in `CLAUDE.md` pruefen. `engine/Cargo.toml`, `engine/pyproject.toml` und `engine/Cargo.lock`
      tragen dieselbe Nummer. Dann dem Abschnitt Version und Datum geben (englisch).
- [ ] **Wheel:** das installierte `mosaic_rust` ist der Stand des Baums (Version UND SHA-256 des Wheels). Das Paket
      nimmt das INSTALLIERTE Modul, nicht den Quelltext.
- [ ] **Eigene Engine je Netz:** `models/play_engines.json` nennt Champion UND Tessa (`play_engine.py`); ohne Eintrag bricht
      der Bau ab. `python -m unittest tools.tests.test_play_engine` prueft, dass sie alle Aufrufe auf Kopien kennen.
      Dass jede Stufe wie gemessen spielt, prueft `tools/probes/level_engine_fidelity.py --level <2-6>`.
- [ ] **Anker:** `/mosaic-anchor-invariance` ist seit der letzten Engine-Aenderung gruen.
- [ ] **Champion:** `models/champion.txt`, dazu Netz und `models/<name>.spec.json` (GUI-Form). Offene Punkte aus
      `docs/promotion_checklist.md` klaeren, vor allem 5b (Anzeige) und 5d (Paritaets-Fixture).
- [ ] **Tests:** aus `engine/` `cargo test --release` (Python-DLL im PATH, siehe `CLAUDE.md`), dazu die Python-Tests
      unter `tools/tests/`.
- [ ] **Erklaervideo:** `dist/mosaic_ai_tutorial_theresa.mp4` liegt da (nicht in git) und zeigt die HEUTIGE
      Oberflaeche. Hat sich ein gezeigter Dialog geaendert: Szene neu aufnehmen, Anleitung in
      `dist/tutorial_video_src/README.md`; sonst den Nutzer fragen, ob es so mitgeht.
- [ ] **Texte fuer Spieler:** `dist/README_GAME.txt` (englisch) und `docs/engine_manual.md` passen zur Oberflaeche:
      Stufen, Knoepfe, Startweg.

## 2. Bauen

Vorher nachsehen, ob die ZIP des Namens schon liegt: `build_release.py` ueberschreibt sie. **Ein ausgeliefertes Paket
wechselt seinen Inhalt nie**; dann erst die Version anheben. Der Bau ersetzt ausserdem den Ordner `dist/Mosaic-AI/`.

```
python tools/build_release.py
```

Mit `run_in_background`, ohne Pipe. Bricht er ab, sagt die Meldung, was fehlt (Netz, Spec, Tessa, Video); nie mit
einem unvollstaendigen Paket weitermachen. Was hineinkommt, bestimmt `dist/mosaic_release.spec`: **eine neue Datei,
die `server.py` zur Laufzeit liest, muss dort eingetragen sein**, im Projektordner faellt ihr Fehlen nicht auf.

## 3. Abnahme am entpackten Paket

Geprueft wird die ZIP, nicht der Bauordner: in einen frischen Ordner AUSSERHALB des Projekts entpacken (Scratchpad).

- [ ] **Keine privaten Daten:** in der ZIP steht keine `player_profiles.json`, kein Spiel-Log unter `static/log/`,
      kein absoluter Pfad in den mitgelieferten Textdateien.
- [ ] **Start:** `Mosaic-AI.exe` startet, die Konsole nennt die Adresse und meldet Champion und Spec. Ist Port 5000
      belegt, nimmt sie den naechsten: die Adresse aus der Konsole benutzen, sonst prueft man einen fremden Server.
- [ ] **Erster Start:** die Frage nach dem Erklaervideo kommt, "Video ansehen" spielt mit Ton, Vorspulen geht. Nach
      Neuladen kommt sie nicht mehr, der Knopf in der Kopfleiste oeffnet das Video. (Der Browser merkt sich die Antwort
      je Adresse: mit einem frischen Profil pruefen.)
- [ ] **Jede Schwierigkeitsstufe** beginnt eine Partie und der Gegner zieht mindestens einmal. Die Stufen nutzen
      verschiedene Netze und Specs; eine fehlende Datei zeigt sich nur hier.
- [ ] **Eine Partie** auf einer schnellen Stufe bis zur Endwertung, dann "Log" herunterladen.
- [ ] Browser-Konsole ohne Fehler; eigenen Testserver beenden (nur den selbst gestarteten).

## 4. Veroeffentlichen (nur auf Nutzer-Wort)

1. Dateien des Releases committen (Version, Changelog, README), Pfadliste, Hooks laufen lassen.
2. Tag wie im Bestand: `v<X.Y>-alpha...`, gleich dem Paketnamen ohne `Mosaic-AI_`. Er zeigt auf genau den Commit, aus
   dem gebaut wurde.
3. Vor dem Push der Pfad-Pruefbefehl aus `CLAUDE.md` ("Oeffentliches Repo"); der pre-push-Hook laeuft die Tests noch einmal.
4. Release-Text aus dem Changelog, englisch, fuer Spieler: was ist neu, wie startet man, SmartScreen-Hinweis, SHA-256
   der ZIP. `gh` ist hier nicht installiert (Stand 2026-12-27): die ZIP laedt der Nutzer auf der Release-Seite hoch.

## 5. Danach

- Paketgroesse und Baudauer in `docs/measured_runtimes.md`.
- Im `CHANGELOG.md` einen leeren Abschnitt "Unreleased" anlegen.
- Bericht an den Nutzer: Name, Groesse, SHA-256, was geprueft wurde und was nicht.
