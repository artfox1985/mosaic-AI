<!-- STATUS: OFFEN | Frage: Kann der Rundenend-Bootstrap `bootstrap_value` aus der Self-Play-Erzeugung entfallen, ohne dass das trainierte Netz schwaecher wird? | Beleg: nichts trainiert. Er wirkt beim Margin-Kopf nur noch ueber die Ziele von `points` und `opp_points`, bestimmt sie dort aber in Runde 1 bis 4 fast allein (Korrelation 0,96 bis 0,99, par.3). Ersparnis 8,1 Prozent je gewoehnlicher Partie, rund 5,6 Prozent der g5-Rechenzeit (HERLEITUNG, par.4). Vergleich und Regel par.5 bis par.7; das Aufloesungsvermoegen ist schwach (par.8). -->
<!-- OFFEN: Start des Vergleichs samt Rueckholen von 3.827 Partiedateien aus der Sicherung, wartet auf Nutzer; Rezeptklasse und Ketten fuer g4-b23 bauen (par.6) -->
# Vorregistrierung: Self-Play ohne den Zusatzwert am Rundenende

**Angelegt 2026-12-28, VOR jedem Training und jeder Arena zu dieser Frage.** Anlass: mehr Partien je Rechenstunde.

## par.1 Bilanz: was dazu schon gemessen ist

Gesucht nach `bootstrap_value`, `TD_LAMBDA`, `MOSAIC_BOOTSTRAP_SOURCE`, `points_weight` in `evaluations/PREREG_*.md` und
`archive/history.md`. Eine Arena "mit gegen ohne `bootstrap_value`" habe ich dabei nicht gefunden.

| Messung | Ergebnis | Traegt fuer heute? |
| --- | --- | --- |
| TD_LAMBDA 0,3 / 0,5 / 0,7, v11 (`archive/history.md`, "TD_LAMBDA-Sweep (#72)", "td07-Arena-Test (#73)") | Policy-Verlust gleich (Spanne 0,005); 0,7 gegen die Heuristik 30:70, wie der Vorgaenger; 0,3 ohne Arena verworfen | kaum: damals im Ziel des Hauptwerts |
| TD_LAMBDA 0,7, v35-b14a (`PREREG_v35_window.md` par.19.4a) | kein Hebel | kaum: WDL-Kopf, andere Bootstrap-Quelle |
| Andere Quellen, v35-b03 bis b06 (ebd. par.12a, par.14) | schlugen den Vorgaenger v34-b01 (b03 58,6, b04 56,2 Prozent), ohne dass der Anteil der Quelle belegt ist; Standard blieb `bootstrap_value` | nein: aendern `values_wdl`, das der Margin-Kopf nicht liest |
| Horizont 3 statt 2 (`PREREG_bootstrap_horizon.md`) | schlechteres Ziel, 1,63-fache Kosten | nein: andere Frage |
| **Nebenkoepfe ganz aus, g3-b23 gegen g3-b18** (`PREREG_entity_aux_heads.md` par.7.8) | **-1,83 Punkte je Partie, z -3,02, 80 Bloecke; die Koepfe TRAGEN** | **ja:** sie sind der einzige Weg, auf dem der Wert heute wirkt |

Zwei Lehren aus der letzten Zeile: der Kanal ist nachweislich nuetzlich, und die Offline-Zahlen haben den Schaden nicht gezeigt
(Policy-Verlust ohne die Koepfe sogar 0,0013 bis 0,0019 nats tiefer, ebd. par.7.7). Entscheiden kann hier nur die Arena.

## par.2 Wer den Wert schreibt und liest (am Code geprueft 2026-12-28)

| Stelle | Rolle |
| --- | --- |
| `engine/src/self_play/game_loop.rs:572-576` | berechnet ihn am Ende der Runden 1 bis 4, in jeder Netz-Partie, ohne Schalter |
| `engine/src/self_play/label_sampling.rs`, `sample_bootstrap_label` | Aufruf, waehlt den Zufallsstrom |
| `engine/src/round_transition_deep.rs:796` | eine Runde netzgefuehrt durchspielen, Siegwahrscheinlichkeit beider Seiten |
| `engine/src/self_play/game_loop.rs:992` | schreibt das Feld in die Records der Runde |
| `engine/py/corpus_build.py:324-334` | EINZIGER Leser im Training: mischt ihn mit 0,5 in `values`, `points_forecast`, `opp_points_forecast` |
| `engine/py/corpus_build.py:341-390` | ebenso in `values_wdl` |
| `engine/src/self_play/tests.rs`, `tools/probes/selfplay_cost_profile.py`, `tools/probes/generation_probe_report.py` | Ausschlussliste eines Tests bzw. Kostenposten, lesen den Wert nicht |

