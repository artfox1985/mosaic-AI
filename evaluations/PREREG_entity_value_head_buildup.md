<!-- STATUS: OFFEN | Frage: Unterschaetzt der Wertkopf von g4-b01 (s1, s2) gut vorbereitete Bretter am Ende von Runde 1 bis 3? | Beleg: registriert 2026-12-24 vor jeder Sicht auf Ergebnisse; offline auf g4-Val (Wiederholung g3-Val), Leseregel par.6. -->
<!-- OFFEN: Sonde laufen lassen; Verdikt nach par.6 -->
<!-- DASHBOARD: teile=spalten,runde -->

# Wertkopf und Aufbau ueber die Rundengrenze (offline)

Registriert 2026-12-24, VOR jeder Sicht auf eine Residuen-Zahl dieser Frage.

## par.1 Anlass und die zwei Erklaerungen

Die Suche endet am Rundenende; was ein Brett fuer spaetere Runden wert ist, sagt dort allein der Wertkopf
(daneben nur die handgesetzte Huelle, par.7). Zwischenstand der laufenden Arena
`PREREG_entity_round1_search_depth.md` (t130, noch nicht registriert, hier nur Anlass): tiefere Suche in Runde 1
bringt Punkte auch in Runde 2, vor allem ueber waagrechte Nachbarn. These des Nutzers: es haengt am Aufbau ueber die
Rundengrenzen hinweg; *"das einzige was hier wirkt ist der value head"*.

- **(A)** Der Wertkopf unterschaetzt guten Aufbau: Hebel ist das Wertziel.
- **(B)** Er schaetzt ihn richtig ein, das Netz erreicht solche Stellungen nur zu selten: Hebel sind Partien mit
  anderem Aufbau.

## par.2 Grundmenge und Zustand

- Netze: `g4-b01s1` und `g4-b01s2`, Modus wie im Spiel: Rundenblock der Runde in R1 bis R4 (`MARGIN_ROUND_BLOCKS`,
  `engine/py/neural_net.py` `margin_leaf_logits`), Blatt `value_eu`.
- Dateien: `data/window_entity_g4_val.txt` (100 Dateien, nicht trainiert, Erzeuger g3-b31), Wiederholung
  `data/window_entity_g3_val.txt` (100 Dateien, Erzeuger g2-b90; Schnitt mit `window_entity_g4_52k.txt` 0 Dateien,
  geprueft 2026-12-24).
- **Zustand "Ende von Runde r" (r = 1, 2, 3):** der erste Record der Partie mit `phase == "tiling"` in Runde r, also
  der Zustand nach dem letzten Drafting-Zug und vor jeder Platzierung. Das ist der Blattzustand der Suche
  (`engine/src/net_mcts.rs`: `terminal = child_state.phase != Phase::Drafting`).
- **Perspektive:** der Spieler am Zug dieses Records, eine Beobachtung je Zustand. Alle Groessen sind eigen minus
  Gegner; beide Spieler kommen ueber die Partien als Zieher vor. Der zweite Netzpass der Suche (Gegnersicht) wird
  nicht nachgerechnet.
- Filter wie `tools/probes/value_residual_report.py`: `wdl_outcome >= 0`, `value_weights > 0`, M* endlich (damit
  fallen die maskierten Wuerfelphasen-Records heraus).

## par.3 Aufbau-Masse

Gemessen auf dem Brett NACH dem Tiling der Runde r (erster Record der Runde r+1 derselben Partie), eigen minus
Gegner. Raster 6x6: Platte im Slot (sr, sc), Feld si (0 1 / 2 3) liegt auf Zeile `2*sr + si//2`, Spalte
`2*sc + si%2` (`engine/src/board.rs` `cell_to_dome_space`); Punkte entstehen aus zusammenhaengenden waagrechten und
senkrechten Laeufen (`engine/src/round_end.rs` `score_placed_tile`, `docs/engine_manual.md` "Scoring a placement");
Musterreihe i liefert in Rasterzeile i (`engine/src/round_end.rs` `generate_tiling_actions`). "Belegt" schliesst
Spezialfliesen ein.

1. `connected`: belegte Felder mit mindestens einem belegten orthogonalen Nachbarn.
2. `open_h`: offene Felder (Platte liegt, leer, nicht gesperrt) mit belegtem waagrechtem Nachbarn.
3. `open_v`: dasselbe mit senkrechtem Nachbarn.
4. `anchored_lines`: angefangene Musterreihen i, fuer die in Rasterzeile i ein offenes Feld liegt, das ihre Farbe
   annimmt (NORMAL mit gleicher Farbe oder WILD, `engine/src/dome.rs` `accepts`) und einen belegten Nachbarn hat.

