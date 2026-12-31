<!-- STATUS: ENTSCHIEDEN | Frage: Wie holt die Entity-Erzeugung (g5) die meiste Staerke je Rechenstunde (Nutzer 2026-12-22, par.9a); was kosten ST und S, was ist einsparbar? | Beleg: Hebel 1 gemessen (par.2b): ST+S 7,58 gegen E 3,75 s je Partie (n 50 je Arm), Preis entsteht aus ST (+3,65 s), S +0,50 s, Verknuepfung -0,32 s; Hebel 2 und 3 fallen, Hebel 4 rund 5 Prozent; Arena ST gegen ohne ST: kein Spielnachweis, -0,44 (z -0,79, 80 Bloecke, par.2c), g4-Arenen ohne ST; **Korpus ohne ST traegt bei gleicher Rechenzeit, +2,73, z +4,9 (par.14, g4-b08)**; ENTSCHIEDEN 2026-12-25: Erzeugung ab g5 ohne ST, mit S -->
<!-- OFFEN: keine -->
# Erzeugungskosten der Entity-Linie: zurueck auf rund 4 s je Partie (muss VOR der g5-Erzeugung erledigt sein)

**Auftrag (Nutzer, ueber die Hauptsitzung, 2026-12-21):** Die Erzeugung kostet jetzt 8,27 s je Partie statt rund 3,5 s in g3.
Der Nutzer will zurueck auf rund 4 s. Diese Prereg registriert die Messung und die Hebel VOR dem Lauf. Sie aendert nichts an
der laufenden g4-Erzeugung (festes Rezept, kein Eingriff).

## par.1 Ausgangszahlen (REGEL 0: in dieser Sitzung geprueft, Pruefstelle dabei)

n, Grundmenge, Einheit je Zahl. "GEBREMST" = Nebenlast nicht ausgeschlossen.

| Zahl | n / Grundmenge / Einheit | Pruefstelle (gelesen 2026-12-21) | Vorbehalt |
| --- | --- | --- | --- |
| **8,275 s** je Partie, Wanduhr 413,7 s | 50 Partien, Policy-Probe-Chunk, 10 Threads, s je Partie = Wanduhr / Partien | `data/probe_g4_chunk/manifest_g3-b31s1-policy-probe_20261220_161242.json`, Feld `laufzeit` (Zeilen 490-498; `partien` 50, `zuege` 10.282) | `docs/measured_runtimes.md` Zeile 672 nennt den Lauf "HAUPTMASCHINE EXKLUSIV"; das ist dort Angabe, im Manifest steht dazu nichts (ungeprueft) |
| **4,155 s** je Verlauf, Wanduhr 415,5 s | 100 Verlaeufe (50 Hauptpartien + 50 Ausfluege, Zeile 673 der Kostentabelle), Spec `g3-b31s1_st_onepass`, 10 Threads | `data/probe_g4_chunk_onepass/manifest_g3-b31s1-excursion-onepass-probe_20261220_164724.json` Zeilen 514-522 (`partien` 100, `zuege` 17.486) | "moeglicherweise GEBREMST" laut Kostentabelle; die Einheit ist Verlauf, NICHT Hauptpartie (je Hauptpartie samt Ausflug 8,31 s, derselbe Lauf) |
| 3,48 s je Partie (g3-Erzeugung); E 3,24, Z 4,89, **S 4,36** s | g3 Erzeugung; E/Z/S je 100 Partien gleicher Seeds, 10 Threads, Thread-s je Partie aus Profil n 50 | `evaluations/PREREG_entity_g4_experiment_plan.md` par.4b ERGEBNIS (Tabelle um Zeile 225-233; "3,48" um Zeile 205) | Arme dort OHNE ST; Mehrpreis S minus E laut dort 13,0 Thread-s je Partie, 1,2 Prozent ausserhalb der Suche |
| ST in der Arena t76/t77: Aufzaehlung plus Abschluss-Bewertung **5,7 / 6,5 s** von **13,4 / 12,4 s** je Partie | 400 Partien je Seed, 14 Threads, ST nur Seite B, ohne S | `evaluations/PREREG_entity_net_tiling.md` um Zeile 768-776 | GEBREMST (GPU-Training daneben); Arena, keine Erzeugungsform |
| F6: "Mit Loeser ohne ST" gegen "ohne Loeser mit ST" nie in EINER Messung gegenuebergestellt | , | `PREREG_entity_net_tiling.md` um Zeile 2561 (F6) | Loeser 24,4 Prozent der Thread-Zeit (g3-b18s1, n 50, GEBREMST); ST Faktor 1,18 bis 1,52 aus drei verschiedenen Messungen |

**Was die Zahlen zusammen zeigen (HERLEITUNG, ungeprueft als Aussage ueber die Ursache):** ST+S (8,28) liegt ueber der Summe
der Einzelaufschlaege (E 3,24; S ohne ST 4,36, also +1,1; ST einpass 4,155 je Verlauf, also etwa +0,9 gegen E, falls Verlauf
und Hauptpartie vergleichbar waeren). Die Summe E + 1,1 + 0,9 waere rund 5,3 s. Der Rest (rund 3 s) wuerde zur
Verknuepfung passen: bei S bekommt JEDER Abschluss an einem Tiling-Blatt einen zweiten Netzaufruf
(`eval_states_as_leaves`, `need_other_pass`-Zweig, `engine/src/net_mcts/tiling_leaf.rs` um Zeile 360-395). Die Rechnung
mischt Einheiten (Verlauf / Hauptpartie) und Lastbedingungen und ist **kein Beleg**; sie begruendet nur, warum Hebel 1 die
vier Arme in EINER Messung fahren muss.

**Code-Orte (gelesen):**
- `apply_tiling_leaf_enumeration` (`tiling_leaf.rs` um Zeile 240-300): zaehlt an jedem Grenzknoten R1-R4 mit
  `enumerate_tiling_completions` alle Abschluesse auf und bewertet sie ueber `eval_states_as_leaves`. Ein Cache der
  Aufzaehlung oder eine Deduplizierung der Endzustaende gibt es dort NICHT (grep nach dedup/doppelt/identisch: kein Treffer).
- Netz-Zeilen je Grenzknoten = Zahl der Abschluesse (bei S doppelt); Zaehler `completions`, `arrivals`, `nodes`,
  `fallback_budget`, `enum_us`, `eval_us` je Runde existieren (`TilingLeafRound`, `tiling_leaf.rs` um Zeile 63-91), ebenso die
  Logzeile `[tiling_st]` (um Zeile 142-193).
- Aufrufstelle `engine/src/net_mcts/node.rs:570`. Loeserfreie Eingaenge: `engine/src/features.rs:1575` und `:1831`, beide
  hinter `if solver_inputs`; sie sparen weniger, als ST und S kosten (Aussage der Hauptsitzung, hier nicht nachgemessen).
- Vorbild fuer einen Cache: `MOSAIC_TILING_CACHE` (`engine/src/tiling_solver.rs` um Zeile 486-560): thread-lokal, Schluessel
  `tiling_key`, Standard AN seit 2026-08-05, damals bitgleich und -20,1 Prozent Wanduhr (Kommentar dort, 30 Partien).
- Spec `models/g3-b31s1_st.spec.json`: `tiling_leaf_enumeration` 1, `tiling_leaf_round5` 1, `two_pass_symmetric` 1;
  `g3-b31s1_st_onepass.spec.json` hat `two_pass_symmetric` nicht (der Einpass-Arm).

**Zielgroesse (Nutzer 2026-12-21: "Ziel ist pro Hauptpartie"): rund 4 s Wanduhr je HAUPTPARTIE (ohne Ausflug), 10 Threads,
Erzeugungsform.** Bezugswert ist damit 8,275 s (Policy-Chunk, Einheit Partie); die 4,155 s des Einpass-Ausflugs sind je Verlauf
und KEIN Vergleichswert fuer das Ziel. Hebel 1 misst die Hauptpartie; der eine Arm mit Ausflug (par.2 Nr. 1) dient nur der
Umrechnung auf die Erzeugungskosten samt Ausflug.

## par.2 Hebel 1: Profil-Chunk in vier Armen (registrierte Messung VOR jedem Umbau; zugleich F6)

**Arme** (gleiches Netz g3-b31s1, gleiche Seeds, Erzeugungsform `models/entity_g4_generation.recipe.json`, Klasse Policy):

| Arm | Spec | ST | S |
| --- | --- | --- | --- |
| E | `g3-b31s1.spec.json` | aus | aus |
| ST | `g3-b31s1_st_onepass.spec.json` | an | aus |
| S | E plus `two_pass_symmetric` 1 (Spec-Variante, zu bauen oder per Env; vorher pruefen, ob die Spec ihn traegt) | aus | an |
| ST+S | `g3-b31s1_st.spec.json` | an | an |

**Werkzeug:** `tools/probes/selfplay_cost_profile.py` (gelesen: fuehrt Netz-Self-Play im selben Prozess aus,
`MOSAIC_PROFILE_SELFPLAY=1`, Optionen `--model --spec --label --games --chunk --threads --sims --seed --native --env
--dump-records`; Profilzaehler summieren Nanosekunden JE THREAD, Anteile beziehen sich auf `total_selfplay_ns`). Es druckt
`[tiling_st]` nicht selbst; die Zaehler kommen aus `take_tiling_leaf_diag` bzw. der Logzeile (ob das Werkzeug sie schon
ausgibt: beim Bau pruefen; sonst `tools/probes/tiling_st_cost_from_arena.py` als Vorbild, das sie aus den Arena-Logs liest).
Spec je Arm per `--spec`, Rezept-Env wie im Kopf des Werkzeugs (`RECIPE_ENV`); es MUSS dem Erzeugungsrezept g4 entsprechen
(`MOSAIC_ENTITY_NATIVE` wie in g4 gesetzt; prueft der Bau gegen das Manifest).

**Messgroessen, je Arm (Grundmenge: die Partien des Arms; n je Arm 50 Partien Policy, Seeds gleich):**
1. Wanduhr s je Partie (Wanduhr / Partien, 10 Threads); Einheit Hauptpartie, ohne Ausflug-Klasse. Zusaetzlich EIN Arm
   (ST+S) mit Ausflug-Klasse, damit Partie und Verlauf aufeinander abbildbar sind.
2. Thread-s je Partie aus dem Profil (`total_selfplay_ns` / Partien) und die Aufteilung in Features, Netz-Aufrufe,
   Aufzaehlung (`enum_us`) und Abschluss-Bewertung (`eval_us`).
3. `[tiling_st]`-Zaehler je Runde (Grundmenge: Grenzknoten bzw. Suchen mit Seite ST an): Ankunftsquote
   (`arrivals` / `sims`), Abschluesse je Blatt (`completions` / `nodes`), Budget-Rueckfaelle (`fallback_budget`), Rueckfaelle
   leer/Netz.
4. **NEU, Bau-Vorstufe (Zaehler existieren nicht, grep 2026-12-21):**
   a. **Dubletten-Anteil:** unter den Abschluessen EINES Blatts der Anteil Endzustaende, deren Bewertungseingabe (Features
      des Endzustands, ersatzweise Hash des Endzustands ohne Verlaufsfelder) schon unter den Abschluessen desselben Blatts
      vorkommt. Grundmenge: Abschluesse aller Blaetter R1-R4; Einheit Prozent der Abschluesse.
   b. **Grenzzustand-Wiederkehr:** wie oft derselbe Tiling-Grenzzustand (Schluessel wie `tiling_key`, plus
      Spielerseite und Runde) INNERHALB einer Suche erneut aufgezaehlt wird. Grundmenge: Aufzaehlungen (`nodes`) je Suche;
      Einheit Wiederholungen je Suche und Anteil der Aufzaehlungen, die Wiederholung sind. Nur zaehlen, keine Wirkung.
   Beide Zaehler hinter einem Env-Knopf (Vorbild `MOSAIC_TILING_CACHE_STATS`), aus = bitgleich (Zeile 1 des Knopfs, keine
   Zaehlung) und nach dem Baustein-Prinzip in einem eigenen Rust-Modul (par.10).