- **Hauptwert:** `train_value_loss` (`engine/py/train_losses.py:311`) nimmt beim Margin-Kopf nur Endmarge, verbuchten Stand, Ausgang und
  Suchwert; `values` und `values_wdl` erreichen ihn nicht. Rundenbloecke: dort sind die Nebenkoepfe eingefroren (`tools/probes/round_block_probe.py:80`).
- **Nebenkoepfe:** `compose_loss` (`train_losses.py:365`) zaehlt `points` und `opp_points` mit je `points_weight`. Das Manifest von
  g4-b20s1 traegt `points_weight` null, also `POINTS_WEIGHT` 0,5 (`config.py:168`); Policy hat 1, Wert 0,2.
- **Im Spiel ohne Einfluss:** `points_utility_w` 0 und `score_utility_c` 0 (Manifest, `models/g4-b20s1.spec.json`). In `server.py` keine
  Anzeige aus diesen Koepfen gefunden. Ein Auswertungswerkzeug liest sie: `tools/arena_luck_correction.py` nimmt an, dass sie
  `tanh(Punkte/50)` ausgeben. Das stimmt mit dem Zusatzwert im Ziel fuer Runde 1 bis 4 nicht (par.3).
- **Zufall:** ohne `MOSAIC_LABEL_RNG_SPLIT` zoege die Berechnung aus dem Strom der Partie, und Weglassen wuerde spaetere Zuege aendern.
  Das g5-Rezept setzt `label_rng_split` true; dann hat sie einen eigenen Strom (`label_sampling.rs:90-92`), Weglassen sollte die Zuege
  nicht aendern (am Code gelesen, NICHT durch einen Bitvergleich belegt).

## par.3 Der Zusatzwert ist kein Beiwerk im Ziel, er IST weitgehend das Ziel

Sonde `tools/probes/points_target_bootstrap_share.py`, Artefakt `evaluations/artifacts/points_target_bootstrap_share_g4_nost.json`.
Grundmenge: alle 11.722.383 Trainingszeilen des Fensters von g4-b20; Einheit Zielwert von `points` je Zustand (tanh-Skala).

| Runde | n | Streuung mit | Streuung ohne | Mittel mit / ohne | Korrelation Ziel mit Zusatzwert |
| --- | --- | --- | --- | --- | --- |
| 1 | 2.058.565 | 0,238 | 0,140 | 0,41 / 0,80 | 0,956 |
| 2 | 2.465.250 | 0,288 | 0,141 | 0,41 / 0,80 | 0,972 |
| 3 | 2.612.094 | 0,354 | 0,141 | 0,40 / 0,80 | 0,982 |
| 4 | 2.556.461 | 0,418 | 0,138 | 0,38 / 0,80 | 0,988 |
| 5 | 2.030.013 | 0,139 | entfaellt | 0,80 | entfaellt |

**Lesart (HERLEITUNG):** in Runde 1 bis 4 lernen die "Punkte"-Koepfe heute vor allem die Siegwahrscheinlichkeit eine Runde spaeter, nicht
Punkte. Weglassen tauscht das Ziel also aus: reine Endpunkte mit einem Drittel (Runde 4) bis 59 Prozent (Runde 1) der Streuung. Der gemessene Nutzen der
Koepfe (-1,83 ohne sie) kann ganz oder teilweise an diesem Anteil haengen, oder an den Endpunkten; das ist nicht getrennt. Ein Schaden ist
ebenso plausibel wie ein Nutzen, eine Vorhersage traegt diese Prereg nicht.

## par.4 Was das Weglassen spart

- Profil `evaluations/artifacts/selfplay_cost_profile_g4cost_S.json` (50 Partien, 10 Threads, Netz g3-b31s1, Profil an): 160,2 von
  1.972,4 Thread-Sekunden = 8,1 Prozent, je Partie 3,2 von 39,4; bei 4,244 s Wanduhr je Partie rund 0,34 s.
