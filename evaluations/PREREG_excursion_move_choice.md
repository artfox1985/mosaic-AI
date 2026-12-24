<!-- STATUS: ENTSCHIEDEN | Frage: Liefert die heutige Zugwahl des Ausflugs (bester von bis zu 6 Kandidaten nach Netzwert) an Diskrepanz-Stellen mehr lernbaren Fehler bei plausiblem Zug als eine Ziehung aus dem Prior (KataGo-Temperatur) oder der zweitbeste Zug der Suche? | Beleg: R0 bleibt (par.7): die heutige Zugwahl liefert den groessten Wertfehler (b), R1-R0 -0,0017 und R2-R0 -0,0028 Brier mit CI ganz unter 0, n = 1.000 Stellen, Zweitmaschine 2026-12-24. -->
<!-- OFFEN: keine -->
# Ausflug: welche Zugwahl an der Diskrepanz-Stelle?

## par.1 Auftrag und Ausgangslage

Nutzer 2026-12-23 zur Aussage, der zahme Abweichzug passe zum Diskrepanz-Arm: *"messen, und gegebenenfalls auf
unsere situation anpassen"*. Rolle des Ausflugs: Diskrepanz-Arm (`PREREG_entity_deviation_excursion_benefit.md`
par.10.7).

Geprueft im Code 2026-12-23:
- **Stelle:** gewichtetes Reservoir mit einem Platz ueber die Partie, Gewicht Rundenprofil mal KL(Suchziel ||
  Prior) (`engine/src/self_play/excursion.rs:358-372`, `game_loop.rs:492-530`); die KL kommt ohne Netzaufruf aus der
  Suche (`net_drafting_policy.rs:285-289`). Im g4-Rezept nur in der Klasse `s1-excursion` an
  (`models/entity_g4_generation.recipe.json`).
- **Zug:** `deviation_best_action`, Suchzug ausgeschlossen, bis zu 6 Kandidaten gleichverteilt, gespielt der mit der
  besten Netzbewertung des Folgezustands (`deviate.rs:297-341`); danach Einpass-Spec bis zum Ende.
- **Record der Stelle** (eine Datei `selfplay_g3-b31s1-excursion_*` gelesen): erster Record der Ausflugspartie mit
  `deviation.rel == 0`, `branch_kl`, `policy` (Suchziel), `root_child_q`, `played_action`, `valid_actions`,
  `state_exact_fields`. Damit liegt der Zustand vor, die Alternativen lassen sich nachrechnen.

## par.2 Was "besser" heisst (HERLEITUNG)

Der Ausflug soll ein sauberes Wertziel fuer eine Stellung liefern, die das Netz falsch einschaetzt. Zwei Groessen
am Folgezustand des Abweichzugs:
- **Lernbarer Fehler (Ertrag):** wie weit das Netz dort von einer gruendlichen Suche abweicht. Viel Fehler = viel zu
  lernen.
- **Zugverlust (Preis):** wie viel schlechter der Abweichzug ist als der Suchzug, gemessen an derselben Suche. Ein
  grober Fehler liefert zwar Fehler, gehoert aber zum Vielfalt-Arm (Weg C), nicht hierher.

## par.3 Regeln und Messung

**Grundmenge:** Ausflug-Abzweigstellen (`deviation.source == "excursion"`, `rel == 0`) der Klasse
`selfplay_g3-b31s1-excursion` (g4-Korpus Seed 1, 704 Dateien), 1.000 Stellen gleichverteilt ueber Dateien, festes
Seed. Einheit: Wert je Stelle.

**Regeln je Stelle** (alle ohne den Suchzug):
- R0: der gespielte Zug (`played_action`, heutige Regel, exakt aus dem Record).
- R1: Ziehung aus dem Netz-Prior mit Temperatur 1 / 2 / unendlich zu 70 / 25 / 5 % (KataGo, Wu 2019 Anhang D,
  gelesen 2026-12-23; wie `prior_temp` in `PREREG_deviation_diversity_rebuild.md` par.3).
- R2: zweitbester Zug der Suche (hoechste Masse im Suchziel `policy` ausser dem Suchzug).
- R3: gleichverteilt (nur Masstab).
- S: der Suchzug selbst (Bezug fuer den Zugverlust).