5. Differenzen zu E: Mehrpreis je Arm in s und in Prozent, und der VERKNUEPFUNGSTERM
   `(ST+S) - E - (ST - E) - (S - E)` in s je Partie (Wanduhr) und in Thread-s.

**Das ist die F6-Messung** (`PREREG_entity_net_tiling.md`, F6): sie stellt ST-Kosten und S-Kosten in EINER Messung
gegenueber. Ein Loeser-Arm gehoert NICHT dazu (g3-b31s1 hat keine Loeser-Eingaenge, es gibt dafuer kein Netz in
derselben Linie); F6 wird damit nur teilweise beantwortet (ST-Preis gegen S-Preis in der Erzeugungsform), die
Loeser-Gegenuebersicht bleibt offen (HERLEITUNG; kein Netz der Linie mit Loeser-Eingaengen und ST ist hier geprueft).

**Exklusivitaet (CLAUDE.md "Messungen laufen EXKLUSIV"):** Das Ergebnis ist eine Laufzeit-PLANUNGSGROESSE, also exklusiv,
ohne GPU-Training und ohne Fremdlast; Fremdlast waehrend eines Arms macht den Arm GEBREMST und ungueltig als Verhaeltnis.
Arme laufen nacheinander in EINER Kette mit Statusdatei und Fortschrittszaehler (`flush=True`), ohne Pipe.
`laufzeit`-Block im Artefakt (`wanduhr_s`, `cpu_s`, `threads`, `s_je_partie`).

**Kosten (HERLEITUNG, nicht gemessen):** aus `docs/measured_runtimes.md` Zeile 672/673: ein Chunk zu 50 Partien ST+S
rund 415 s, Einpass-Chunk (100 Verlaeufe) 415,5 s. Vier Arme je 50 Partien: E rund 3,24 x 50 = 162 s, ST rund 4,2 x 50 =
210 s, S rund 4,4 x 50 = 218 s, ST+S 8,28 x 50 = 414 s, Summe rund 1.000 s = **rund 17 Minuten reine Laufzeit**, dazu
Profil-Aufschlag (Profil-Lauf in par.4b lief mit n 50; Aufschlag nicht gemessen, geschaetzt +20 bis 30 Prozent) und ein
Arm mit Ausflug (rund 415 s). Rechnung **rund 30 bis 40 Minuten** insgesamt, exklusiv.

## par.2a Bauform des Profil-Laufs (registriert 2026-12-22 VOR dem Lauf)

- **Kette** `tools/chains/entity_generation_cost_profile.ps1`, Statusdatei `logs/entity_generation_cost_profile.status`;
  `selfplay_cost_profile.py --native`, Netz `models/alphazero_g3-b31s1_moments_leafeu.onnx`, 50 Partien je Arm in EINEM
  Aufruf, 10 Threads, Seed 20400000 (gleich dem ersten Chunk der g4-Klasse s1-policy).
- **Env-Abgleich gegen das Manifest** (`data/manifest_g3-b31s1-policy_20261221_133612.json`, Feld `engine_config`):
  `RECIPE_ENV` des Werkzeugs plus `MOSAIC_ENTITY_NATIVE` 1 und `MOSAIC_SINGLE_PASS_OTHER_VAL` 0 ergibt dieselbe
  `engine_config` bis auf `record_played_action`; die Kette setzt `MOSAIC_RECORD_PLAYED_ACTION` 1 dazu (2026-12-22 geprueft).
- **Arme:** E `g3-b31s1.spec.json`; ST `g3-b31s1_st_onepass.spec.json`; S `g3-b31s1_s.spec.json` (neu: E plus
  `two_pass_symmetric` 1, sonst gleich, geprueft); ST+S `g3-b31s1_st.spec.json`. Alle mit zwei Paessen
  (`single_pass_other_val` 0), so dass nur ST und S wechseln.
- **Zaehler par.2 Nr. 4** (Knopf `MOSAIC_TILING_DUP_STATS`, aus = bitgleich zu belegen) laufen in einem FUENFTEN Lauf ST+S,
  nicht in den Zeitarmen; dessen Wanduhr gegen ST+S ist zugleich der Zaehler-Aufschlag.
- **Abweichung von par.2 Nr. 1:** kein eigener Arm mit Ausflug-Klasse. Das Werkzeug spielt immer mit Root-Noise, die
  Ausflug-Klasse der g4-Erzeugung ohne; die Abbildung Partie gegen Verlauf kommt aus dem fertigen Seed-1-Lauf
  (`data/manifest_g3-b31s1-excursion_20261222_112303.json`, Feld `laufzeit`).
- **Voraussetzung:** das installierte Wheel ist per `tools/chains/entity_g4_wheel_bitcheck.ps1`-Form (beide Klassen, 50
  Partien, gegen die Probe-Chunks) bitgleich zur g4-Erzeugung; sonst kein Start.

## par.2b ERGEBNIS Hebel 1 (Profil-Lauf 2026-12-22, exklusiv)

Lauf `tools/chains/entity_generation_cost_profile.ps1` 20:33-21:01, Bauform par.2a, Wheel mit Zaehler-Knopf (Bitgleich beider
g4-Klassen gegen die Probe-Chunks GLEICH, 10.282/10.282 und 17.486/17.486 Records; Anker-Drift `hv1_wega` gruen). Grundmenge je
Arm: 50 Partien Policy-Form, Seed 20400000, 10 Threads, Hauptmaschine; Profil an (Profil-Aufschlag nicht getrennt). Artefakte
`evaluations/artifacts/selfplay_cost_profile_g4cost_{E,ST,S,STS,STS_dupstats}.json`.

| Arm | Wanduhr s je Partie | Thread-s je Partie | Netz-Zeilen je Partie | us je Netz-Zeile | Netz Thread-s | Suche eigen | Merkmalsbau |
| --- | --- | --- | --- | --- | --- | --- | --- |
| E | 3,747 | 35,61 | 98.800 | 271 | 26,79 | 3,25 | 1,95 |
| ST | 7,398 | 68,97 | 147.098 | 325 | 47,76 | 11,10 | 6,75 |
| S | 4,244 | 39,45 | 97.745 | 299 | 29,24 | 3,90 | 2,56 |
| ST+S | 7,577 | 70,74 | 136.646 | 352 | 48,10 | 12,30 | 7,09 |

1. **Mehrpreis gegen E (Wanduhr, s je Hauptpartie):** ST+S +3,83 s (+102 Prozent), ST allein +3,65 s (+97 Prozent), S allein
   +0,50 s (+13 Prozent). **Verknuepfungsterm** `(ST+S) - E - (ST - E) - (S - E)` = **-0,32 s** Wanduhr, -2,07 Thread-s: klein
   und negativ. Der Preis entsteht aus ST, nicht aus ST x S (par.9: die Reihenfolge-Regel "Term gross" greift NICHT).
   S kostet oben auf ST nur 0,18 s (7,577 - 7,398). Je Arm EIN Lauf zu 50 Partien; eine Streuung je Arm ist nicht gemessen,
   die Differenzen unter rund 0,3 s sind darum nur Groessenordnung (Markierung: kein Konfidenzintervall).
2. **Woraus der ST-Preis besteht (Thread-s je Partie, ST minus E, zusammen +33,4):** Netz +20,97 (Zeilen +49 Prozent, Kosten je
   Zeile +20 Prozent bei groesseren Stapeln, 2,78 gegen 1,95 Zeilen je Aufruf), Suche eigen +7,85 (darin die Aufzaehlung),
   Merkmalsbau +4,80. Loeser und Rundenuebergang unveraendert.
3. **Zaehler par.2 Nr. 4 (fuenfter Lauf ST+S, Knopf an; Records 10.282 und Punkte 66,59 / Margin 17,02 gleich dem Zeitarm):**
   a. Dubletten: 0 von 1.146.216 Abschluessen. Der Zaehler nutzt denselben `CompletionKey`, auf dem die Aufzaehlung schon
      dedupliziert; 0 ist darum per Bau und nur Plausibilitaet, kein unabhaengiges Mass gleicher Netz-Eingaben (par.4 KORREKTUR).
   b. Wiederkehr: 7.223 Suchen, 29.531 Aufzaehlungen R1-R4, davon 13.669 Wiederholung = **46,3 Prozent** (je Runde 43-52
      Prozent), 1,89 Wiederholungen je Suche. Schluessel (`tiling_key`, Seite, Runde), 64-bit gehasht.
   c. Aufschlag des Knopfs: 10,83 gegen 7,58 s je Partie; auch die Netz-Kosten je Aufruf stiegen um 38 Prozent, die der
      Zaehler nicht beruehrt. Ursache nicht getrennt (Fremdlast im letzten Arm nicht ausgeschlossen); fuer die Zaehlwerte egal.
4. **Was par.2 Nr. 2/3 NICHT liefert:** `enum_us`, `eval_us` und die `[tiling_st]`-Zaehler. Grund im Code: der Self-Play-Pfad
   liest die Zaehler je Partie aus und verwirft sie (`engine/src/self_play/game_loop.rs` um Zeile 1035, Logzeile nur im
   Arena-Pfad, `if !recording`). Die Kette hat das nicht vorab geprueft (par.2 verlangte die Pruefung beim Bau).
5. **Lohnschwellen par.9 (Bezug Mehrpreis 3,83 s bzw. 35,1 Thread-s):**
   - Hebel 2: **faellt** (Dubletten per Bau 0, par.4 KORREKTUR).
   - Hebel 3: Obergrenze, weil `enum_us` fehlt: Wiederkehr 46,3 Prozent mal "Suche eigen"-Zuwachs 9,05 Thread-s (ST+S minus E,
     enthaelt die Aufzaehlung) = hoechstens 4,2 Thread-s = **hoechstens rund 12 Prozent** des Mehrpreises (HERLEITUNG). Liegt
     damit unter der Bauschwelle 15 Prozent; ob unter 5 Prozent (faellt) oder dazwischen (Nutzer-Entscheid), entscheidet erst
     ein gemessenes `enum_us`.
   - Hebel 4 (zweiter Pass an den Abschluessen): S kostet oben auf ST 0,18 s = rund 5 Prozent des Mehrpreises; mehr kann
     Hebel 4 nicht sparen (HERLEITUNG aus Nr. 1, eine Messung je Arm). An der Grenze zum Fallen; eine Arena dafuer lohnt nicht.
   - Damit traegt nur noch **Hebel 5** (weniger Abschluesse bewerten) den Preis an seiner Quelle: die Netz-Zeilen der
     Abschluesse (Nr. 2). Ziel 4,5 s verlangt -3,08 s von 7,58 s, also rund 80 Prozent des Mehrpreises; die bitgleichen Hebel
     reichen nach Nr. 5 NICHT (par.9 letzter Punkt: Frage geht an den Nutzer, sobald Hebel 5 gemessen oder gefallen ist).
   - Nicht vorregistriert, nur als Vorschlag: bei 46 Prozent Wiederkehr koennte ein Cache auch der NETZ-Bewertung der
     Abschluesse je Suche mehr sparen als Hebel 3 (Obergrenze 46 Prozent von 21 Netz-Thread-s). Voraussetzung ungeprueft:
     `tiling_key` muesste alles tragen, was die Netz-Eingaben der Abschluesse bestimmt; das ist NICHT gelesen.
6. **Bezug zum Kopf:** ST+S hier 7,58 s je Partie gegen 8,275 s des g4-Probe-Chunks (gleiche Spec, Erzeugungsform ueber
   `self_play.py`); Werkzeug und Lastlage unterscheiden sich, der Kopf nennt fortan den Profilwert.