**Sammelmass K** (Hauptgroesse): Mittel der vier Differenzen, jede durch ihre Standardabweichung in Runde und Satz
geteilt; K danach auf Standardabweichung 1.

## par.4 Zielgroesse und Regression

- `y` = M* minus E[M], Einheit Punkte Endmarge. M* = `margin_eff_final` (geklemmte Endstaende, Gleichstand +-1,
  Sicht Zieher); E[M] = m_now + Mittel der Rest-Verteilung des Blocks (`margin_target rest`), aus denselben Logits
  wie `value_eu`.
- Je Runde und Netz: `y ~ 1 + x + E[M] + m_now` (m_now = gebuchter Punktestand-Abstand im Zustand), x = K oder ein
  Einzelmass. Steigung in Punkten je Standardabweichung von x. Standardfehler clusterrobust (CR1), Block = Val-Datei.
- Nebengroessen (beschreibend): derselbe Rest in P(Sieg) (Ausgang 0/1 minus `value_p`) und in u
  (`u(M*) - (value_eu - 0,5)`); Variante mit Steinzahl-Differenz als zusaetzlicher Kontrolle; Variante mit
  Vorhersage am Start der Runde r+1 (Block r+1) statt am Blatt.

## par.5 Aussagekraft

Je Satz rund 1.000 Partien (10 je Datei, Annahme aus den Dateinamen, der Lauf berichtet n). Bei einer angenommenen
Rest-Streuung um 20 Punkte ist der Standardfehler der Steigung rund 0,6 Punkte je SD (HERLEITUNG). Der Lauf berichtet
den kleinsten nachweisbaren Effekt (80 Prozent Trennschaerfe, `(2,394 + 0,842) * SE`) je Zelle.

**Kleinster Effekt, der zaehlt: 1,0 Punkt Endmarge je SD von K.** Setzung, keine Messung: rund ein Drittel des
Arena-Zwischenstands aus par.1.

## par.6 Leseregel (vor dem Lauf festgelegt)

Primaer sind 3 Vergleiche je Netz (K in Runde 1, 2, 3), kritischer Wert z = 2,394 (Bonferroni 0,05/3, zweiseitig).

- **A (unterschaetzt)** fuer Runde r: auf g4-Val liegt `Steigung - 2,394*SE > 0` bei BEIDEN Netz-Seeds, UND auf
  g3-Val ist die Steigung bei beiden positiv, UND die Variante "Start der Runde r+1" ist auf g4-Val bei beiden
  positiv. A insgesamt, wenn mindestens eine Runde A ist.
- **B (richtig eingeschaetzt):** fuer ALLE drei Runden und beide Seeds liegt auf g4-Val und g3-Val gepoolt
  `Steigung + 2,394*SE < 1,0`. Nur dann; fehlende Signifikanz allein ist kein B.
- **Sonst: nicht entschieden**, mit dem kleinsten nachweisbaren Effekt.
- Negative Steigungen (Ueberschaetzung) werden berichtet; sie sprechen gegen A.
- Einzelmasse (12 Vergleiche je Netz, z = 2,865) sind Hinweise und machen allein kein Verdikt.

## par.7 Grenzen (vorab)

- Regression zeigt Zusammenhaenge, keine Ursache. Die Val-Saetze enthalten nur Stellungen, die der Erzeuger erreicht.
- **M* ist der Ausgang unter dem Spiel des Erzeugers** (g3-b31 bzw. g2-b90, mit Erzeugungs-Rauschen). Ein Aufbau, den
  diese Spieler nicht ausnutzen, hat hier keinen Mehrwert. B heisst darum nur: der Wertkopf passt zu dem, was aus
  solchen Brettern in diesen Partien wurde; ob besseres Weiterspiel mehr daraus machte, trennt dieser Test nicht.
- Das Margenmittel E[M] ist nicht die Groesse, die die Suche liest (das ist E[u]); deshalb die Nebengroesse in u.
  Das Seitenziel des Trainings mischt 0,7 Suchwert (`PREREG_entity_value_target.md`).
- Die geometrische Huelle (`envelope_search_c` 1.0 in der Spec, `PREREG_geometric_envelope.md`) wirkt in der Suche
  NEBEN dem Wertkopf. Dieser Test misst nur den Wertkopf.

## par.8 Gegenprobe an den 10 Claude-Partien (Beschreibung, kein Verdikt)

`evaluations/artifacts/claude_play/g4p*` (nur gelesen): je Runde die Masse `connected`, `open_h`, `open_v` fuer
Claude minus KI, rekonstruiert aus Endzustand und Wertungszeilen des Logs. Netzvorhersagen dort werden nicht
berechnet (je Runde liegen keine Zustaende vor). `anchored_lines` entfaellt.