- **g5 (HERLEITUNG):** 40.000 Partien zu 4,43 s und 10.000 mit vierfacher Suche zu 13,05 s (Probe-Chunks, `docs/measured_runtimes.md`) sind
  85,5 h Hauptmaschine. 50.000 x 0,34 s sind 4,8 h, also **rund 5,6 Prozent**. Annahme: gleiche Kosten beim Erzeuger g4-b20 und in der
  Vierfach-Klasse. Auf beide Maschinen verteilt (g5-Plan par.3: rund 34 h) waeren das knapp 2 h Wartezeit.
- Der Vergleich kostet rund 12 h (par.6) und macht sich ueber mehrere Generationen bezahlt, nicht in g5 allein.

## par.5 Vergleich

**Ein Arm: g4-b23sN (N = 1, 2) = g4-b20sN ohne den Zusatzwert im Ziel**, sonst gleich: Fenster `data/window_entity_g4_nost.txt`, Warmstart
g3-b31sN, 4 Epochen, Linien-Teile, Epochenwahl, Rundenbloecke. Bezug sind die vorhandenen Netze g4-b20s1 und s2; sie werden nicht neu trainiert.

- **Ausschalten ohne Codeaenderung:** `MOSAIC_TD_LAMBDA=1e-9`. Der Wert 0 ist gesperrt (`file_cache_key.py`, `td_lambda_from_env`; die
  dort genannte Division in `train.py` gibt es nicht mehr). Geprueft an zwei Dateien (2.081 und 2.071 Zeilen): gegen 0,5 aendern sich genau
  `values`, `values_wdl`, `points_forecast`, `opp_points_forecast`, die uebrigen 17 Felder sind gleich; gegen exakt 0 bleiben `points_forecast`
  und `opp_points_forecast` bitgleich, `values` und `values_wdl` weichen hoechstens 2e-9 ab.
- **Neuer Cache noetig:** der Wert steckt in den gespeicherten Zielen und in beiden Cache-Schluesseln (`file_cache_key.py:362`,
  `corpus_dataset.py:617`). Trainings- und Val-Cache werden neu gebaut.
- **Partien fehlen:** von 6.067 Trainingsdateien liegen 2.240 in `data/`; 3.827 wurden am 2026-12-28 nach Freigabe geloescht und sind im
  Snapshot `9a916abc` (`archive/history.md`). `train.py` und der Cache-Bau brechen ohne sie ab. Die 100 Val-Dateien liegen.
- **Bezug noch vergleichbar:** dieselben zwei Dateien, heute mit 0,5 gebaut, sind in allen 21 Feldern gleich den Zeilen im Cache von
  g4-b20. Dass das Training seit dem Rueckbau `bac61d70` gleiche Gewichte liefert, steht in dessen Commit-Text (drei Trainingsproben), hier nicht wiederholt.

## par.6 Ablauf und Kosten

| Schritt | Dauer | Quelle |
| --- | --- | --- |
| 3.827 Dateien aus dem Snapshot holen, Groessen pruefen | nicht gemessen | |
| Cache bauen (GEBREMST gemessen) | 8.186 s | `g4_b18_s1_chain_laufzeit.json`, Fenster aehnlicher Groesse |
| Training samt Rundenbloecken s1 / s2 (GEBREMST gemessen) | 14.857 / 13.203 s | `g4_b20_s{1,2}_chain_laufzeit.json` |
| zwei Arenen zu 200 Paaren | rund 2 x 4.000 s | `docs/measured_runtimes.md`, t178 / t179: 4.354 / 3.561 s |
| **Summe nacheinander** | **rund 44.000 s, 12,3 h** | |

1. Dateien zurueckholen. Kontrolle vor dem Training: je Klasse eine zurueckgeholte Datei mit 0,5 bauen, alle Felder gleich dem Cache von g4-b20.
2. Rezeptklasse b23 mit eigenem `env`-Eintrag und eigener `cache_file`; Kettenumgebung von `entity_g4_train.ps1` um den Knopf ergaenzen,
   Arena-Zelle b23 in `entity_g4_cell_arena.ps1`. Keine Aenderung an `train.py` oder der Engine.
3. Manifest-Abgleich gegen g4-b20sN: erlaubt sind Name, Cache, TD_LAMBDA, Commit, Engine-Version. Zeilenzahl muss 11.722.383 sein.
4. Arena: g4-b23sN gegen g4-b20sN, @400, 200 Paare je Seed, Block 5, feste Laenge, beide Seiten
   `S_envelope00.spec.json` (Form des Champions), Tags t180 / t181, Seeds 20261524 / 20261525 (gegreppt frei 2026-12-28).