7. **NACHTRAG 2026-12-22 (Zaehler-Auslese im Self-Play gebaut, `engine/src/tiling_leaf_totals.rs`, sammelt nur bei
   `MOSAIC_PROFILE_SELFPLAY` 1; Bitgleich policy 10.282/10.282 Records GLEICH; Arme ST und ST+S neu, je 50 Partien, Records
   und Punkte gleich den Zeitarmen oben).** Aufzaehlung (`enum_us`) je Partie, beide Seiten zusammen, Thread-s: ST-Arm R1-R4
   1,82, R5 (H2) 2,12; Abschluss-Bewertung (`eval_us`) R1-R4 14,2. Abschluesse R1-R4 rund 11.750 je Seite und Partie,
   Ankunftsquote 15,8 Prozent der Sims, Budget-Rueckfaelle 351 / 172 in 50 Partien. **Hebel 3** (Wiederkehr mal
   `enum_us`): R1-R4 0,463 x 1,82 = 0,84, mit R5 (Wiederkehr dort 39 Prozent) 0,84 + 0,83 = 1,67 Thread-s = **rund 2 bis 5
   Prozent** des Mehrpreises (35,1 Thread-s): **faellt** nach par.9 (unter 5 Prozent; mit R5 an der Grenze, Rueckstellung
   bis par.2c). Der ST-Preis sitzt in der Netz-Bewertung der Abschluesse (`eval_us` 14,2 von 33,4 Thread-s Mehrpreis ST).
   Wanduhr: ST 7,49 s (vorher 7,40), ST+S 9,43 s (vorher 7,58); der zweite ST+S-Lauf ist wie der Zaehler-Lauf langsamer, die
   Ursache ist nicht getrennt (beide Male der letzte Arm der Folge); Wanduhren dieser beiden Laeufe nicht als Planungsgroesse.
   Artefakte `selfplay_cost_profile_g4cost_{ST,STS}_leaftotals.json`, `g4_wheel_bitcheck_leaftotals_policy.json`.

## par.2c Arena: traegt ST im Spiel seinen Preis? (registriert 2026-12-22 VOR Bau und Lauf)

Anlass (Nutzer 2026-12-22 zu par.2b: *"ist die frage ob st soviel mehr bringt. insbesondere für die erzeugung."*, auf den
Vorschlag einer gepaarten Arena: *"dafür brauchst keine eigene prereg"*). Messlage vorher (`PREREG_entity_net_tiling.md`):
ST gegen ohne ST nur ungepaart (g3-b14 +0,46, SE 1,03, par.4i-f; g3-b20 rund +2,5, SE rund 1,0, Herleitung), H2 (ST in
Runde 5) +0,52 (z 2,93, par.4i-h-5); eine gepaarte Arena desselben Netzes mit und ohne ST ist nicht beauftragt worden
(dort Zeile 747). S dagegen: +5,66 je Partie (Kopf dort) bei +0,50 s Preis (par.2b).

- **Aufbau:** dasselbe Netz auf beiden Seiten, g3-b31sN (N = 1, 2; Momente-ONNX `alphazero_g3-b31sN_moments_leafeu.onnx`,
  wie die g4-Erzeugung). Seite A = Arm S (Spec `g3-b31sN_s.spec.json`: Basis-Spec plus `two_pass_symmetric` 1, fuer N = 2
  neu, Basis-Specs s1/s2 inhaltsgleich, geprueft), Seite B = Arm ST+S (`g3-b31sN_st.spec.json`, mit H2). Beide Seiten
  `single_pass_other_val` 0. 200 Paare @400, Block 5, nativ, sequential, `--log-games`, sechs Kennzahlen plus Runden und
  Chips; Aufbau wie die S-Arena t108/t109 (Kette `entity_g3_b30_s_arena.ps1` aus `9427b460^`, neu als
  `tools/chains/entity_g3_b31_st_arena.ps1`). Tags t112 (Seed 1) / t113 (Seed 2), gegreppt frei; Arena-Seeds 20261433/34.
- **Messgroesse:** Margin B minus A je Partie, gepoolt 80 Bloecke ueber beide Seeds, Block-SE, z. Dazu Netto je Runde und
  die `[tiling_st]`-Zaehler der Seite B (liefern auch `enum_us` im Arena-Pfad, par.2b Nr. 4).
- **Leseregel (ENTSCHIEDEN, Nutzer 2026-12-22: *"Ja, wie vorgeschlagen"*):** z >= 2: ST traegt im Spiel; dann entscheidet der
  Korpus-Vergleich par.14 bei gleicher Rechenzeit, ob ST in der Erzeugung bleibt, und Hebel 3/5 bleiben im Spiel.
  z < 2: kein Spielnachweis fuer ST; ST wird fuer die g5-Erzeugung Kandidat zum Weglassen (Preis 3,34 s je Partie, 7,58
  gegen 4,24 s, par.2b), Hebel 3 bis 5 werden dann gegenstandslos; endgueltig ueber par.14, weil ST an der Tiling-Grenze
  bessere Lernziele liefern kann, ohne die Spielstaerke zu heben (HERLEITUNG). z <= -2: ST schadet im Spiel.
