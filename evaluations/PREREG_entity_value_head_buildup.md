<!-- STATUS: ENTSCHIEDEN | Frage: Unterschaetzt der Wertkopf von g4-b01 (s1, s2) gut vorbereitete Bretter am Ende von Runde 1 bis 3? | Beleg: NICHT ENTSCHIEDEN nach par.6 (par.9): keine Runde erfuellt A, fuer B reicht die Aussagekraft nicht. Gepoolt (g4-Val plus g3-Val, je Runde 1.560 bis 1.966 Rundenenden) liegt die Steigung des Rests auf das Sammelmass bei +0,0 bis +0,8 Punkten Endmarge je SD, kleinster nachweisbarer Effekt 1,0 bis 2,0. Ein grosser Fehler (ueber rund 2 Punkte je SD) ist damit unwahrscheinlich, ein kleiner bleibt offen. -->
<!-- OFFEN: keine -->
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

## par.9 Ergebnis (Lauf 2026-12-24)

Sonde `tools/probes/value_head_buildup.py`, Artefakt `evaluations/artifacts/value_head_buildup_g4-b01.json`. Laufzeit
746 s Wanduhr, 4 Threads, GPU-Inferenz, GEBREMST (CPU-Arena und GPU-Training liefen daneben). Ein erster Start brach vor
jeder Zahl an einem Schreibfehler der Sonde ab (Feldname), danach unveraendert neu gestartet.

**Grundmenge, gezaehlt:** g4-Val 2.813 Rundenenden (R1 791, R2 943, R3 979) aus 100 Dateien, g3-Val 2.827 (769, 951,
987) aus 100 Dateien; Einheit ein Zustand je Partie und Runde. R1 ist kleiner, weil die Wertmaske der Wuerfelphase dort
Partien herausnimmt (in R1 tragen nur 90 bzw. 88 Dateien Zeilen). Die Annahme "rund 1.000 je Runde" aus par.5 traf fuer
R2 und R3, nicht fuer R1.

**Hauptgroesse:** Steigung des Rests (M* minus E[M], Punkte Endmarge) auf das Sammelmass K, je SD von K, mit E[M] und
Punktestand als Kontrolle; Klammer = Steigung +- 2,394 SE; KNE = kleinster nachweisbarer Effekt.

| Satz | Runde | n | s1 | s2 | KNE |
| --- | --- | --- | --- | --- | --- |
| g4-Val | R1 | 791 | +1,44 [-0,53; +3,41] | +1,44 [-0,49; +3,38] | 2,6 |
| g4-Val | R2 | 943 | +0,45 [-1,09; +1,98] | +0,35 [-1,28; +1,99] | 2,1 bis 2,2 |
| g4-Val | R3 | 979 | +0,00 [-1,14; +1,15] | -0,14 [-1,36; +1,08] | 1,6 |
| g3-Val | R1 | 769 | -1,06 [-3,09; +0,98] | -1,47 [-3,53; +0,59] | 2,8 |
| g3-Val | R2 | 951 | +1,28 [-0,15; +2,71] | +1,31 [-0,15; +2,76] | 1,9 bis 2,0 |
| g3-Val | R3 | 987 | +1,10 [+0,08; +2,12] | +1,14 [+0,18; +2,10] | 1,3 bis 1,4 |
| gepoolt | R1 | 1.560 | +0,21 [-1,23; +1,65] | +0,04 [-1,42; +1,49] | 2,0 |
| gepoolt | R2 | 1.894 | +0,84 [-0,21; +1,89] | +0,81 [-0,28; +1,91] | 1,4 bis 1,5 |
| gepoolt | R3 | 1.966 | +0,56 [-0,20; +1,32] | +0,51 [-0,27; +1,28] | 1,0 |

**Leseregel par.6:**

- **A: nein, in keiner Runde.** Auf g4-Val liegt keine untere Grenze ueber 0. In R1 ist die Steigung auf g3-Val
  negativ; in R2 und R3 ist die Variante "Start der Folgerunde" auf g4-Val nicht bei beiden Seeds positiv (R2 -0,08 und
  -0,20; R3 -0,23 und -0,32).
