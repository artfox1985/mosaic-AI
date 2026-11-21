<!-- STATUS: ENTSCHIEDEN | Frage: Waehlt Tessa mit 5.000 Sims oft genug und mit genug Abstand einen anderen Zug als mit 400, dass gezielte tiefe Reanalyse (Hebel B) Lernstoff haette? | Beleg: beide Arme STOP nach par.6: Regret-Ueberschuss -0,003 (Hauptarm) und -0,002 (Lehrer ueber die Rundengrenze, par.4b), je n = 299, beide Intervalle unter 0,005; die tiefe Suche ist ueber Determinisierungen selbst instabil. Hebel B erledigt (par.8). -->

# Vorregistrierung: Vorpruefung fuer Hebel B (tiefe Suche gegen Normalsuche, Dissens und Regret)

**Angelegt 2026-11-21, VOR jedem Bau und jeder Messung.** Nach dem Projektabschluss
(Tessa = v35-b16, 2026-10-09) und nach dem STOP fuer Hebel A
(`PREREG_luck_adjusted_value_targets.md` par.8). Nutzer 2026-11-21 auf die Frage nach dem
weiteren Vorgehen: *"ja, leg die Prereg fuer die B-Vorpruefung an"*.

## par.1 WARUM

Hebel B (aus der Sitzung vom 2026-11-21): aus vorhandenen Stellungen die heraussuchen, in denen
Netz und Suche sich uneinig sind, nur diese mit einem Vielfachen der Sims neu durchsuchen und
daraus neue Policy- und Value-Ziele machen. Gezielte Reanalyse statt neuer Partien.

Der Hebel setzt voraus, dass die tiefe Suche desselben Netzes **oft und spuerbar** anders spielt
als die Normalsuche. Wenn nicht, hat B keinen Stoff, und jeder Bau waere verschwendet. Diese
Prereg misst genau diese Voraussetzung, nicht den Hebel selbst. Ein GO hier heisst "Stoff
vorhanden", nicht "B macht staerker"; das waere ein eigenes Trainings-A/B.

**Absichtlich zirkulaer.** Das Orakel kommt vom selben Netz wie die Normalsuche.
`PREREG_frozen_v3_eval_set.md` par.9 nennt das fuer eine Staerke-Bewertung zirkulaer (ein
Selbst-Orakel saettigt recall@16). Fuer B ist es die richtige Frage: B lernt ja gerade aus der
tieferen Suche desselben Netzes.