- **Zusatz Spielform (ENTSCHIEDEN, Nutzer 2026-12-22: *"In der arena verlieren wir wirklich zeit"*, *"Du kannst ja st in
  der Champion spec für die gui lassen. Dort schmerzt die Laufzeit nicht"*, *"Ja trag es ein"*):** bei z < 2 laufen schon
  die g4-Arenen und das g4-Gating ohne ST (Arm S), nicht erst ab g5. Die g4-Erzeugung bleibt fuer Seed 2 unveraendert
  (beide Seeds dasselbe Rezept). Die GUI-Champion-Spec darf ST behalten; die Elo-Zahl des Champions misst dann die Form
  ohne ST, die GUI spielt die Form mit ST (bei z nahe 0 vernachlaessigbar). Bei z <= -2 faellt ST auch aus der GUI-Spec.
  Bauform der GUI geprueft 2026-12-22: `server.py` nimmt den Champion aus `models/champion.txt` (heute
  `g3-b18s2_leafeu`) und die Spec ueber `champion_gui_spec.find_champion_spec`: zuerst `models/<name>.spec.json` (auch
  ohne Endung `_leafeu`), sonst `models/frozen_champions/<name>/spec.json`. `tiling_leaf_enumeration` und
  `tiling_leaf_round5` stehen in `SIDE_FIELDS` und nicht in `GUI_UNWIRED`; geladen werden sie per
  `PyGame.load_search_spec` (`engine/src/py.rs`), die GUI-Suche reicht `self.search_config` durch (Aufrufe dort) bis
  `apply_tiling_leaf_enumeration` (`net_mcts/node.rs`). Folge: eine GUI-Spec mit ST braucht eine EIGENE Datei
  `models/<champion>.spec.json` mit ST, getrennt von der Arena-Spec; die Arena-Ketten muessen dann ausdruecklich die
  Spec ohne ST nennen. Der heutige GUI-Champion `g3-b18s2` hat in `models/g3-b18s2.spec.json` kein ST-Feld, spielt also
  ohne ST.
  **Umgesetzt 2026-12-24** (Nutzer: *"fürs gui lass mit st spielen. für alles andere ohne st"*): die GUI-Spec heisst
  `models/<ONNX-Stamm>.spec.json` MIT Endung `_leafeu` (`find_champion_spec` sucht sie zuerst), die Arena-Spec ohne
  Endung bleibt ohne ST. Erste Datei: `models/g3-b18s2_leafeu.spec.json` = `models/g3-b18s2.spec.json` plus
  `tiling_leaf_enumeration` 1 und `tiling_leaf_round5` 1. Die Spielstaerke von g3-b18 mit ST ist nicht gemessen
  (par.2c mass g3-b31).
- **Kosten (HERLEITUNG):** t108 11,26 s je Partie (4.502 s fuer 400 Partien, 14 Threads, S auf einer Seite); mit ST auf
  einer Seite aehnlich, rund 1,3 h je Seed, rund 2,5 h fuer beide, exklusiv auf der Hauptmaschine oder ein Seed auf der
  Zweitmaschine nach Seed 2. Laufzeit ins Artefakt.

**Nachtrag 2026-12-31: gilt nur fuer g3-b31. Am g4-b20 traegt ST im Spiel (+1,51, z 3,2; `PREREG_tiling_leaf_g4.md` par.5); der Entscheid zur Erzeugung bleibt.**

**ERGEBNIS par.2c (2026-12-23): ST traegt im Spiel NICHT, z -0,79.** Gelesen aus `per_pair_scores` von
`evaluations/artifacts/g3_b31st_t11{2,3}_p2_g3-b31s{1,2}_STS_vs_g3-b31s{1,2}_S_s2026143{3,4}_fixed200.json`; Margin je Paar
= (b_score - a_score) / 2, Bloecke zu 5 Paaren. Grundmenge je Seed 200 Paare = 400 Partien = 40 Bloecke; Einheit Punkte je
Partie, ST+S (B) minus S (A).

| | Margin B - A | SE (Block) | z | Siege B : A |
| --- | --- | --- | --- | --- |
| Seed 1 (t112, 40 Bloecke) | +0,20 | 0,80 | +0,25 | 213 : 187 |
| Seed 2 (t113, 40 Bloecke) | -1,09 | 0,78 | -1,39 | 201 : 199 |
| **gepoolt (80 Bloecke)** | **-0,44** | 0,56 | **-0,79** | 414 : 386 |

95-%-KI gepoolt -1,54 bis +0,66. Nach der Leseregel oben: z < 2, kein Spielnachweis fuer ST; auch nicht z <= -2. Folge nach
dem Zusatz Spielform: die g4-Arenen und das g4-Gating laufen ohne ST (Arm S); die GUI-Spec darf ST behalten. Fuer die
ERZEUGUNG entscheidet par.14 (Nutzer 2026-12-23: *"Lass es mal drinnen. Wir haben eh noch andere self plays für weg c und
Ausflug zu fahren. Wenn es nicht trägt, fällt es mal aus den arena spielen raus"*); Hebel 3 bis 5 ruhen bis dahin.

Einordnung (Nutzer 2026-12-23, Vergleich mit dem Generationsschritt): der saubere Schritt g3-b01 (alle Planfaktoren aus,
Rezept des Erzeugers) gegen den Erzeuger g2-b87 liegt bei +5,00 (SE 0,45, z +11,0; 160 Bloecke = 800 Paare, Punkte je Partie,
selbst nachgerechnet aus `plan_t_t34`/`t42_p2_g3-b01sN_vs_g2-b87sN_*`; Specs beider Seiten Feld fuer Feld gleich, Seed 1 an den
Arena-Kopien, Seed 2 an den Quell-Specs in `models/` geprueft). ST kostet in der Erzeugung 3,34 s je Partie (par.2b).

**Sechs Kennzahlen** (je Seite gemittelt ueber beide Seeds, 400 Partien je Seite und Seed; aus `*_columns.json`, Felder
`kennzahlen_mittel`; Plattenpunkte aus `*_plate_points.json`, `je_kriterium`; Differenz ST+S minus S):
- Reihen: volle Zeilen 0,221 gegen 0,199 (-0,02), Zeilenfuellung 18,80 gegen 18,70 (-0,10), lange Reihen vollendet 3,03 gegen
  3,03.
- Spalten: volle 1,274 gegen 1,275, maximale Hoehe 5,83 gegen 5,81, >= 4 2,38 gegen 2,38, >= 3 3,38 gegen 3,36.
- Strafleiste: 8,02 gegen 8,35 (+0,33 Strafpunkte bei ST).
- Plattenpunkte je Kriterium (Punkte je Partie): Diagonale +0,14, Vertikale +0,18, Farbenreiche +0,01, Horizontale -0,14,
  Eckplatten -0,19, Mehrfarbige -0,08, Aeussere -0,17, Spezialfelder -0,26 (Feldwert dort negativ, -8,62 gegen -8,88;
  Vorzeichenkonvention des Werkzeugs nicht nachgeprueft). Summe Platten -0,17.
- Eigene Punkte: S 69,34, ST+S 68,89.
- Margin: siehe Tabelle.

Kein Kennzahlen-Unterschied ist groesser als sein Rauschen auffaellig; das Bild ist "gleich stark" (HERLEITUNG ohne
Einzeltests).

**ST-Zaehler im Arena-Pfad** (Seite B, `*_st_counters.json`, je Seed 400 Partien): Ankunftsquote 0,160 / 0,159, Abschluesse je
Suche 142 / 143, Argmax-Abweichung 0,24 / 0,22, Rueckfaelle Budget 1.332 / 1.278; Aufzaehlung 0,71 / 0,69 s und
Abschluss-Bewertung 4,63 / 4,42 s je Partie (Summe ueber die Suchen der Partie, Thread-Zeit).

**Laufzeit:** t112 4.253 s Wanduhr, 10,63 s je Partie; t113 4.272 s, 10,68 s je Partie; 14 Threads, sequential. t113 GEBREMST:
ein Commit einer Parallelsitzung lief rund 3 s daneben (00:24:20 bis 00:24:23).

## par.3 Reihenfolge und Voraussetzung

- **Frueheste Ausfuehrung: NACH der g4-Erzeugung** (Seed 1 laeuft exklusiv; kein Eingriff). Bis dahin ist nur Lesen und
  Schreiben dieser Datei erlaubt (und der Bau von Zaehlern, falls er keine Rechenlast neben der Erzeugung macht; Build ist
  Nebenlast, siehe CLAUDE.md, also ebenfalls erst danach).
- Bau-Vorstufe (par.2 Nr. 4) vor Hebel 1; Hebel 2 bis 5 erst NACH Hebel 1, weil dessen Zahlen ihre Reihenfolge und
  Schwellen bestimmen (par.9).
- Kein Hebel wird in die laufende g4-Linie eingebaut; Ziel ist g5. Die g4-Erzeugung bleibt mit festem Rezept (par.11d des
  g4-Plans).

## par.4 Hebel 2: gleiche Endzustaende nur einmal bewerten

**Idee:** Unter den Abschluessen eines Blatts (`enumeration.completions`) dieselben Endzustaende (genauer: dieselben Netz-
Eingaben) nur einmal durch `eval_states_as_leaves` schicken, die Bewertung auf die Dubletten kopieren.
**Wirkung:** nur Laufzeit. **Muss bitgleich sein** (gleiche Ergebnisse, gleiche Suchbaeume, gleiche Zufallszahlen:
Vorsicht, `eval_states_as_leaves` zieht `rng` in `node_from_net_outputs` je Kandidat; die Deduplizierung darf die Zahl und
Reihenfolge der RNG-Zuege nicht aendern, sonst ist sie nicht bitgleich. HERLEITUNG aus dem Code `tiling_leaf.rs` um Zeile
398, Pruefung beim Bau).
**Abnahme:** Bitgleich-Vergleich per `tools/probes/selfplay_bitcheck.py` (gelesen: Record fuer Record, `game_id` ausgenommen,
Grundmenge Records beider Laeufe), mit Knopf an gegen Knopf aus, gleiche Seeds, mindestens eine Partien-Menge wie der
g4-Bitgleich (`f76c8bd9`); KEINE Arena. Dazu die Laufzeit gegen Arm ST+S aus Hebel 1.
**Grenze:** Hat der Zaehler (par.2 Nr. 4a) einen Dubletten-Anteil unter 5 Prozent, faellt der Hebel (Setzung, par.9).
**KORREKTUR 2026-12-21 (Code gelesen):** die Aufzaehlung dedupliziert bereits. `enumerate_rec` (`engine/src/tiling_enumeration.rs`
um Zeile 160-200) fuehrt ein Zustands-Gedaechtnis ueber `CompletionKey` (Kopfkommentar dort Zeile 39-45: der Schluessel traegt
"alles, was die Tiling-Zukunft und den Netzwert bestimmt"), die Abschluesse eines Blatts sind also schon verschiedene Zustaende.
Erwartung fuer den Zaehler par.2 Nr. 4a deshalb: Dubletten-Anteil nahe 0, Hebel 2 faellt voraussichtlich (HERLEITUNG; der
Zaehler bleibt als billiger Beleg). Die Aussage in par.1 "keine Deduplizierung" gilt nur fuer `tiling_leaf.rs` selbst.

## par.5 Hebel 3: Cache der Aufzaehlung je Suche fuer wiederkehrende Grenzzustaende

**Idee:** Ergebnis von `enumerate_tiling_completions` (und, soweit unabhaengig vom Blatt, die Abschlusszustaende) je Suche
unter dem Grenzzustand-Schluessel (par.2 Nr. 4b) merken. Vorbild `MOSAIC_TILING_CACHE` (`tiling_solver.rs`), das damals
bitgleich und -20,1 Prozent war. Je Suche leeren (Suchbaum-Lebensdauer), damit keine Verbindung zwischen Suchen entsteht.
**Muss bitgleich sein.** Der Cache spart nur die Aufzaehlung (`enum_us`), nicht die Netzbewertung; er lohnt, wenn
`enum_us` einen relevanten Anteil traegt (Messgroesse par.2 Nr. 2) UND die Wiederkehr (Nr. 4b) hoch ist. Wer Hebel 2 und 3
kombiniert: erst jeden allein bitgleich, dann beide zusammen.
**Abnahme:** Bitgleich wie Hebel 2.

## par.6 Hebel 4: Abschluesse nur im Einpass bewerten, der Grenzknoten bleibt mit S

**Idee:** `eval_states_as_leaves` mit `need_other_pass` false aufrufen; der Grenzknoten selbst behaelt S (zweiter Pass).
Spart den zweiten Netzaufruf je Abschluss. **Aendert Werte** (die Abschluesse sehen keinen Gegner-Pass, die Wahl des besten
Abschlusses kann abweichen), also NICHT bitgleich und nur ueber die Arena.
**Abnahme:** gepaarte Arena gegen ST+S (volle Form, Bestandsspec), Referenz Seite A, Kandidat Seite B, 400 Sims,
Blockgroesse 5, nach Messkonvention des Tiling-Vergleichs (`PREREG_entity_net_tiling.md` par.7a, Zeile 125 dort), je Seed.
**Entscheidungsmetrik (vorab, ENTSCHIEDEN 2026-12-21):** gepaarte Differenz der Punkte je Partie (Kandidat minus Referenz, Block-SE,
z-Wert), nicht die Siegquote allein. Der Hebel gilt als tragend, wenn die Differenz mit einseitigem z unter 1,64
(Nichtunterlegenheit) NICHT unter die Grenze -0,5 Punkte je Partie faellt (Setzung; Streuung der g3-Arenen beachten: ein
Seed bewegt die Metrik 4- bis 6-mal staerker als ein Knopf, CLAUDE.md "Infrastruktur bewerten"). Die Grenze -0,5 hat der Nutzer
bestaetigt (Nutzer 2026-12-21: "Ja, wie vorgeschlagen"); Standard-Kennzahlen (die sechs, CLAUDE.md "Standard-Kennzahlen") im Bericht.

## par.7 Hebel 5: Vorfilter top-k vor der Netz-Bewertung

**Idee:** Von den Abschluessen eines Blatts nur die k besten nach einer billigen Rangfolge (z.B. Rohwert S0 der Heuristik oder
Endstand des Abschlusses, `select_completion_by_final_score` existiert fuer Runde 5, `tiling_leaf.rs` um Zeile 420) bewerten.
Aendert Werte; **k ist ein Knopf: kein Handwert**, k wird gemessen oder autotuned (Kosten-Staerke-Kurve ueber wenige
Werte, z.B. k aus {4, 8, 16, alle}), nicht von Hand gesetzt (Nutzer-Anweisung: keine ungemessenen Handwerte). Die
Rangfolge darf nur Information verwenden, die dem Spieler rechtmaessig zur Verfuegung steht (CLAUDE.md "Symmetrische
Defekte", Eintrag in `docs/architecture_reference.md` "Wo der Code Information ABSICHTLICH vernichtet": Vorfilter ist eine
solche Stelle, er verwirft Abschluesse; eintragen beim Bau).
**Abnahme:** Arena Pflicht wie Hebel 4, dazu je k der Anteil, in dem der Vorfilter den spaeter bestbewerteten Abschluss
verwirft (Grundmenge: Grenzknoten; Einheit Prozent, Kernkennzahl des Vorfilters).

## par.8 Hebel 6: weniger Sims, nur als letzter Ausweg

Sims je Knotenart stehen in der Spec (`node_kind_net_sims`: main 565, rotation 64, moon_order 96, stack_sub 200, slot_only
400, aus `models/g3-b31s1_st.spec.json`). Eine Kuerzung kostet Suchtiefe und ist durch die Sims-Zahl-Vorab-Messungen des
Generationswechsels (Skill `/mosaic-generation-turnover`) zu belegen. Nur nach Hebel 2 bis 5, wenn deren Summe das Ziel
nicht erreicht; dann gepaarte Arena gegen ST+S, Metrik wie par.6.

## par.9 Entscheidungsregeln (vorab festgelegt; Setzungen, vom Nutzer bestaetigt 2026-12-21: "Ja, wie vorgeschlagen")

Bezug: Mehrpreis ST+S minus E aus Hebel 1, in Wanduhr s je Partie (Vorbild: W3-Schwelle `PREREG_entity_g4_experiment_plan.md`
par.4b).

- **Ziel:** Wanduhr (ST+S mit Hebeln) unter 4,5 s je Hauptpartie (ohne Ausflug, Nutzer 2026-12-21) (4 s plus 12,5 Prozent Toleranz; "rund 4 s" des Nutzers, Setzung).
- **Lohnschwelle je Hebel:** ein Hebel wird gebaut, wenn seine erwartete Ersparnis (aus den Zaehlern: bei Hebel 2 der
  Dubletten-Anteil mal der Anteil `eval_us`, bei Hebel 3 der Wiederkehr-Anteil mal der Anteil `enum_us`) mindestens
  **15 Prozent des Mehrpreises** betraegt; unter 5 Prozent faellt er, dazwischen Nutzer-Entscheid.
  Die Zahlen 15 und 5 Prozent sind Setzungen (die W3-Schwelle nannte 50/20 Prozent fuer eine Alles-oder-nichts-Frage; hier
  ist es eine Summe mehrerer Hebel).
- **Reihenfolge:** bitgleiche Hebel (2, 3) zuerst, weil ohne Arena und ohne Staerkerisiko; danach 4, dann 5, zuletzt 6.
  Nach jedem Hebel Neumessung der Wanduhr (Profil-Chunk ST+S, n 50, exklusiv), bis das Ziel erreicht ist.
- **Verknuepfungsterm (par.2 Nr. 5) gross** (HERLEITUNG: Term mindestens die Haelfte des Mehrpreises) heisst, dass der Preis
  aus ST x S entsteht: dann stehen Hebel 4 und 5 vor 2 und 3 in der Reihenfolge, weil sie den zweiten Pass an den
  Abschluessen treffen.
- **Reicht die Summe der bitgleichen Hebel nicht** und Hebel 4 und 5 fallen in der Arena durch, geht die Frage zurueck an den
  Nutzer: ST oder S fuer g5 abwaehlen, oder Ziel 4 s lockern; nicht stillschweigend Hebel 6.

## par.10 Bauform (CLAUDE.md "Ausfuehrungsdateien wachsen nicht mit jedem Arm")

- Hebel 2 bis 5 kommen in EIN eigenes Rust-Modul (Vorschlag `engine/src/net_mcts/tiling_leaf_cost.rs`), NICHT als Zweig in
  `net_mcts.rs` oder `self_play.rs`. Der Aufruf in `tiling_leaf.rs` (`apply_tiling_leaf_enumeration`) bekommt je Hebel hoechstens
  einen Funktionsaufruf; Richtwert ~15 Zeilen je Arm in der Ausfuehrungsdatei.
- Knoepfe default AUS = bitgleich zum Bestand; Beleg: Bitgleich-Vergleich ohne Knopf gegen Bestand mit festem Seed
  (SHA-256 oder `selfplay_bitcheck.py`, wie im g4-Plan).
- Neue oeffentliche Engine-Signaturen: Aufrufer in `engine/examples/` und `engine/benches/` im selben Zug nachziehen
  (`cargo test --release --no-run`, CLAUDE.md "Push scheitert am pre-push-Hook").
- Nach dem Wheel-Neubau Anker-Invarianz (`/mosaic-anchor-invariance`).
- Rueckbau gehoert zum Verdikt: ein verworfener Hebel verliert im selben Zug seinen Knopf und seine Tests.

## par.11 Rueckwaerts-Prueffragen und Verweise

- `PREREG_entity_net_tiling.md` F6 (Zeile um 2561) verweist auf diese Prereg (dort nur Verweis im Koerper, Kopf unveraendert).
- Der Nutzer-Anspruch "ST und S Staerke nicht verlieren" ist fuer die bitgleichen Hebel (2, 3) trivial erfuellt (gleiche
  Records), fuer 4 bis 6 nur ueber die Arena belegbar.

## par.12 Offene Fragen an den Nutzer

1. ERLEDIGT 2026-12-21 (Nutzer: "Ziel ist pro Hauptpartie"): das Ziel rund 4 s gilt je Hauptpartie, Wanduhr, 10 Threads (par.1).
2. ERLEDIGT 2026-12-21 (Nutzer: "Ja, wie vorgeschlagen"): Entscheidungsschwellen par.9 (15/5 Prozent des Mehrpreises; Ziel unter 4,5 s) und die Arena-Grenze -0,5 Punkte je Partie
   (par.6) bestaetigt.
3. ERLEDIGT 2026-12-21 (Nutzer: "Ja, danach starten"): Freigabe, Hebel 1 (Profil, rund 30 bis 40 Minuten exklusiv) nach der g4-Erzeugung zu starten.
4. Soll die Bau-Vorstufe (Zaehler Dubletten, Wiederkehr) schon bei der Kette fuer g4-Seed 2 mitlaufen duerfen? Nein vorschlagen,
   weil jeder Build Nebenlast ist und das g4-Rezept fest bleibt.

**Fragen, die der Auftrag nicht gestellt hat (Gegenlesung 2026-12-21, Nutzer: "schreib die offenen fragen und die fachmann
meinung mit hinzu"):**

5. Braucht die ERZEUGUNG ST und S, oder nur die Arena? Die Staerke ist in der Arena belegt (Arm S +5,66 je Partie,
   `PREREG_entity_net_tiling.md` Kopf, par.4i-h-12). Ob Trainingsdaten aus ST+S-Suchen ein besseres Netz geben als
   entsprechend mehr Partien ohne, ist nicht gemessen (kein Beleg gefunden, nicht gesucht ueber alle Preregs). Daran haengt,
   ob "4 s je Hauptpartie" oder "Staerke je Rechenstunde" die richtige Zielgroesse ist. **ENTSCHIEDEN (Nutzer 2026-12-22: *"stärke je rechenstunde"*):** Zielgroesse ist die Staerke je Rechenstunde, Folgen in par.9a.
6. Macht das g4-Netz ST billiger oder ueberfluessig? Es lernt auf ST-Zielen; kommt sein Wert am Grenzknoten dem besten
   Abschluss nahe, kauft ST in g5 weniger (HERLEITUNG). Messbar am g4-Netz: Zaehler `argmax_differs` und die Differenz
   Grenzknoten-Wert gegen bester Abschluss (Grundmenge Grenzknoten, Einheit Wertpunkte), in Hebel 1 mitzufuehren, sobald ein
   g4-Netz da ist.
7. Was kostet der Ausflug? Das Ziel gilt je Hauptpartie, die Maschinenstunden haengen am Verlauf: 8,31 s je Hauptpartie samt
   Ausflug schon im Einpass (par.1). Soll der Ausflug ein eigenes Kostenziel bekommen?
8. Notdeckel: ein Chunk zu 50 braucht rund 415 s, der Deckel liegt bei 450 s (`docs/measured_runtimes.md` Zeile 672, dort
   `selfplay_worker.py:47`; die Zeile im Worker selbst ist hier nicht gelesen). Das betrifft die LAUFENDE g4-Erzeugung;
   Pruefung in deren Logs, kein Eingriff ins Rezept.
   **ERLEDIGT 2026-12-22 (Seed 1 fertig):** die feste 450-s-Klammer ist seit `60d20007` weg; der Deckel folgt der Formel
   `_chunk_timeout_secs` (`selfplay_worker.py:115-119`) und liegt fuer einen Policy-Chunk (50 Partien, 10 Threads, 400 Sims)
   bei 8.175 s, fuer den Ausflug-Chunk (40, Ausflug-Anhebung) bei 13.080 s. Abstand zwischen zwei Chunk-Enden aus den
   Datei-Zeiten (Grundmenge alle Dateien der Klasse, Einheit s Wanduhr je Chunk samt Prozessstart): policy n 219, Median 338,
   95-Prozent-Punkt 460 (Hoechstwert 1.898 ist die Pause fuer den Push); dice n 39, Median 362, 95-Prozent-Punkt 480,
   hoechstens 529; Ausflug n 87, Median 267, hoechstens 353. Die alte Klammer haette also rund 5 Prozent der policy- und
   dice-Chunks beendet; im ersten policy-Lauf (noch mit Klammer) fehlten 10 Partien in drei Chunks (g4-Plan, Ergebnis der
   Pflichtpruefungen Seed 1). Mit der Formel reisst kein Chunk mehr.
9. Erzeuger fuer g5: Hebel 1 misst mit g3-b31s1; der g5-Erzeuger ist ein g4-Netz, dessen Partien anders verlaufen koennen.
   Wiederholung des ST+S-Arms mit dem g4-Netz einplanen (n 50, rund 7 Minuten, HERLEITUNG aus par.2).

## par.13 Nachtrag 2026-12-21: Fachmann-Sicht (Gegenlesung), Ergaenzungen zu Messung und Hebeln (Nutzer: "Eintragen")

Alles hier ist VORSCHLAG und HERLEITUNG, soweit nicht mit Pruefstelle versehen; nichts ist gebaut oder gemessen.

**Kurzfassung der Fachmann-Sicht:** erst ein Kostenmodell und eine Messgenauigkeit, dann Hebel (Nr. 1, 2); vorhandene Knoepfe
vor Neubau (Nr. 3); die Hebel 2 bis 6 schneiden alle an derselben Stelle (Bewertung der Abschluesse), die groesseren Hebel
liegen davor (ob ueberhaupt aufgezaehlt wird, Hebel 7 und 8) und darunter (Kosten je Netz-Zeile, Hebel 9 und 10) (Nr. 4);
und eine Abnahme, die teurer ist als die Ersparnis, ist kein Fortschritt (Nr. 5). Die vorgelagerte Frage, ob die Erzeugung ST
und S ueberhaupt braucht, steht in par.12 Nr. 5 und entscheidet ueber die Zielgroesse.

1. **Hauptgroesse Netz-Zeilen statt Wanduhr.** Kostenmodell: Kosten je Partie = Netz-Zeilen x Kosten je Zeile + Features +
   Aufzaehlung. Netz-Zeilen je Partie (Mover-Paesse, Gegner-Paesse, davon an Abschluessen; Grundmenge Partien des Arms, Einheit
   Zeilen je Partie und je Zug) sind bei festem Seed deterministisch und unabhaengig von Nebenlast. Hebel 1 fuehrt sie als
   HAUPTGROESSE, die Wanduhr als Gegenprobe. Ob das Profil die Zeilen schon zaehlt (`timed_net_eval(n, ..)` bekommt n
   uebergeben, `tiling_leaf.rs` um Zeile 375): beim Bau pruefen, sonst in die Bau-Vorstufe. **ERLEDIGT 2026-12-22:** das Profil zaehlt sie, par.2b fuehrt "Netz-Zeilen je Partie" je Arm.
2. **Rauschen der Wanduhr.** Arm E laeuft zweimal (gleiche Seeds); die Differenz der beiden Laeufe ist die Messgenauigkeit,
   gegen die die Schwellen aus par.9 gelesen werden. Liegt sie ueber 5 Prozent des Mehrpreises, entscheidet die Zeilenzahl,
   nicht die Wanduhr (Setzung). Zusaetzlich jede Zeitgroesse auch JE ZUG, weil die Partien der Arme auseinanderlaufen
   (par.1: 10.282 Zuege in 50 Partien gegen 17.486 in 100 Verlaeufen). Mehrkosten: rund 3 Minuten (3,24 s x 50).
3. **Vorhandene Knoepfe vor Neubau.** `two_pass_max_depth` (Arm Z-d, `engine/src/net_mcts/search_config.rs` Zeile 277-285,
   Wirkung in `single_pass_at` Zeile 664): zwei Paesse nur bis Blatt-Tiefe d, tiefer EIN Pass. `need_other_pass` am
   Grenzknoten kommt aus genau dieser Abfrage (`node.rs:460`) und wird an die Abschluesse durchgereicht
   (`apply_tiling_leaf_enumeration`). Ein Arm ST+S+Z-d waere damit eine Naeherung von Hebel 4 OHNE Bau, aber breiter: auch der
   Grenzknoten selbst und alle anderen tiefen Blaetter verlieren den zweiten Pass. Ob Z-d schon gemessen wurde und mit
   welchem d: nicht geprueft, VOR dem Festlegen des Arms in den Preregs suchen (`PREREG_entity_search_knobs.md` par.12b
   laut Kommentar). d ist ein Knopf, kein Handwert. Arm S (par.2) braucht ebenfalls nur eine Spec-Datei, keinen Bau.
4. **Weitere Hebel (aendern Werte, Arena wie par.6; Bau im Modul par.10):**
   - **Hebel 7, Aufzaehlung erst beim zweiten Besuch:** heute zaehlt jeder NEU angelegte Grenzknoten sofort auf
     (`node.rs:570`, in `make_node`). Der Zaehler `arrivals` minus `nodes` sagt, wie oft Grenzknoten wieder besucht werden;
     sind die meisten Einmalbesuche, spart die verzoegerte Aufzaehlung den Grossteil. Vorab aus den Zaehlern von Hebel 1
     abschaetzbar, ohne Bau. **Stand 2026-12-22:** diese Vorab-Schaetzung fehlt, weil der Self-Play-Pfad die `[tiling_st]`-Zaehler verwirft (par.2b Nr. 4); sie haengt am selben Auslesen wie `enum_us`.
   - **Hebel 8, ST nur in vollen Suchen:** die Spec traegt `pcr_cheap_node_kinds` 1 (`models/g3-b31s1_st.spec.json`); was
     der Knopf genau als "billig" fuehrt, ist hier nicht gelesen. Idee: ST nur dort, wo die Suche Trainingsziele liefert. **GELESEN 2026-12-22, Hebel 8 ist in der g4-Form GEGENSTANDSLOS:** der Knopf wirkt nur auf PCR-Billigzuege des Self-Play-Agenten (`engine/src/net_mcts/sim_budget.rs`, `pcr_cheap_base_sims`: Billig-Budget ersetzt nur `main`, Teilknoten und Runde 5 behalten ihre Spec-Werte). Billigzuege gibt es nur mit `pcr_full_prob` gesetzt (`engine/src/self_play/net_game.rs:87`, `None` = aus); das g4-Rezept setzt das Feld nicht (`models/entity_g4_generation.recipe.json`, kein Treffer auf "pcr"; Beschreibung: "alle mit voller Suche und Policy-Ziel"). Jede Suche der g4-Erzeugung ist also eine volle Suche mit Trainingsziel, es gibt nichts auszunehmen. Hebel 8 lebt nur wieder auf, falls PCR in die Erzeugung zurueckkommt.
   - **Hebel 9, beide Paesse in EINEM Netzaufruf** (Mover- und Gegner-Zeilen in einem Batch, `EVAL_BATCH_MAX_N` 128,
     `engine/src/net.rs:204`): bitgleich moeglich, lohnt nur, wenn der Aufruf-Overhead zaehlt und nicht die Zeilenzahl.
     Entscheidet das Profil (Kosten je Aufruf gegen Kosten je Zeile).
   - **Hebel 10, Kosten je Zeile:** native Inferenz (`MOSAIC_ENTITY_NATIVE`), Batch-Groesse, Thread-Zahl. Wirkt auf alle
     Arme, kostet keine Staerke; eigene Bitgleich- bzw. Paritaetspruefung.
   Reihenfolge-Ergaenzung zu par.9: Hebel 9 und 10 gehoeren zu den bitgleichen (vor 4); Hebel 7 und 8 neben 4 und 5.
   **VORBEFUND GEFUNDEN (2026-12-21, gelesen: `PREREG_entity_g3_experiment_plan.md` par.12b Stufe 2, Zeilen 868-975):** Z-d
   mit d = 2 ist gemessen und hat VERLOREN. Gepaart gegen Z (zwei Paesse mit Optimismus-Bonus, g2-b90sN), Arm g2-b105sN,
   Tags t52/t53: Margin **-1,95** Punkte je Partie gepoolt (Seed 1 -1,85, Seed 2 -2,05; z -3,06; KI 95 % [-3,20; -0,70]);
   Grundmenge 200 Paare je Seed, 80 Bloecke a 5 Paare, @400, Netz g2-b87sN, ohne ST. Vorab-Regel dort: tragfaehig nur bei
   KI-Untergrenze ueber -1 Punkt, also "Kostenweg NICHT tragfaehig". Kosten Z-d gegen Z 0,743 / 0,796 (n 600
   Drafting-Suchen je Seed, s Wanduhr je Suche, 14 Threads, exklusiv, `two_pass_arm_cost.json`). Z-d verliert in R1-R3.
   Der g4-Plan fuehrt es als "Z-d (Split nach Baumtiefe) hat VERLOREN" (Zeile 98 dort).
   **Grenzen der Uebertragung:** gemessen gegen Z, nicht gegen S; ohne ST; nur d = 2; anderes Netz. Ob S plus Z-d mit
   groesserem d oder nur an den Abschluessen (Hebel 4) dasselbe Vorzeichen hat, ist NICHT gemessen. **Folge:** der Arm
   ST+S+Z-d wird in Hebel 1 NICHT als Staerke-Kandidat gefuehrt (Bilanz 0 von 1 fuer den Tiefen-Split); er darf als reiner
   KOSTEN-Arm mitlaufen (was waere zu holen), und Hebel 4 traegt die Beweislast einer eigenen Arena. Aus derselben Messung:
   E+ (Einpass mit 1,8-fachen Sims, gleiche Rechenzeit wie Z) +1,59 gegen Z (z 2,52), S +5,33 gegen Z (z 9,36); S gegen E+
   ist nicht direkt gemessen.
5. **Arena-Umfang fehlt.** par.6 nennt eine Grenze (-0,5 Punkte je Partie), aber keine Partienzahl. Vor jeder Arena aus der
   Block-Streuung der g3-Arenen die noetige Blockzahl herleiten (Vorbild: 80 Bloecke gaben z 7 bis 10 bei Effekten von 5 bis
   10 Punkten, `PREREG_entity_net_tiling.md` Kopf; daraus folgt, dass -0,5 deutlich mehr Bloecke braucht, nicht gerechnet).
   ST-Arenen kosteten 12,4 bis 13,4 s je Partie (par.1, GEBREMST). Ist die Abnahme teurer als die Ersparnis ueber eine
   g5-Erzeugung, geht der Hebel mit dieser Rechnung an den Nutzer.
6. **Hebel 2:** siehe KORREKTUR in par.4; voraussichtlich gegenstandslos.
7. **Arena-Umfang zu Nr. 5, Groessenordnung (HERLEITUNG aus par.12b Stufe 2 des g3-Plans, nicht fuer ST-Arenen gemessen):** dort gaben 80 Bloecke
   (400 Paare) ein KI von rund +/-1,1 bis 1,25 Punkten, also Block-SE gepoolt rund 0,57 bis 0,64. Damit die einseitige
   Untergrenze (z 1,64) bei wahrem Effekt 0 ueber -0,5 liegt, braucht es SE hoechstens rund 0,30, also rund das 3,5- bis
   4,5-fache: **rund 280 bis 360 Bloecke = 1.400 bis 1.800 Paare**, und das nur fuer 50 Prozent Trennschaerfe. Bei 12,4 bis
   13,4 s je Partie (GEBREMST, 14 Threads) sind 2.800 bis 3.600 Partien rund 10 bis 13 Stunden je Hebel. Die Grenze -0,5 ist
   bestaetigt (par.6); ob dieser Preis je Hebel getragen wird, ist ein Nutzer-Entscheid.

## par.14 Korpus-Vergleich je Klasse: braucht die ERZEUGUNG ST und S? (Vorschlag 2026-12-21, entschieden 2026-12-22/23, Trainings laufen)

Nutzer 2026-12-21: *"wir brauchen für weg c und ausflugsklasse denk ich auch einen teilkorpus"*. Zu par.12 Nr. 5.

**Bestand g4 je Erzeuger-Seed** (gelesen: `models/entity_g4_generation.recipe.json`, Felder `spec` und `games`; Einheit
Hauptpartien): Weg C (Klasse policy) 11.000 mit ST+S; Wuerfel (dice) 2.000 mit ST+S; Ausflug (excursion) 7.000 mit ST im
EINPASS (Spec `g3-b31sN_st_onepass`). Die Klassen tragen also heute schon verschiedene Knoepfe; "ohne ST und S" heisst je
Klasse etwas anderes:

| Klasse | g4-Form | Vergleichsform | was der Vergleich prueft |
| --- | --- | --- | --- |
| Weg C | ST + S | E (ohne ST, Einpass) | ST und S zusammen; getrennt nur mit zwei weiteren Teilkorpora (nur ST, nur S) |
| Ausflug | ST, Einpass | ohne ST, Einpass | nur ST (S ist dort schon aus) |
| Wuerfel | ST + S | E | wie Weg C; kleinste Klasse, Nutzer hat sie nicht genannt: Entscheid offen, sonst bleibt sie in g4-Form |

**Form des Vergleichs (HERLEITUNG, kein Beleg):** ein Fenster, in dem GENAU EINE Klasse durch ihren Teilkorpus in
Vergleichsform ersetzt ist, die anderen bleiben; gleicher Erzeuger, gleiche Partienzahl je Klasse, gleiche Seeds der
Erzeugung, dann je Fenster ein Training in 2 Seeds und gepaarte Arena gegen das Netz aus dem Fenster in g4-Form. Zwei
Klassen heisst zwei Ersatz-Fenster (plus Bezug), nicht eines mit beidem; sonst ist nicht zuzuordnen, welche Klasse traegt.
Die Arena spielt beide Netze in DERSELBEN Suchform (ST+S), damit nur der Korpus verglichen wird.

**Umfang:** nicht festgelegt und kein Handwert. Ein Teilkorpus in Vergleichsform ist die billigere Seite (HERLEITUNG aus
par.1: Weg C in E rund 3,24 s je Partie, 11.000 Partien rund 10 h; Ausflug ohne ST nicht gemessen, das Kostenprofil par.2
braucht dafuer einen Ausflug-Arm ohne ST). Ob ein Bruchteil der Klasse reicht, haengt an der Dosisfrage (g4-Plan, Dosisstufe
D26); ein Teilkorpus unter der Dosis, ab der die Klasse ueberhaupt wirkt, misst nichts.

**Stellung (KORRIGIERT, Nutzer 2026-12-21: "für die g5 erzeugung muss das thema erledigt sein"):** der Vergleich laeuft IN der
g4-Phase und sein Verdikt liegt VOR dem Start der g5-Erzeugung; er ist kein Ast des g5-Plans. Daraus folgt die Form:
- **Erzeuger der Teilkorpora ist g3-b31sN**, derselbe wie in g4. Der laufende g4-Korpus IST damit der Bezug in g4-Form; zu
  erzeugen sind nur die Teilkorpora in Vergleichsform, direkt nach der g4-Erzeugung (kein Eingriff in sie).
- **Die Trainings sind Zellen des g4-Trainingsplans** (Plan T4, `PREREG_entity_g4_experiment_plan.md` par.5a, Planform
  dort offen): Fenster mit ersetzter Klasse gegen Fenster in g4-Form, je 2 Seeds. Sie zaehlen gegen dessen Lauf-Budget.
- **Reihenfolge:** g4-Erzeugung fertig, dann Kostenprofil (par.2, rund 40 bis 50 Minuten), dann die Teilkorpora, dann die
  g4-Trainings samt dieser Zellen, Arena, Verdikt; erst danach das Rezept der g5-Erzeugung. Die Hebel aus par.4 bis 8 und
  par.13 muessen bis dahin ebenfalls gebaut und abgenommen sein, sonst startet g5 mit dem g4-Preis.
- **Zeitbedarf (HERLEITUNG):** Weg C in Vergleichsform rund 10 h je Erzeuger-Seed (par.1), Ausflug ohne ST ungemessen; dazu
  je wertaendernden Hebel rund 10 bis 13 h Arena (par.13 Nr. 7). Das liegt alles zwischen g4-Erzeugung und g5-Start.

**Umfang, Nutzer 2026-12-21:** *"ja, das klingt vernünftig. mit 20k spielen sollten wir schon einen effekt sehen."* Stellung
und Reihenfolge oben sind damit bestaetigt. **Lesart der 20.000 (ANNAHME, nicht rueckgefragt):** ein voller Erzeuger-Seed in
Vergleichsform im g4-Klassenmix, also Weg C 11.000 + Wuerfel 2.000 + Ausflug 7.000 = 20.000 Hauptpartien, Erzeuger g3-b31s1,
gleiche Basis-Seeds wie die g4-Klassen. Damit ist auch die Klasse Wuerfel dabei, und die Ersatz-Fenster je Klasse lassen sich
aus demselben Korpus schneiden. Die andere Lesart (20.000 je Klasse) waere rund das Doppelte bis Dreifache.
**Kosten (HERLEITUNG, obere Schranke):** Weg C in E 11.000 x 3,24 s = rund 9,9 h; Wuerfel und Ausflug ohne ST sind nicht
gemessen, als Schranke gelten ihre g4-Werte mit ST (par.1 und `docs/measured_runtimes.md` Zeile 672/673: 8,24 s je Partie
bzw. 8,31 s je Hauptpartie samt Ausflug): hoechstens 4,6 h und 16,2 h. Zusammen **hoechstens rund 31 h auf einer Maschine**,
erwartet deutlich weniger; die Arme des Kostenprofils (par.2) liefern die echten Werte vorher.

**Vergleichsregel ENTSCHIEDEN (Nutzer 2026-12-22: *"Gleiche Rechenzeit"*):** die Vergleichsform bekommt je Klasse so viele
Partien, wie in die Rechenzeit der g4-Klasse passen, NICHT dieselbe Partienzahl. Die Kostenangabe "hoechstens rund 31 h" oben
ist damit ueberholt; der Vergleichskorpus kostet per Bau so viel wie ein g4-Erzeuger-Seed (dessen gemessene Dauer ist hier
nicht gelesen).
- **Weg C:** Partien = 11.000 x 7,58 / 3,75 = rund **22.200** (HERLEITUNG aus par.2b: ST+S 7,58 s gegen E 3,75 s je
  Hauptpartie, n 50 je Arm, EIN Lauf je Arm, 10 Threads, Profil an). Vor dem Start mit der gemessenen Dauer der g4-Klasse
  `s1-policy` (Manifest) nachrechnen, nicht mit dem Profilwert.
- **Wuerfel und Ausflug:** Kosten der Vergleichsform nicht gemessen; je Klasse erst EIN Probe-Chunk zu 50 in Vergleichsform,
  daraus die Partienzahl. Bis dahin steht dort keine Zahl.
- **Folge fuer die Trainings:** die Ersatz-Fenster tragen in der Vergleichsform MEHR Partien als in der g4-Form. Das ist die
  Frage (mehr billige gegen weniger teure Partien), kein Stoerfaktor; Epochenzahl und Schrittzahl je Zelle muessen aber vorab
  festgelegt werden (gleiche Epochen heisst mehr Schritte fuer die Vergleichsform). **ENTSCHIEDEN (Nutzer 2026-12-23: *"gleiche epochen, also mehr schritte für die vergleichsform"*):** beide Formen trainieren mit gleicher Epochenzahl; die Vergleichsform macht entsprechend mehr Schritte.
- **Die 20.000 des Nutzers** sind damit der Umfang der g4-Form (ein Erzeuger-Seed, liegt mit g4-Seed 1 schon vor); die
  Lesart-Annahme oben bleibt ANNAHME.
- **Probe-Chunks der Vergleichsform, GEBAUT 2026-12-23, nicht gelaufen (Nutzer 2026-12-23: *"Ja, beides wie
  vorgeschlagen"*):** Kette `tools/chains/entity_g4_compare_probe_chunk.ps1`, Rezept
  `models/entity_g4_compare_probe.recipe.json`, Statusdatei `logs/g4_compare_probe_chunk.status`, Ausgabe
  `data/probe_g4_compare_chunk`, Pruefung `tools/probes/g4_probe_chunk_check.py` nach
  `evaluations/artifacts/g4_compare_probe_chunk_check.json`. Start exklusiv aus dem Projektordner:
  `pwsh -NoProfile -File tools/chains/entity_g4_compare_probe_chunk.ps1`
  - **Drei Klassen zu je 50 Partien**, Erzeuger g3-b31s1, 10 Threads, Chunk 50: `compare-probe-s1-policy` (Seed 20400000),
    `compare-probe-s1-dice` (20403000), `compare-probe-s1-excursion` (20404000); die Seeds sind die der g4-Klassen.
  - **Form:** Spec `models/g3-b31s1.spec.json`, Einpass (`MOSAIC_SINGLE_PASS_OTHER_VAL` 1). Keine neue Spec noetig: sie
    weicht von `g3-b31s1_st` nur in `tiling_leaf_enumeration`, `tiling_leaf_round5`, `two_pass_symmetric` ab (diff
    2026-12-23). Die aufgeloesten Rezeptfelder weichen von den g4-Klassen nur ab in `spec`, `games`, `version`,
    `MOSAIC_DATA_DIR`, bei policy und dice dazu `MOSAIC_SINGLE_PASS_OTHER_VAL` 0 -> 1, bei excursion `chunk` 40 -> 50
    (geprueft 2026-12-23 mit `recipe_config.resolve` je Klasse; DryRun der Kette gruen).
  - **Unterschied zum Profil-Arm E (par.2a):** der lief mit ZWEI Paessen (`single_pass_other_val` 0), die Vergleichsform
    hier im Einpass wie die g3-Erzeugung. Der Profilwert 3,75 s ist darum nicht die Kostenzahl der Vergleichsform; die
    "rund 22.200" oben sind vorlaeufig, bis der Probe-Chunk gelaufen ist.
  - **Rechenregel je Klasse:** Partien der Vergleichsform = g4-Partien der Klasse x (g4-Dauer je Partie der Klasse) /
    (Dauer je Partie des Probe-Chunks). g4-Dauer je Partie = Summe `laufzeit.wanduhr_s` ueber ALLE Manifeste der Klasse in
    `data/manifest_g3-b31s1-<klasse>_*.json` geteilt durch die Summe ihrer `partien` (die Klasse policy hat drei
    Manifeste, Stand 2026-12-23); Dauer des Probe-Chunks = `laufzeit.s_je_partie` aus
    `data/probe_g4_compare_chunk/manifest_*.json`. Einheit beider Seiten: Wanduhr-s je Partie bei 10 Threads; bei der
    Ausflug-Klasse je VERLAUF (Hauptpartie plus Ausflug) auf beiden Seiten. Ob eines der g4-Manifeste unter Nebenlast
    lief, ist hier nicht geprueft; vor der Rechnung nachsehen.
- **ERGEBNIS Probe-Chunks (2026-12-23, 01:39 bis 01:47, exklusiv, 10 Threads):** Wanduhr-s je Partie, Vergleichsform aus
  `data/probe_g4_compare_chunk/manifest_*.json` (EIN Chunk je Klasse, 50 Hauptpartien), g4-Form aus den Manifesten
  `data/manifest_g3-b31s1-<klasse>_*.json`.

  | Klasse | g4-Form (n) | Vergleichsform (n) | Faktor | g4-Partien | Partien bei gleicher Rechenzeit |
  | --- | --- | --- | --- | --- | --- |
  | policy | 6,964 (9.110) | 2,753 (50) | 2,53 | 11.000 | rund 27.800 |
  | Wuerfel | 7,477 (2.000) | 2,382 (50) | 3,14 | 2.000 | rund 6.300 |
  | Ausflug, je Verlauf | 3,377 (7.040) | 2,104 (100) | 1,60 | 7.040 | rund 11.300 |

  Zusammen rund 45.400 gegen 20.040. Die 22.200 fuer Weg C oben sind damit ueberholt. Die policy-Zeile der g4-Form deckt nur
  den dritten Lauf ab: die zwei frueheren Manifeste (092626, 132522) tragen keine `laufzeit`. Gegenprobe: derselbe
  policy-Chunk der g4-Form lief am 2026-12-23 mit 6,69 s je Partie (Bitgleich-Lauf, 50 Partien), Faktor 2,43. Vorbehalt: ein
  Chunk je Klasse, keine Streuung gemessen; neben der g4-Erzeugung lief zeitweise eine restic-Bereinigung
  (`PREREG_entity_g4_experiment_plan.md` par.11d), die g4-Seite kann also etwas zu teuer sein.
- **ENTSCHIEDEN: Form S, also ohne ST und MIT S (Nutzer 2026-12-23: *"so machen wir das"* zu "S behalten, nur ST
  weglassen").** Grund: seit par.2c steht nur ST in Frage; S traegt im Spiel (+5,66), und ein Verlust der Form E waere nicht
  auf ST oder S zu trennen. Die Tabelle oben gilt damit nur noch fuer den Ausflug (dort war S schon in g4 aus).
- **ERGEBNIS Probe-Chunks Form S (2026-12-23, 01:50 bis 01:58, 10 Threads, je EIN Chunk zu 50 Partien, Wanduhr-s je Partie;**
  `data/probe_g4_compare_chunk_s/manifest_*.json`, Pruefung `evaluations/artifacts/g4_compare_probe_chunk_s_check.json`):

  | Klasse | g4-Form | Form S | Faktor | Partien im Vergleichskorpus |
  | --- | --- | --- | --- | --- |
  | policy | 6,964 | 5,316 | 1,31 | 14.400 |
  | Wuerfel | 7,477 | 4,360 | 1,71 | 3.450 |
  | Ausflug, je Verlauf (Form E gleich Form S) | 3,377 | 2,104 | 1,60 | 11.300 |

  Neben dem policy-Chunk lief 13 s lang eine fremde Sonde auf einem Thread (Dateilesen, 01:53:35 bis 01:53:48); die Zahl ist
  damit streng genommen GEBREMST, die Groesse hoechstens gering. Die Herleitung aus dem Profil (4,244 s, rund 19.600 Partien)
  war zu optimistisch und ist verworfen.
- **Vergleichskorpus gebaut, nicht gelaufen:** Rezept `models/entity_g4_compare_generation.recipe.json`, Kette
  `tools/chains/entity_g4_compare_generation.ps1`, Ausgabe `data/compare_g4_nost`, Anleitung
  `tools/chains/entity_g4_generation_s2_remote.md` Abschnitt 7 (zweite Maschine). Die aufgeloesten Rezeptfelder weichen von den
  g4-Klassen nur in `spec`, `games`, `version` und `MOSAIC_DATA_DIR` ab, die Specs nur in `tiling_leaf_enumeration` und
  `tiling_leaf_round5`. Trainings: Zellen g4-b08 und g4-b09 (`PREREG_entity_g4_experiment_plan.md` par.12).
- **Waechter Wert-Kopf (Nutzer 2026-12-23: *"musst halt schauen dass der value head nicht schlechter wird"*):** mehr Schritte
  duerfen den Wert-Kopf nicht verschlechtern. Der Anlass ist belegt: in g3 Plan T stieg der Value-Val-Verlust ab Epoche 1
  bzw. 2, waehrend die Policy weiter fiel (gelesen: `PREREG_entity_g4_experiment_plan.md` Zeile 621-627; b01s1 Value-Val
  4,147 -> 4,195, Brier 0,1815 -> 0,1846; n 3 Laeufe, Teilmenge 26.000 Partien, 4 Epochen, keine Arena).
  - **Messgroessen je Epoche und je Zelle:** Value-Val-Verlust und Brier aus dem Trainings-Manifest, fuer beide Formen und
    beide Startarten.
  - **Gleiche Messlatte (ENTSCHIEDEN, Nutzer 2026-12-23: *"Ja, g4-Form"*):** beide Formen werden auf DEMSELBEN zurueckgehaltenen Satz gemessen,
    nicht jede auf ihrem eigenen Val-Anteil; die eigenen Val-Saetze stammen aus verschiedenen Suchformen und sind nicht
    vergleichbar. Der gemeinsame Satz ist ein zurueckgehaltener Teil der g4-Form, weil die Linie so spielt; er darf in KEINEM der Trainings-Fenster liegen (Umfang und Schnitt beim Eintragen der Zellen festlegen). **Festgelegt 2026-12-25:** die 100 Dateien des g4-Val-Satzes (`PREREG_entity_g4_experiment_plan.md` par.12h).
  - **Lesart:** steigt der Value-Val-Verlust der Vergleichsform ueber die Epochen staerker als der der g4-Form, wird das im
    Verdikt als eigener Befund gefuehrt und nicht mit dem Arena-Ergebnis verrechnet. Eine Zahlenschwelle ist NICHT gesetzt
    (kein Handwert); die Streuung zwischen den 2 Seeds je Zelle ist das Mass dafuer, was als Unterschied gilt.
  - **Gegenrichtung (HERLEITUNG):** die Vergleichsform bekommt mehr Schritte ueber MEHR PARTIEN, nicht ueber mehr Epochen.
    Der g4-Plan liest den Wert-Kopf als datenhungrig (Zeile 634-636: je Partie ein Ausgang); mehr Partien koennten ihm also
    eher helfen. Ob das die schwaecheren Suchziele aufwiegt, ist genau die Frage des Vergleichs.

**Kaltstart oder Warmstart fuer die Vergleichs-Trainings? (Nutzer 2026-12-21: *"die frage ist ob ein kaltstart nicht sogar
aussagekräftiger ist. aber da bin ich mir unsicher"*; Nutzer-Entscheid offen, VORSCHLAG):**
- **Warmstart ist die betriebliche Frage:** Plan T4 trainiert im Warmstart aus g3-b31 (gelesen: g4-Plan Zeile 282). So
  entstehen die Netze der Linie, also zeigt nur der Warmstart, was der Korpus im echten Ablauf bringt.
- **Warmstart verduennt und faerbt (HERLEITUNG):** beide Netze erben dieselben Gewichte, der Unterschied von 20.000 Partien
  wirkt nur als Feinschliff; und die Startgewichte stammen aus einem Korpus OHNE ST und S in der Erzeugung (g3), sind also
  nicht neutral gegenueber den beiden Formen. Derselbe Einwand steht als F7 in `PREREG_entity_net_tiling.md`
  ("Information oder Warmstart-Erbe?").
- **Kaltstart trennt sauberer, beantwortet aber eine andere Frage:** was lernt ein Netz NUR aus diesem Korpus. Risiko: beide
  Netze bleiben schwach, und ein Unterschied bei schwachen Netzen muss sich nicht auf die Linie uebertragen.
- **Vorschlag: beides, der Kaltstart kostet nur EINE zusaetzliche Zelle.** Der g4-Plan fuehrt schon einen Kaltstart mit 2
  Schichten auf dem g4-Fenster als Vergleich zu T6 (gelesen: g4-Plan Zeile 290-291). Dieser Lauf ist zugleich der
  Kaltstart-Bezug in g4-Form; dazu kommt ein Kaltstart auf dem Fenster mit ersetzter Klasse, 2 Seeds. Zeigen Warm- und
  Kaltstart dasselbe Vorzeichen, ist der Befund belastbar; weichen sie ab, ist das Warmstart-Erbe sichtbar gemacht, und fuer
  das g5-Rezept zaehlt der Warmstart (so wird trainiert).
- **ENTSCHIEDEN (Nutzer 2026-12-22: *"warm und kaltstart"*):** die Vergleichs-Trainings laufen in BEIDEN Formen. Offen bleibt nur, ob der Kaltstart je ersetzter Klasse eine eigene Zelle bekommt oder nur fuer ein Fenster laeuft (haengt an der Lesart der 20.000 Partien).

**Vergleichskorpus liegt (2026-12-24, zweite Maschine):** `data/compare_g4_nost`, Suchform S ohne ST, Erzeuger g3-b31s1. Einheit Partien:
Policy 14.400, Wuerfel 3.450, Ausflug 11.320 (geplant 11.300); laut Bericht 0 unvollstaendig, 0 doppelt. 2.917 Partiedateien, sha256 jeder Datei nach dem
Kopieren gegen die Liste der zweiten Maschine geprueft, keine Abweichung. Vorbehalte aus dem Bericht: die Laufzeit der Ausflug-Klasse ist
GEBREMST (Kopiervorgang daneben), zwei Pausen durch den Nutzer, zwei Policy-Manifeste ohne `laufzeit`-Block. Fuer einen Kostenvergleich taugt
die Ausflug-Klasse damit nicht.

**ERGEBNIS Warmstart (2026-12-25): der Korpus ohne ST traegt.** g4-b08 gegen g4-b01, gepaarte Arena ohne ST auf beiden Seiten: +2,73
Punkte je Partie (SE 0,55, z +4,93, 80 Bloecke, 800 Partien; Seeds +4,33 und +1,14), Wert-Kopf nicht schlechter. Kennzahlen und
Vorbehalte: `PREREG_entity_g4_experiment_plan.md` par.12l. Der Kaltstart-Vergleich g4-b09 entfaellt (dort par.12k Nr. 4).
- **ENTSCHIEDEN (Nutzer 2026-12-25: *"st verwenden wir nicht mehr in der erzeugung"*):** ab g5 wird ohne ST erzeugt. S bleibt an, wie im gemessenen Korpus; die Huelle faellt weg (Nutzer 2026-12-27, `PREREG_entity_g4_experiment_plan.md` par.12u). Der Start der
  g5-Erzeugung braucht ein eigenes Nutzer-Wort.
- **Grenze:** gemessen ist mehr billige gegen weniger teure Partien bei gleicher Rechenzeit, nicht ST bei gleicher Partienzahl.
- **Hebel 3 bis 5** verbilligen die Aufzaehlung von ST (par.5 bis par.7); ohne ST in der Erzeugung haben sie dort keinen Nutzen und ENTFALLEN. Damit
  entfaellt auch die Frage nach dem Arena-Preis je Hebel (par.13 Nr. 7).

## par.15 Hebel 10 vorab: Thread-Skalierung und Heap-Verdacht (registriert 2026-12-22 VOR dem Lauf; Nutzer: *"Ja, nach Seed 1"*)

**Anlass.** Auftrag der Zweitmaschine (16 Kerne): der Worker nutzt mit `--threads 16` im Mittel 7,9 Kerne (n 600
Messpunkte, Get-Counter), 25 Threads sind langsamer als 16 (7,34 gegen 5,94 s je Partie, je n 150 Partien, s2-policy).
Gegenprobe hier (2026-12-22, s1-dice, eine Stichprobe ueber 90 s, Get-Process): 6,20 Kerne bei `--threads 10`, davon 0,39
Kernelzeit. Beide Maschinen nutzen also nur rund 50 bis 60 Prozent ihrer Threads.

**Gelesen (Code, 2026-12-22):**
- Jede Partie laeuft in einem eigenen Thread (`engine/src/self_play/watchdog.rs:57`, Aufruf `self_play.rs:610`), der
  rayon-Thread wartet in `recv_timeout`. Daher 3 x Threads im Prozess (16 + 16 + 16 auf der Zweitmaschine, 10 + 10 + 13 hier);
  ein zweiter Inferenz-Pool existiert nicht.
- Kein Mutex in `engine/src/entity_infer.rs`. Ein globaler Mutex je Blattauswertung mit zweitem Durchlauf:
  `record_perspective_divergence` (`engine/src/net_mcts/round_estimates.rs:223`, Aufruf `leaf_eval.rs:394`), kurzer
  kritischer Abschnitt.
- Jede Vorwaertsrechnung legt ihre Puffer neu an (`BlockScratch::new`, `entity_infer.rs:795-801`, Aufruf `:1987`;
  `vec!`-Zeilen `:1943-2036`; 36 Tokens je Stellung, `:110`; Netz d = 48, 2 Bloecke laut Lademeldung `[entity_infer]` des
  Laufs, also bei 2 Stellungen je Aufruf z. B. `z` 72 x 48 x 4 B = 13,8 KB, `qkv` 41,5 KB, HERLEITUNG). Kein eigener Allokator (`global_allocator` nicht im Engine-Code),
  also der Windows-Prozess-Heap.
- Vorbefund `PREREG_arena_concurrent_board_calls.md` par.7: 761 us je Zeile bei fuenf gleichzeitigen Partien gegen 316 bis
  369 us mit einem Thread (Faktor 2,4); mit tract war Gleichzeitigkeit beim Bau schneller (par.2 dort).

**Verdacht (UNGEPRUEFT):** die Threads warten am Heap (Anforderungen ueber der Grenze des schnellen Heap-Teils laufen ueber
eine gemeinsame Sperre; Seitenfehler durch Freigeben und Wiederanfordern). Gegenhypothesen: geteilte Kerne bzw.
Speicherbandbreite unter AVX2 (Urteil board_calls par.8), Leerlauf am Chunk-Ende.

**Messung.** `tools/probes/selfplay_cost_profile.py --native`, Modell `models/alphazero_g3-b31s1_moments_leafeu.onnx`, Spec
`models/g3-b31s1_st.spec.json`, `--env MOSAIC_SINGLE_PASS_OTHER_VAL=0`, 20 Partien in EINEM Aufruf (`--chunk 20`), Seed
20269500, gleiche Partien in allen Armen; Arme `--threads` 1, 5, 10, 12. Exklusiv, Kette
`tools/chains/selfplay_thread_scaling.ps1`, Statusdatei `logs/selfplay_thread_scaling.status`. Dazu systemweit
Kontextwechsel/s und Seitenfehler/s (Get-Counter, 2 s). Das Profil laeuft mit (Aufschlag gleich in allen Armen).

**Groessen je Arm** (Grundmenge die 20 Partien, Einheit je Angabe): Wanduhr s je Partie; CPU-s je Partie (`cpu_s` / 20);
Thread-s je Partie (`total_selfplay_ns` / 20, Summe der Partiedauern); us je Netzzeile (`je_netz`); Auslastung
= CPU-s / Thread-s.

**Lesart (vorab):**
- **Warten** (Sperre, Heap): Thread-s je Partie steigt von 1 auf 10 Threads um mehr als 30 Prozent, CPU-s je Partie
  steigt um weniger als die Haelfte dieses Anstiegs, und die Auslastung faellt unter 0,8. Dann lohnt der Bau
  "Puffer je Thread wiederverwenden" bzw. ein anderer Allokator (bitgleich zu belegen, Wheel-Neubau, Anker-Invarianz).
- **Hardware** (Kerne, Bandbreite): Thread-s und CPU-s je Partie steigen gemeinsam, Auslastung ueber 0,8. Dann ist der
  Hebel per Code klein; Thread-Zahl je Maschine nach Durchsatz waehlen (`docs/additional_machine.md` Abschnitt 0a).
- **Chunk-Ende:** Thread-s je Partie bleibt innerhalb von 30 Prozent, aber Wanduhr x Threads / 20 liegt deutlich ueber
  Thread-s je Partie. Dann Chunk als Vielfaches der Thread-Zahl (aendert die Seeds, Nutzer-Entscheid).
- Mischformen werden als solche berichtet, nicht in eine Klasse gezwungen.

**ERGEBNIS par.15 (2026-12-22, exklusiv, Hauptmaschine 6 Kerne / 12 logische Prozessoren, Kette 1.090 s):** Grundmenge je
Arm dieselben 20 Partien (Seed 20269500, ein Aufruf, je Arm 4.098 Records; gleich nur nach Anzahl geprueft, nicht Feld fuer
Feld), Artefakte `evaluations/artifacts/selfplay_cost_profile_thread_scaling_t{1,5,10,12}.json` und
`selfplay_thread_scaling_counters.txt` (Mittel ueber n = 329 / 95 / 56 / 56 Zaehlerpunkte).

| Threads | Wanduhr s je Partie | CPU-s je Partie | Thread-s je Partie | Auslastung CPU/Thread | us je Netzzeile | Netz-s je Partie | Wanduhr x Threads / Partien | Kontextwechsel/s | Seitenfehler/s |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | 33,14 | 33,05 | 33,02 | 1,00 | 182 | 25,75 | 33,14 | 9.851 | 17.233 |
| 5 | 9,69 | 42,30 | 42,56 | 0,99 | 236 | 33,34 | 48,45 | 10.535 | 53.532 |
| 10 | 5,74 | 46,36 | 48,37 | 0,96 | 246 | 34,84 | 57,35 | 42.950 | 86.229 |
| 12 | 5,76 | 48,12 | 51,48 | 0,93 | 262 | 37,10 | 69,12 | 43.397 | 85.997 |

**Lesart nach der Vorab-Regel: HARDWARE, nicht Warten.** Von 1 auf 10 Threads steigt die Thread-Zeit je Partie um 46 Prozent
und die CPU-Zeit um 40 Prozent, gemeinsam; die Auslastung bleibt bei 0,96. Die Threads rechnen also, sie warten kaum
(hoechstens rund 4 Prozent ihrer Partiezeit). Die Mehrkosten sitzen in der Netz-Inferenz: 182 auf 246 us je Zeile (+35
Prozent), Netz-s je Partie 25,8 auf 34,8. Das passt zu geteilten Kernen (10 Threads auf 6 physischen Kernen) bzw. Cache und
Bandbreite, wie das Urteil von `PREREG_arena_concurrent_board_calls.md` par.8. **Der Heap-Verdacht ist damit hier nicht
gestuetzt**; ein Allokator-Umbau ist kein Hebel nach dieser Messung (die Seitenfehler steigen mit den Threads, kosten aber
hoechstens die 4 Prozent Wartezeit). 12 Threads bringen gegen 10 nichts (5,76 gegen 5,74 s je Partie).
**Chunk-Ende sichtbar:** bei 10 Threads liegt Wanduhr x Threads / Partien (57,35) um 19 Prozent ueber der Thread-Zeit
(48,37), bei 20 Partien auf 10 Threads (zwei Wellen). Das ist Leerlauf am Ende des Aufrufs, nicht Warten im Spiel.
**Offen (Zweitmaschine):** dort nutzt der Worker 7,9 von 16 Kernen. Nach diesem Befund liegt die Luecke eher ausserhalb der
Partien (Chunk-Ende bei 50 Partien auf 16 Threads, Prozessstart und Netzladen je Chunk) oder an den Kernarten des Laptops;
das klaert nur dieselbe Kette dort (`-ThreadArms 1,8,16`), nach dem Ende von Seed 2. Die sechs Standard-Kennzahlen entfallen:
alle Arme spielen dieselben Partien, die Messung betrifft nur die Rechenzeit.

## par.9a Zielgroesse geaendert: Staerke je Rechenstunde (Nutzer 2026-12-22: *"stärke je rechenstunde"*)

Entscheid zu par.12 Nr. 5. Was sich dadurch aendert (AUSLEGUNG, vom Nutzer nicht im Einzelnen bestaetigt):

- **"Unter 4,5 s je Hauptpartie" (par.9) ist kein Tor mehr**, nur noch Orientierung. Ein Hebel, der das Ziel verfehlt, aber
  Rechenzeit ohne Staerkeverlust spart, bleibt sinnvoll; ST und S werden nicht abgewaehlt, nur weil 4,5 s nicht erreicht
  werden.
- **Die tragende Messung ist der Korpus-Vergleich par.14**: Staerke des trainierten Netzes (gepaarte Arena) gegen die
  Rechenstunden der Erzeugung, g4-Form gegen Vergleichsform. Die Kostenseite steht aus par.2b: ST+S 7,58 s gegen E 3,75 s je
  Hauptpartie, also rund doppelt so viele E-Partien je Rechenstunde (Policy-Klasse, n 50 je Arm, 10 Threads).
- **Lohnschwellen und Reihenfolge der Hebel (par.9) gelten weiter**: jede gesparte Sekunde hebt die Staerke je Rechenstunde,
  solange die Arena-Grenze par.6 haelt.
- **Vergleichsregel ENTSCHIEDEN (Nutzer 2026-12-22: *"Gleiche Rechenzeit"*):** der Korpus-Vergleich laeuft bei gleicher
  RECHENZEIT, nicht bei gleicher Partienzahl; Umfang je Klasse in par.14.