**Je Folgezustand** (5 je Stelle, also 5.000):
- Referenz: Arena-Suche des Erzeugers g3-b31 mit 16-fachen Rezept-Sims (`net_search_root_report_states_json_batch`).
- (a) Zugverlust = Referenz-Siegwahrscheinlichkeit(S-Kind) minus die des Regel-Kinds, aus Sicht des abweichenden
  Spielers.
- (b) Wertfehler = Brier von `value_p` des Netzes am Kind gegen die Referenz-Siegwahrscheinlichkeit
  (`net_heads_states_json_batch`).
- (c) Policy-Fehler = KL(Referenz-Suchziel || Prior) am Kind.
- Rauschboden der Referenz: an 200 Kindern eine zweite Referenzsuche mit anderem Seed; die Brier-Differenz der beiden
  ist der Anteil von (b), der Referenzrauschen ist.
- Gepaart je Stelle: R1 - R0, R2 - R0 je Groesse; CI Datei-Bootstrap, 1.000 Ziehungen.
- Beschreibend: Prior des Regel-Zugs, ob er unter den von der Suche besuchten Kindern ist, Runde.

## par.4 Bau

1. **Engine-Einstieg "Aktion auf Zustand anwenden"** (fehlt: unter den 69 Python-Funktionen in `engine/src/lib.rs`
   ist keiner, der eine Aktion aus `valid_actions` auf einen gespeicherten Zustand anwendet; `PyGame` kennt nur
   typisierte Zuege, `py.rs:440-600`). Bauvorschlag: eigenes Modul, eine Funktion
   `apply_action_states_json_batch(states_json, actions_json) -> states_json` ueber `apply_chosen_action` (derselbe
   Pfad wie die Erzeugung, `deviate.rs:328`), Zustand exakt rein und raus. Derselbe Einstieg baut die P-Stufen der
   Basislinie (`PREREG_foreign_position_baseline.md` par.5 Nr. 2). Danach Wheel-Bau und Anker-Invarianz
   (erwartet GRUEN, rein additiv, HERLEITUNG).
   **GEBAUT 2026-12-23:** `engine/src/apply_action_batch.rs` (`apply_action_exact`, Aktion per Dict-Gleichheit
   unter `drafting_actions`, Anwenden ueber `apply_chosen_action`, kein Weiterspielen), Python-Einstieg
   `apply_action_states_json_batch(states_json, actions_json, threads=0)` in `lib.rs`. Vier Rust-Tests gruen
   (Folgezustand gleich der direkten Anwendung fuer jede legale Aktion einer Startstellung, Ablehnung unbekannter
   Aktion, Determinismus, Parse-Fehler), `cargo test --release --no-run` gruen. Wheel 9.449.532 Bytes, SHA-256
   `50b5d66b...4eb7`, Kontrakt-Hash unveraendert `a1741081e1b02a96`. Anker-Drift gegen `hv1_wega` GRUEN
   (`evaluations/artifacts/anchor_wega_drift_apply_action_20261223.json`). Bitgleich-Vergleich `bitcheck-s1-policy`
   auf dem neuen Wheel gegen den Probe-Chunk: 10.282 von 10.282 Records gleich
   (`evaluations/artifacts/g4_wheel_bitcheck_policy_apply_action.json`; 50 Partien, 334,5 s, threads 10).