5. Die zurueckgeholten Dateien und neuen Caches danach nur mit eigener Freigabe wieder entfernen.

## par.7 Entscheidungsregel (vor dem Lauf)

d = Margin g4-b23 minus g4-b20, Punkte je Partie, beide Seeds gepoolt (80 Bloecke). SE immer MIT Seed-Anteil:
`SE = sqrt(SE_Block^2 + 0,82/2)`, tau^2 0,82 aus `PREREG_arena_seed_variance.md` par.7. Untere Grenze U = d - 1,645 x SE (einseitig 95 Prozent).

**Schranke: 1,0 Punkte je Partie.** Begruendung: das Abschalten der ganzen Koepfe kostete 1,83; mehr als gut die Haelfte davon darf der
Verzicht nicht kosten. Das ist eine Setzung, keine Messung, und gilt mit der Freigabe des Nutzers.

| Ausgang | Folge |
| --- | --- |
| U > -1,0 | nicht unterlegen: Weglassen wird fuer die naechste Generation vorgeschlagen |
| d / SE <= -2 | Schaden: der Wert bleibt, Frage geschlossen |
| sonst | UNGEKLAERT: der Wert bleibt; "kein Unterschied gefunden" gilt ausdruecklich nicht als Freigabe |

Treffen die ersten beiden Zeilen zugleich zu (nur bei sehr kleinem SE moeglich), gilt "Schaden". Widersprechen sich die Seeds im
Vorzeichen um mehr als 3 Punkte, geht das Ergebnis vor jeder Folge an den Nutzer. Mitberichtet werden d mit SE ohne Seed-Anteil, jeder Seed
einzeln, die sechs Standard-Kennzahlen, Punkte je Runde und der Startspielerstein in Runde 1 (dort sass der Schaden von g3-b23). Policy-Verlust
und Wert-Brier auf dem g4-Val-Satz sind Nebenlesung; `points`-Verluste sind zwischen den Armen nicht vergleichbar, weil das Ziel wechselt.

**Wenn der Wert entfaellt:** ein Fenster mit alten Partien (mit Feld) und neuen (ohne) haette zwei verschiedene Ziele. Das Training braucht
dann fuer ALLE Partien den Knopf aus par.5. Die Engine-Aenderung ist ein eigener Schritt mit Bitvergleich der Zuege und Anker-Pruefung.

## par.8 Aufloesungsvermoegen (HERLEITUNG)

SE rund 0,91 (Block-Anteil 0,64, Seed-Anteil 0,64). Bestanden ist der Test erst ab d = +0,50: der Punktwert muss leicht positiv sein.

| wahrer Effekt von "ohne" | Test bestanden | Schaden erkannt |
| --- | --- | --- |
| +1,0 | 71 % | unter 1 % |
| 0 (gleich stark) | **29 %** | 2 % |
| -1,0 | 5 % | 18 % |
| -1,83 (wie ohne die Koepfe) | 1 % | 50 % |
| -3,0 | unter 1 % | 90 % |

- Sind beide Netze in Wahrheit gleich stark, endet der Versuch in rund sieben von zehn Faellen UNGEKLAERT.
- Mehr Partien helfen wenig: doppelte Arena senkt SE nur auf 0,78, weil der Seed-Anteil bleibt. Vier statt zwei Seeds je Arm braechten 0,64
  (dann 47 Prozent bei Gleichstand), verlangten aber auch neue Bezugsnetze, zusammen vier weitere Trainings und zwei weitere Arenen. Nicht geplant.
- Der Nutzen von rund 6 Prozent mehr Partien liegt sehr wahrscheinlich unter dieser Aufloesung. Gemessen ist nur, dass ein HALBES Fenster
  offline schlechter lernt (g4-Plan par.12f), nicht in Punkten.

## par.9 Was hier nicht geprueft wird

- **Ersatz statt Verzicht:** der Suchwert `root_q` liegt bereits im Record (71 Prozent der Zeilen in Runde 1 bis 4, Artefakt par.3) und kostet
  in der Erzeugung nichts. Ihn an die Stelle des Zusatzwerts zu setzen braucht einen kleinen Trainingsbaustein. Naheliegend, falls par.7
  "Schaden" oder "ungeklaert" ergibt; dann eigene Registrierung.
- Kuerzerer Horizont und eine schnellere Berechnung desselben Werts.