**Reichweite der Suche, ausdruecklich (Nutzer-Einwand 2026-11-22: *"macht das ueberhaupt sinn?
wir gehen ja nicht ueber das drafting in die naechste runde?"*):** Tessas Suche endet am
pseudo-terminalen Blatt am Ende des Draftings der laufenden Runde; dort bewertet das Netz. Durch
das Tiling und in die naechste Runde sucht sie nicht, weil `round_transition_leaf` in Tessas
Spec fehlt und der Default 0 ist (`engine/src/net_mcts.rs:665`,
`models/frozen_champions/v35-b16/spec.json`); die Blatt-Variante ist negativ gemessen
(`PREREG_round_transition_search_sampling.md` par.17.9). Mehr Sims rechnen also nur INNERHALB
der Runde tiefer (Gegner-Antworten, Kuppelstapel-Kombinationen, Mittelung ueber die
Rundenende-Blaetter). Alles ueber die Rundengrenze bleibt das Urteil desselben Netzes, und genau
dort liegt die bekannte Schwaeche (Spalten vollenden, laut Memory "Champion vollendet keine
Spalten", hier nicht nachgelesen). **Ein GO hiesse darum nur "Taktik innerhalb der Runde hat
Stoff", nicht "B behebt, was Tessa fehlt".** Ein STOP erledigt B ganz.

**Lehre aus Hebel A, eingebaut:** ein Unterschied, den das Netz ausgibt, ist nicht automatisch
ein echter Unterschied (par.8 dort: beta 0,17, ueberwiegend Schaetzrauschen). Darum hat diese
Prereg zwei Rauschboeden (par.4) und liest nur den UEBERSCHUSS ueber sie.

## par.2 GRUNDMENGE

`evaluations/frozen_eval_set_v3.pkl`, 1.800 Zustaende aus 400 b01-Sockelpartien
(`PREREG_frozen_v3_eval_set.md` par.7). Davon tragen beim v21-Orakel 1.144 ein Label
(`evaluations/artifacts/frozen_v3_oracle_labels_v21.json`, Manifest: 507 Nicht-Drafting,
19 Startplatzierung, 130 PendingDomeChoice ausgeschlossen). Erwartet wird dieselbe Teilmenge;
der Lauf schreibt die tatsaechliche Zahl.

**Nur Drafting, nur Runden 1-4.** `net_search_state_json` sucht nur im Drafting
(`engine/src/lib.rs`, Doku-Kommentar ueber `net_search_state_json`). Runde 5 faellt heraus, weil
die Bruecke in `tools/oracle_metrics.py` dort einen eigenen Loeserpfad nimmt (`_search_side`,
`round_no >= 5`) und das Netz Runde 5 spielt (`PREREG_r5_net_vs_solver.md`, laut Memory, hier
nicht nachgelesen). Tiling-Entscheide sind damit NICHT abgedeckt; ein Befund gilt fuer das
Drafting.

Die Stellungen stammen aus b01-Partien, nicht aus Tessa-Partien. Fuer die Frage "gibt es
Dissens" ist das hinnehmbar (die Zustaende sind realistisch, Runden 1-4); eine Verteilungsverschiebung
gegenueber Tessas eigenem Self-Play ist moeglich und wird nicht korrigiert.

## par.3 VORHANDENE BAUSTEINE (geprueft 2026-11-21)

- `tools/build_frozen_oracle_labels.py`: baut Orakel-Labels per `net_search_state_json`, Seed je
  Zustand aus SHA-256 des Zustands, `--model`, `--sims`, `--set`, `--out`. Kein `--spec`.
- `tools/oracle_metrics.py --search-sims N --search-model M --spec S`: sucht je Zustand mit N Sims,
  ohne Wurzelrauschen, Seed aus dem Label (`lbl["seed"]`), und vergleicht mit dem Orakel
  (`search_row`: `search_move_is_oracle_top1`, `a1_hit_top3`; `aggregate_search` je Runde).
  `--spec` wird VOR dem Engine-Import in Env-Knoepfe uebersetzt.
- Die Suchknoepfe werden aus der Umgebung gelesen (z.B. `MOSAIC_GUMBEL_C_SCALE`,
  `engine/src/net_mcts.rs:4868`). Damit wirkt eine Spec auch im Orakel-Bau, wenn die Umgebung
  dort gesetzt ist.
- Tessa: `models/frozen_champions/v35-b16/model.onnx` und `spec.json`.
- Die Orakel-Labels tragen je Kandidat `mcts_q` und `mcts_visits` (geprueft am v21-Orakel).
  Daraus ist der Regret eines beliebigen Zuges im Orakelbaum ablesbar.

## par.4 BAU UND MESSUNG

**Bau (klein):**

1. `build_frozen_oracle_labels.py` bekommt `--spec` (gleiche Uebersetzung in Env-Knoepfe wie
   `oracle_metrics.py`, vor dem Engine-Import) und `--seed-salt` (Default 0 = Bestandsverhalten;
   ungleich 0 mischt den Salz in den SHA-256-Seed, fuer den Rauschboden).
2. `oracle_metrics.py`: je Zeile zusaetzlich `regret = q_orakel(top1) - q_orakel(suchzug)`, mit
   `mcts_q` aus dem Orakel-Label; Einheit Gewinnerwartung des Spielers am Zug, [0,1]. Zuege, die
   im Orakelbaum keinen Eintrag haben, zaehlen als eigener Ausschlussgrund, nicht als Regret 0.

**Gebaut als** (2026-11-21, vor dem Hauptlauf): statt der zwei Umbauten eine eigene Sonde
`tools/probes/deep_search_disagreement_probe.py`, die dieselben Engine-Einstiege
(`net_search_states_json_batch`, Seed-Schema wie `build_frozen_oracle_labels.state_seed`, bei
Salz 0 identisch) und `spec_env.apply_spec_env` nutzt, parallel ueber Worker-Prozesse. Die
Bestandswerkzeuge bleiben unveraendert. Zug = der GEWAEHLTE Zug (`chosen`, Gumbel), also der
Zug, den Self-Play spielen wuerde; Identitaet ueber `neural_net.action_to_id`. Gegenprobe (c)
laeuft als Kindprozess ohne Spec. Grundmenge nach den Ausschluessen: **915 Zustaende** (1.800
minus 507 Nicht-Drafting, 19 Startplatzierung, 130 PendingDomeChoice, 229 Runde 5); die 1.144
aus par.2 enthielten Runde 5. Rauchtest (24 Zustaende, tiefe Suche @800) lief vor dem
Hauptlauf, alle drei Gegenproben gruen; Schwellen und Kennzahlen danach unveraendert.

**Laeufe (alle mit Tessa-Modell UND Tessa-Spec, ohne Wurzelrauschen):**

- **O5k:** Orakel @5000, Seed-Salz 0, alle gelabelten Zustaende.
- **O5k':** Orakel @5000, Seed-Salz 1, Teilmenge von 300 Zustaenden (fester Zufallsauszug,
  Seed 20261121, geschichtet nach Runde). Rauschboden der tiefen Suche.
- **S400:** Suche @400 gegen O5k (Seed aus dem Label, also dieselbe Determinisierung).
- **S400':** Suche @400 mit Seed-Salz 1 gegen S400. Rauschboden der Normalsuche.

**Kennzahlen je Runde und gepoolt R1-4** (n = Zustaende, Grundmenge par.2):

- D = Anteil, in dem der S400-Zug nicht O5k-top1 ist.
- D_floor = Anteil, in dem der O5k'-top1 nicht O5k-top1 ist (auf den 300).
- R = mittlerer Regret des S400-Zugs in O5k; R_floor = mittlerer Regret des O5k'-top1 in O5k.
- **Ueberschuss:** dD = D - D_floor, dR = R - R_floor, je mit 95-%-Bootstrap ueber Zustaende
  (fuer den Vergleich auf den gemeinsamen 300).
- Nebenbei: Anteil Zustaende mit Regret >= 0,02 ("spuerbar"), und D_400 = Dissens S400 gegen S400'
  (wie zufaellig ist die Normalsuche selbst).

**Nachtraegliche Diagnose (eingetragen 2026-11-22 WAEHREND des Hauptlaufs, vor jeder Sicht auf
seine Zahlen; NICHT Teil der Leseregel par.6):** D, R und D_400 aufgeschluesselt nach der Zahl der
bis zum Rundenende verbleibenden Drafting-Entscheide, in drei etwa gleich grossen Klassen (wenig /
mittel / viel). Erwartung: mit wenig Rest ist der Baum schon @400 fast vollstaendig, Dissens kann
dann nur aus der Determinisierung kommen (D nahe D_400); mit viel Rest hat die tiefe Suche
Spielraum. Die Zaehlung wird aus dem gespeicherten Zustand ueber `record_index` gerechnet, kein
neuer Lauf; ihre Definition wird VOR der Auswertung an `docs/engine_manual.md` oder am Code
geprueft und hier nachgetragen, nicht aus den Regeln abgeleitet.

**Standard-Kennzahlen (CLAUDE.md):** entfallen alle sechs mit Begruendung: es werden keine Partien
gespielt, nur einzelne Zustaende durchsucht. Reihen-, Spalten-, Strafleistenauslastung, Punkte
je Wertungsplatte, eigene Punkte und Margin existieren auf dieser Grundmenge nicht.

## par.4b ZUSATZARM: der Lehrer schaut ueber die Rundengrenze (registriert 2026-11-22, waehrend des Hauptlaufs, vor jeder Sicht auf seine Zahlen)

**Nutzer 2026-11-22:** *"das muessten wir evtl. umbauen. wenn die sims die rundengrenze erreichen,
soll der solver das tiling durchfuehren und dann in die naechste runde schauen"*, praezisiert:
*"das waere eigentlich nur fuer die 5000 sims gedacht"*. Also: nur der LEHRER (die tiefe Suche,
die in B die Labels liefern wuerde) sieht ueber die Rundengrenze; Tessa im Spiel bleibt bei 400
Sims und Bestands-Spec.

**Warum das die Lage aendert:** die Reichweiten-Einschraenkung aus par.1 trifft dann den Lehrer
nicht mehr. Ein Lehrer, der das Tiling loest und die naechste Runde bewertet, erzeugt Ziele mit
Wissen ueber die Rundengrenze, also genau dort, wo die reine Rundensuche nicht hinkommt. Das
Gegenargument aus `PREREG_round_transition_search_sampling.md` par.17.8/17.9 (Variante B flach,
weil @400 nur 1,64 % der Blaetter das Rundenende erreichen) betraf den NORMALBETRIEB und gilt
fuer einen Lehrer mit 5.000 Sims nicht unmittelbar; wie oft die Grenze @5000 erreicht wird, ist
nicht gemessen.

**Billige erste Form, ohne Umbau:** der vorhandene Knopf `round_transition_leaf = 1` (Variante B,
`engine/src/net_mcts.rs:1231-1242`): am Rundenende-Blatt loest der exakte Loeser das Tiling
beider Seiten, es wird EINE Neubefuellung gezogen, und das Netz bewertet den Zustand in der
naechsten Runde. Ein echtes WEITERSUCHEN in der naechsten Runde (Zufallsknoten mit eigenem
Teilbaum) ist NICHT gebaut und waere ein eigener Bau mit eigener Prereg, nur wenn dieser Arm
traegt.

**Laeufe** (Tessa-Modell, Spec = Tessa-Spec plus `round_transition_leaf: 1`, ohne
Wurzelrauschen, dieselben Seeds wie par.4):

- **O_rt:** Lehrer @5000 mit Knopf, Salz 0, alle 915 Zustaende.
- **O_rt':** dasselbe, Salz 1, dieselbe Teilmenge von 300 Zustaenden wie O'. Rauschboden.
- S400 aus dem Hauptlauf (Bestands-Spec) wird wiederverwendet, nicht neu gerechnet.

**Kennzahlen:** wie par.4, mit O_rt an Stelle von O: D_rt, R_rt (Regret des S400-Zugs im Baum
O_rt), D_rt_floor und R_rt_floor aus O_rt', Ueberschuss dD_rt und dR_rt auf den gemeinsamen 300.
Dazu **K = Anteil, in dem der O_rt-Zug nicht der O-Zug ist** (kippt der Blick ueber die Grenze
die Wahl des Lehrers?), gegen den Boden D_floor aus par.4 (O' gegen O); beide Rauschquellen
gehen in den Boden ein, er ist also eher zu niedrig (Herleitung).

**Leseregel:** dieselben Schwellen wie par.6, auf dD_rt und dR_rt. Ein GO ueber diesen Arm heisst
"ein Lehrer mit Blick ueber die Rundengrenze hat Stoff" und waere der staerkere Befund fuer B als
ein GO aus par.6. Zwei Arme mit derselben Schwelle verdoppeln die Chance auf ein zufaelliges GO;
deshalb gilt ein GO nur, wenn auch K ueber seinem Boden liegt (untere 95-%-Grenze von K - D_floor
> 0), sonst Nutzer-Entscheid.

**Bau:** die Sonde braucht eine getrennte Spec fuer die tiefe Suche (`--deep-spec`, eigener
Worker-Pool, weil die Knoepfe je Prozess einmal gelesen werden) und einen Modus, der S400 aus dem
Hauptlauf-Artefakt liest. Spec-Datei: Kopie der Tessa-Spec mit `round_transition_leaf: 1`.
Kosten ungemessen (Kostentor fuer @400 in par.17.8 dort, hier nicht nachgelesen); geschaetzt
rund eine Stunde fuer O_rt plus O_rt', abhaengig davon, wie oft @5000 die Grenze erreicht wird.

## par.5 GEGENPROBEN

- (a) `root_candidates_mismatch` = 0 in O5k (wie in den Bestands-Orakeln).
- (b) S400 reproduziert sich: zweimal mit Salz 0 ergibt Zug fuer Zug dasselbe (Determinismus
  unter Last; an 50 Zustaenden).
- (c) Spec wirkt: an 50 Zustaenden ohne `--spec` gegen mit `--spec` muessen sich Suchzuege oder
  Besuchsverteilungen unterscheiden. Sind sie identisch, ist die Spec nicht angekommen, und
  der Lauf misst nicht Tessa.

## par.6 LESEREGEL (vor dem Lauf festgelegt)

Auf die untere Grenze des 95-%-Intervalls, gepoolt R1-4:

- **GO fuer eine B-Prereg** (Trainings-A/B mit Reanalyse-Labels) bei dD >= 0,10 UND dR >= 0,005.
- **STOP** bei dD < 0,03 ODER dR < 0,002: die tiefe Suche spielt im Rahmen ihres eigenen Rauschens
  wie die Normalsuche; B hat in dieser Form keinen Stoff.
- **Dazwischen: Nutzer-Entscheid**, mit der Aufschluesselung je Runde.

Die Schwellen sind gesetzt, nicht hergeleitet. Einordnung (Herleitung, nicht gemessen): je Runde
gibt es 34-36 Drafting-Records fuer beide Spieler zusammen (`PREREG_luck_adjusted_value_targets.md`
par.1), also rund 70 eigene Drafting-Entscheide je Spieler in R1-4. Ein Regret-Ueberschuss von
0,005 je Entscheid waere, grob und nicht additiv gerechnet, eine Groessenordnung, ueber die zu
reden lohnt; 0,002 waere es nicht.

## par.7 KOSTEN

Ungemessen fuer Tessa. Bezug: v21-Orakel @5000 auf 1.144 Labels 3.549 s Wanduhr
(`frozen_v3_oracle_labels_v21.json`, `laufzeit`, nachgetragen), `docs/measured_runtimes.md`
nennt 88,8 min fuer einen 1.144-Labels-Bau. Geschaetzt also O5k rund 1-1,5 h, O5k' rund
0,3-0,5 h, S400 und S400' je wenige Minuten. Exklusiv als CPU-Auftrag nach
`/mosaic-measurement-run`; jeder Lauf schreibt seinen `laufzeit`-Block.

## par.8 ERGEBNIS

### Hauptarm (Lauf 2026-11-22)

`tools/probes/deep_search_disagreement_probe.py` mit Default-Argumenten (Tessa-Modell und
-Spec, @400 gegen @5000, 6 Worker, Seed 20261121), Artefakt
`evaluations/artifacts/deep_search_disagreement_precheck.json`. Grundmenge: 915
Drafting-Zustaende der Runden 1-4 aus frozen_v3, Rauschboden auf 299 davon (Auszug geschichtet
nach Runde; 300 angefragt, Rundung). Laufzeit 2.637,3 s Wanduhr, davon tiefe Suche 1.458,4 s
(915 Zustaende) und 496,8 s (299), Normalsuche je rund 320 s; 2,88 s je Zustand ueber alles.

**Gegenproben (par.5), alle GRUEN:** (a) 0 Abweichungen der Wurzelkandidaten in O; (b) 50 von 50
Normalsuchen bei gleichem Seed Zug und Besuche identisch; (c) ohne Spec weichen 26 von 50
Zustaenden in Zug oder Besuchen ab, die Spec wirkt also.

**Kennzahlen, gepoolt R1-4** (Einheit Zug-Anteil bzw. Gewinnerwartung des Spielers am Zug):

| Groesse | Wert | 95 % | n |
| --- | --- | --- | --- |
| D: S400-Zug ist nicht der O-Zug | 0,337 | 0,306..0,367 | 915 |
| R: mittlerer Regret des S400-Zugs in O | 0,0098 | 0,0075..0,0120 | 915 |
| D_400: S400 gegen S400 mit anderem Seed | 0,117 | 0,097..0,138 | 915 |
| D_floor: O' (anderer Seed) gegen O | 0,254 | | 299 |
| R_floor: mittlerer Regret des O'-Zugs in O | 0,0122 | | 299 |
| **dD = D - D_floor** | **0,114** | **0,057..0,174** | 299 |
| **dR = R - R_floor** | **-0,0027** | **-0,0069..0,0016** | 299 |

**Leseregel par.6: STOP**, ueber dR (untere Grenze -0,0069 < 0,002). dD laege mit 0,057 im
Zwischenbereich; die ODER-Regel entscheidet.

**Je Runde** (dD, dR mit 95 %, n Rauschboden 77 / 78 / 70 / 74): R1 0,078 (-0,026..0,182) /
-0,0091 (-0,0195..-0,0004); R2 0,064 (-0,064..0,192) / -0,0025 (-0,0104..0,0054); R3 0,100
(-0,014..0,200) / -0,0065 (-0,0136..0,000); R4 0,216 (0,095..0,324) / +0,0074 (-0,0017..0,0181).
Runde 4 ist die einzige mit klar positivem Dissens-Ueberschuss und positivem Regret-Punktwert;
ihr Regret-Intervall schliesst 0 ein. Vier Runden einzeln gelesen sind vier Chancen auf einen
Zufallstreffer; als Befund nicht tragfaehig, als Spur notiert.

**Nachtraegliche Diagnose (par.4, nicht Teil der Leseregel)**, Artefakt
`evaluations/artifacts/deep_search_disagreement_precheck_by_rest.json`. Die Zahl der
verbleibenden Drafting-Entscheide ist aus dem Zustand nicht exakt ablesbar (ein Zug nimmt alle
Steine einer Farbe, dazu Plattenpflicht und Chips, `docs/engine_manual.md` "Phase 1: Drafting").
Ersatzgroesse **Restmaterial** = Steine auf allen Fabriken (Sonne, Mondstapel, grosse Fabrik)
plus noch liegende Bonuschips; Plattenpflicht nicht enthalten. Tertile:

| Restmaterial | n | D | R | D_400 | D_floor (n) | dD (95 %) | dR (95 %) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 0-8 | 331 | 0,136 | 0,0027 | 0,076 | 0,088 (114) | 0,079 (0,009..0,158) | -0,0025 (-0,0066..0,0006) |
| 9-17 | 307 | 0,456 | 0,0166 | 0,202 | 0,366 (101) | 0,109 (0,000..0,218) | -0,0034 (-0,0125..0,0066) |
| 18-25 | 277 | 0,444 | 0,0108 | 0,072 | 0,345 (84) | 0,167 (0,048..0,298) | -0,0022 (-0,0113..0,0069) |

**Lesart (Herleitung, nicht gesondert gemessen):**

1. **Die tiefe Suche ist ueber Determinisierungen selbst instabil.** Mit anderem Seed (andere
   Mischung des verdeckten Bestands) waehlt sie in 25 % der Faelle einen anderen Zug, bei viel
   Restmaterial in 35 %, und der Zug der Wiederholung ist im ersten Baum im Mittel SCHLECHTER
   bewertet (0,0122) als der Zug der Normalsuche (0,0098). Die Normalsuche ist stabiler (D_400
   0,117, bei viel Restmaterial 0,072): mit 400 Sims traegt die Policy des Netzes die Wahl, mit
   5.000 die Suche, und die passt sich der einen gezogenen Welt an.
2. **Mehr Sims liefern darum keine bessere Wahrheit, sondern eine andere Zufallswelt.** Der
   Dissens-Ueberschuss ist echt (dD > 0), aber er kostet im Baum der tiefen Suche nichts (dR um
   0): wo die beiden abweichen, ist der 400er-Zug nach dem Urteil des Lehrers nicht schlechter als
   das, was der Lehrer selbst bei anderem Seed waehlt.
3. **Folge fuer Hebel B:** ein Lehrer aus EINER Determinisierung mit 5.000 Sims taugt nicht als
   Zielquelle; er wuerde Rauschen der gezogenen Welt als Label einspeisen. Ein brauchbarer Lehrer
   muesste ueber mehrere Determinisierungen mitteln. Das ist nicht gemessen; im Spiel hat
   Mehrfach-Determinisierung mit k = 4 signifikant geschadet (`PREREG_ismcts_determinizations.md`,
   Kopf, geprueft: McNemar p 0,0026, Stand 2026-08-10, aelteres Netz); als Lehrer offline waere es
   eine andere Frage.
4. **Folge fuer den Zusatzarm par.4b:** er zieht am Rundenende zusaetzlich EINE Neubefuellung, also
   eine weitere Zufallsquelle in derselben einzelnen Determinisierung. Nach Punkt 1 ist ein hoher
   eigener Rauschboden zu erwarten (vor seinem Lauf geschrieben; Ergebnis unten).

**Standard-Kennzahlen:** entfallen alle sechs (keine Partien, par.4).

### Zusatzarm par.4b (Lauf 2026-11-22)

`deep_search_disagreement_probe.py --base-from evaluations/artifacts/deep_search_disagreement_precheck.json`,
Lehrer-Spec `models/v35-b16_rt_leaf_on.spec.json` (Tessa-Spec plus `round_transition_leaf: 1`),
Artefakt `evaluations/artifacts/deep_search_disagreement_rt_leaf.json`. S400, O und O' aus dem
Hauptlauf; die Sonde bricht ab, wenn Grundmenge oder Rauschboden-Teilmenge abweichen (tat sie
nicht). Laufzeit 1.988,1 s (O_rt 1.565,0 s fuer 915 Zustaende = 1,71 s je Zustand, O_rt' 422,0 s
fuer 299), 6 Worker.

**Gegenproben:** (a) 0 Abweichungen der Wurzelkandidaten; Knopf wirkt: an 261 von 915 Zustaenden
waehlt der Lehrer mit Knopf einen anderen Zug als ohne.

| Groesse | Wert | 95 % | n |
| --- | --- | --- | --- |
| D_rt: S400-Zug ist nicht der O_rt-Zug | 0,424 | 0,392..0,457 | 915 |
| R_rt: mittlerer Regret des S400-Zugs in O_rt | 0,0167 | 0,0137..0,0197 | 915 |
| D_rt_floor: O_rt' gegen O_rt | 0,378 | | 299 |
| R_rt_floor | 0,0150 | | 299 |
| **dD_rt** | **0,033** | **-0,027..0,094** | 299 |
| **dR_rt** | **-0,0024** | **-0,0078..0,0031** | 299 |
| K: O_rt-Zug ist nicht der O-Zug | 0,285 | 0,256..0,317 | 915 |
| K - D_floor (Boden O' gegen O aus dem Hauptlauf) | 0,020 | -0,050..0,087 | 299 |

**Leseregel par.4b/par.6: STOP**, ueber dD_rt (untere Grenze -0,027 < 0,03) und dR_rt (-0,0078 <
0,002). Je Runde schliessen alle dD_rt- und dR_rt-Intervalle 0 ein (dD_rt
0,013 / 0,026 / 0,043 / 0,054; dR_rt -0,0022 / -0,0073 / +0,0003 / +0,0001; K 0,314 / 0,291 /
0,284 / 0,251, n 236 / 237 / 215 / 227).

**Lesart (Herleitung):** wie in par.4b erwartet steigt der eigene Rauschboden des Lehrers mit der
zusaetzlichen gezogenen Neubefuellung von 0,254 auf 0,378. Der Blick ueber die Rundengrenze
aendert die Wahl des Lehrers (K = 0,285) nicht oefter als ein anderer Seed ohne Knopf (D_floor
0,254; Abstand 0,020, Intervall schliesst 0 ein). Was der Knopf an Information ueber die naechste
Runde bringt, geht im Rauschen der EINEN gezogenen Welt unter. Ein Lehrer ueber die Rundengrenze
muesste ueber viele Determinisierungen und Neubefuellungen mitteln; das ist nicht gemessen.

### Verdikt

Hebel B (gezielte tiefe Reanalyse mit einem Einzelwelt-Lehrer) ist erledigt, in beiden Formen.
Offene, nicht vorregistrierte Frage: ein Lehrer, der ueber viele Determinisierungen mittelt. Der
naechstliegende Ort fuer langfristiges Tiling-Wissen ist ohnehin ein anderer: das Tiling wird nie
gelernt (`PREREG_entity_attention_architecture.md` par.5b, Seitenarm T).