- **B: nein.** Die obere Grenze liegt gepoolt in jeder Runde ueber 1,0 (1,3 bis 1,9). Die Aussagekraft reicht nicht: der
  kleinste nachweisbare Effekt (1,0 bis 2,0 Punkte je SD) liegt auf oder ueber der Schwelle aus par.5.
- **Verdikt: nicht entschieden.**

**Was sich trotzdem sagen laesst (Beschreibung, kein Verdikt):**

- Eine grobe Unterschaetzung ist unwahrscheinlich: gepoolt liegt keine obere Grenze ueber 1,9 Punkten je SD.
- Die Punktschaetzer in R2 und R3 sind gepoolt positiv (+0,5 bis +0,8), also in Richtung A, aber unter der Schwelle und
  nicht von 0 getrennt. Die einzige Zelle mit unterer Grenze ueber 0 ist g3-Val R3 (+1,1); g4-Val R3 zeigt dort 0,0.
- Die zwei Netz-Seeds stimmen fast ueberein. Das ist KEINE unabhaengige Bestaetigung: beide sehen dieselben Zustaende
  und denselben Ausgang; die Streuung kommt aus den Partien, nicht aus dem Netz.
- Mit der Steinzahl als Kontrolle faellt die Steigung auf g4-Val unter 0 (R1 -0,26 und -0,30; R2 -0,44 und -0,54; R3
  -0,27 und -0,34), auf g3-Val bleibt sie (R2 +1,26 und +1,31; R3 +1,10 und +1,16). Was auf g4-Val nach Aufbau aussieht,
  ist dort also von "mehr Steine gelegt" nicht zu trennen.
- In P(Sieg) und u derselbe Befund: gepoolt R2 +0,017 Siegwahrscheinlichkeit je SD (SE 0,010), R1 und R3 unter 0,01.
- Einzelmasse (Hinweise, z 2,865): `connected` in R3 auf g4-Val bei s1 +1,87 [+0,15; +3,59], bei s2 +1,44 [-0,25;
  +3,14]; gepoolt s1 +1,39 [+0,18; +2,60], s2 +1,11 [-0,10; +2,31]. `open_h`, `open_v` und `anchored_lines` trennen sich
  nirgends von 0; `open_v` und `anchored_lines` liegen auf g4-Val durchweg leicht negativ.
- Mittlerer Rest je Zelle zwischen -1,6 und +1,4 Punkten, Streuung 15,5 bis 20,6 Punkte (die Annahme 20 aus par.5 trug).

**Gegenprobe par.8 (10 Claude-Partien, 5 Seeds, alle 10 Bretter widerspruchsfrei rekonstruiert), Claude minus KI, Mittel
je Partie:** nach R1 `connected` +1,3, `open_h` +1,6, `open_v` +1,1, Steine +1,5; nach R2 +1,9 / +0,7 / -0,2 / +1,6;
nach R3 +1,9 / -1,1 / -0,7 / +1,8. Gemessen an der Streuung der Val-Partien (SD von `connected` 1,5 / 2,4 / 2,6) ist
das rund eine SD mehr verbundene Steine nach R1 und R2. Claude legt aber auch mehr Steine; ohne Netzvorhersage je
Zustand sagt das nichts ueber den Wertkopf.

## par.10 Folgerung (Vorschlag, nichts gestartet)

- Der Test stuetzt weder "das Wertziel ist der Hebel" noch "der Wertkopf ist hier in Ordnung". Fuer ein Verdikt braeuchte
  es rund die vierfache Partienzahl (HERLEITUNG aus SE proportional 1/Wurzel n: Ziel KNE 1,0 in R1 statt 2,0) oder ein
  schaerferes Mass.
- Die Grenze aus par.7 bleibt der eigentliche Engpass: M* ist der Ausgang unter dem Spiel des Erzeugers. Ob ein besserer
  Weiterspieler aus demselben Brett mehr holte, zeigt kein Rest auf Val-Partien, sondern nur ein Ausspiel mit staerkerer
  Fortsetzung ab denselben Rundenenden (neue Partien, hier nicht erlaubt).
- Ein Wertziel, das Legepunkte je Reihe und Spalte getrennt lernt, ist durch diesen Befund weder gestuetzt noch
  widerlegt; als Beleg dafuer taugt diese Prereg nicht.