2. Sonde `tools/probes/excursion_move_choice.py`: Stellenauswahl, Regeln, Kinder ueber den Einstieg, Referenz,
   Netzkoepfe, Auswertung; Fortschrittszaehler, laufzeit-Block.
   **GESCHRIEBEN 2026-12-23, nicht ausgefuehrt** (Maschine exklusiv belegt): `tools/probes/excursion_move_choice.py`,
   gemeinsame Bausteine `tools/probes/position_probe_common.py`, Tests `tools/tests/test_position_probes.py`.
   Bauentscheide gegen par.3, im Rauchtest zu pruefen:
   - Records tragen Aktionen im agent_env-Schema, der neue Einstieg erwartet `action_to_dict`. Abgebildet wird
     ueber die Netz-ID (`neural_net.action_to_id`) plus `moon_order`; je Stelle wird geprueft, dass die ID-Mengen
     von `valid_actions` und den Berichtskindern gleich sind, sonst faellt die Stelle heraus (gezaehlt).
   - `net_heads_states_json_batch` liefert `value`, nicht `value_p`. Erster Bau: Wurzelbericht mit allen
     Sims-Budgets 1. Der Rauchtest 2026-12-23 (50 Stellen, alle verworfen) zeigte, dass dieser Bericht je Stellung
     3 Kinder zu wenig listet (17 legale Aktionen, 14 Kinder; 137/134; 98/95) und sein `root_win_p` den Wert des
     besuchten Kinds enthaelt (Besuchssumme 1). Nutzer-Entscheid 2026-12-23: "Neuer Engine-Einstieg". GEBAUT:
     `net_glance_states_json_batch` (`engine/src/net_mcts/net_glance.rs`): `win_p_leaf` des Ziehenden und Prior
     jeder legalen Aktion am Wurzelknoten der Suche (`make_node`, `root_prior_raw`), kein Suchlauf. Zwei Rust-Tests
     gruen (jede Aktion hat einen Prior, `win_p` bitgleich zu `make_node`; Determinismus, Ablehnung), `--no-run`
     gruen. Die Priors sind nicht renormiert (Summe am Testnetz 0,988); die Sonden normieren. Wheel-Tausch und
     Abnahme stehen aus (Absprache mit der g4-Sitzung, nicht in der Nacht 2026-12-23).
   - S = hoechste Masse im Suchziel `policy`; bei Gleichstand faellt die Stelle heraus (gezaehlt).
   - Referenz-Suchziel = normierte Besuche der Referenzsuche (wie `single_pass_target_quality_probe.py`).
   - Spec: die der Klasse `s1-excursion` (`g3-b31s1_st_onepass.spec.json`), Baumwiederverwendung aus.
   - Kinder ausserhalb des Draftings (Rundenende) haben keine Referenz und werden gezaehlt; gepaart wird nur ueber
     Stellen, an denen beide Regeln einen Wert haben.
   **Rauchtest 2026-12-23** (Wheel mit `net_glance`, installiert von der g4-Sitzung, Engine-Stand `033b4753`;
   Artefakt `evaluations/artifacts/excursion_move_choice_smoke50.json`): 50 Stellen aus 25 Dateien, 250 Kinder
   gewaehlt, 5 Kinder ausserhalb des Draftings (eine Stelle am Rundenende), 10 ohne Referenzwert (zwei Stellen, an
   denen jedes Kind nur eine legale Aktion hat), eine Stelle mit R0 gleich dem Suchzug. Werte je Regel n = 46 bis
   47 Stellen. Rauschboden an 20 Kindern: mittlere |Brier-Differenz| 0,0011. Die Mechanik traegt. Inhaltlich
   ist bei n = 50 nichts zu lesen: alle b-Differenzen schliessen 0 ein. Zugverlust (a) von R1 gegen R0 +0,027
   [0,007; 0,048]. Temperatur-Mischung gezogen: 39 / 8 / 3 von 50.
   **Laufzeit, GEBREMST** (neben einer Arena mit 14 Threads, Sonde mit 4 Threads): 619 s Wanduhr, 12,4 s je Stelle.
   Fuer 1.000 Stellen unter diesen Bedingungen rund 3,4 h (HERLEITUNG, linear); exklusiv mit allen Kernen nicht
   gemessen.
3. Kosten (HERLEITUNG aus 0,42 s je 16-fach-Referenz, `PREREG_entity_deviation_excursion_benefit.md` par.10.8
   Nr. 6): 5.200 Referenzsuchen, rund 36 min. Vorher an 50 Stellen messen.

## par.5 Leseregel (vom Nutzer bestaetigt 2026-12-23: "Leseregel bestätigen")

Schwellen sind Setzungen; gelesen wird die CI.
- **Eine Regel X (R1 oder R2) schlaegt R0**, wenn (b) bei X hoeher ist als bei R0 mit CI ganz ueber 0 UND der
  mittlere Zugverlust (a) bei X um hoechstens 0,05 Siegwahrscheinlichkeit ueber R0 liegt (CI-Obergrenze der
  Differenz). Erfuellen beide, gewinnt die mit dem hoeheren (b).
- **R0 bleibt**, wenn keine Regel das erfuellt.
- (c) wird mitgelesen und entscheidet nur bei Gleichstand in (b) (CI der Differenz X - X' schliesst 0 ein).
- Ist der Rauschboden groesser als die Differenz in (b), gilt das Ergebnis als nicht aufgeloest: Bericht, kein
  Ausgang.
- R3 entscheidet nichts; es zeigt, wo der Zugverlust eines Zufallszugs liegt.

## par.6 Anpassung, falls eine Regel gewinnt

Knopf nur fuer den Ausflug, `MOSAIC_EXCURSION_PICK` (`best` = Default und Bestand, dazu `prior_temp` bzw.
`search_second`), Weg C unberuehrt; Bauform wie `PREREG_deviation_diversity_rebuild.md` par.3/par.4 (eigenes
Modul, Default bitgleich, Tests, Registry). Ob die neue Zugwahl dem Netz mehr bringt, entscheidet danach der
Trainings-Kontrast (`PREREG_entity_deviation_excursion_benefit.md` par.10.6), nicht diese Messung: sie misst
Ertrag und Preis des Materials, nicht den Lerneffekt.

## par.7 Stand

2026-12-23: vorregistriert; Engine-Einstieg und Sonde seither gebaut (par.4), Rauchtest gelaufen.

**2026-12-24: Hauptlauf auf der Zweitmaschine** (`tools/chains/position_probes_remote.md`, Stand `6e7a81a3`; Artefakt
`evaluations/artifacts/excursion_move_choice_remote.json`, sha256 `65274426...` beim Abholen gegen die Hashliste
gleich; Bericht `report_position_probes_remote.md` daneben). Grundmenge: 1.000 Ausflug-Abzweigstellen aus 500 Dateien
`selfplay_g3-b31s1-excursion_*.pkl` (2.500 Abzweigstellen gelesen), Bootstrap ueber Dateien (494 bis 499 Gruppen).
Zaehlung: 2 Stellen wegen Suchziel-Gleichstand ausgelassen, 30 Kinder nicht im Drafting, 127 Kinder ohne Referenzwert
(nur ein legaler Zug, `ein_zug_ohne_wert`). Rauschboden 0,00104 Brier (n = 190 von 200).

| Regel | (a) Zugverlust, Siegw. | (b) Brier Netz gegen Referenz | (c) KL nats |
| --- | --- | --- | --- |
| S (Suchzug) | 0 | 0,0041 | 0,71 |
| R0 (heute) | 0,0177 [0,0127; 0,0230] | 0,0068 [0,0061; 0,0076] | 0,56 |
| R1 (Prior, Temperaturmix) | 0,0270 | 0,0052 | 0,66 |
| R2 (zweitbester Suchzug) | 0,0093 | 0,0042 | 0,65 |
| R3 (gleichverteilt) | 0,0497 | 0,0054 | 0,62 |

Paare (gepaart je Stelle, 95-%-CI): R1-R0 (a) +0,0092 [0,0039; 0,0141], (b) -0,0017 [-0,0024; -0,0010];
R2-R0 (a) -0,0088 [-0,0136; -0,0041], (b) -0,0028 [-0,0036; -0,0021]; R1-R2 (b) +0,0010 [0,0003; 0,0017].

**Verdikt nach par.5: R0 bleibt.** Keine Regel hat ein hoeheres (b) als R0; beide Differenzen liegen mit CI ganz UNTER
0 und betragsmaessig ueber dem Rauschboden (0,0017 und 0,0028 gegen 0,0010), das Ergebnis ist also aufgeloest und
nicht nur "kein Unterschied": an den Diskrepanz-Stellen fuehrt der heutige Bestwert-Kandidat in Stellungen, in denen
das Netz am weitesten von der Referenzsuche weg liegt. Der Preis dafuer ist ein Zugverlust von 0,018 Siegw. je
Ausflug, doppelt so viel wie beim zweitbesten Suchzug (R2), aber ein Drittel des Zufallszugs (R3). Damit entfaellt
der Knopf aus par.6; gebaut war keiner, Rueckbau entfaellt. Die Engine-Einstiege `apply_action_states_json_batch` und
`net_glance_states_json_batch` bleiben: die Basislinie und kuenftige Stellungs-Sonden nutzen sie.

Laufzeit (exklusiv laut Bericht, alle Kerne): 2.350 s, 2,35 s je Stelle; cpu_s/wanduhr_s 6,4 von 16 Kernen im Mittel.
