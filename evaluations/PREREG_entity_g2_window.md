<!-- STATUS: OFFEN | Frage: Aus welchem Fenster (Erzeuger, Klassen, Mengen, Altbestand, Validierung) wird die zweite Generation der Entity-Linie trainiert, und welche Record-Felder muessen vor der Erzeugung im Wheel sein? | Beleg: Fenster entschieden und erzeugt (par.4, par.8); g2-b01 gegen g1-b58 nicht unterlegen, Tessa nicht eingeholt (par.9); Fortschritts-Lauf fester Laenge: g2-b28 gegen g1-b58 gepoolt +4,33 [+3,20; +5,46], 80 Bloecke, FORTSCHRITT, g2-b41 (Tuerme) +2,72 [+1,55; +3,89], FORTSCHRITT (par.9); g2-b30 (Policy g2-b25 auf Wert g2-b28) gepoolt GEWINN: gegen g2-b28 z +2,25, gegen g2-b25 z +9,27 (par.5b); Paket zweite Maschine: g2-b13 (Skalierung) offline neutral, Standard erst in g3; g2-b14 verliert gegen Zwilling g2-b29 (-2,07, z -2,63), in g3 wiederholt (par.5b); g2-b81 bis g2-b85 registriert (Lehrer-Ziel ab Brier-Minimum; beide Schalter gebaut, kein Lauf, par.5b); offen sind die uebrigen Arme der Tabelle par.5b und die Nutzer-Entscheide 2026-12-04. Abgeschlossene Themen ausgelagert (par.4b-4d, par.5b, par.5c, par.7b): Dateien PREREG_entity_g2_* und PREREG_entity_capacity_probe. -->
# Fenster der zweiten Generation (g2) der Entity-Linie

## par.1 Auftrag

Nutzer 2026-12-01: *"waehrenddessen kannst schon ueberlegen welches fenster wir fuer das self play
erstellen, gerne als prereg"*. Haupt-Prereg der Linie: `PREREG_entity_search_generations.md`.

## par.2 Ausgangslage (geprueft bzw. gelesen 2026-12-01)

- **g1-Fenster** (`data/window_entity_g1_k12.txt`, Haupt-Prereg par.6 und par.10.5): 2.000 Dateien,
  1.600 korrigierte v34-b01-Dateien aus dem b09-Fenster (@400) plus 400 Dateien Tessa-Korpus
  (`selfplay_v35-b16-policy-s400`), alle Policy-Traeger; Trainingsanteil 1.850 Dateien mit
  3.609.480 Zustaenden, Val 150 Tessa-Dateien (Haupt-Prereg par.10.9). Kaltstart, Brier-Minimum in
  Epoche 1.
- **DAgger-Korpus** (Haupt-Prereg par.10.17): 2.000 Partien g1 @400, Policy-Ziel und `root_q` von
  Tessa @400, Wertziel Ausgang der g1-Partie; als alleiniger Afterburner-Korpus ohne Wirkung
  (123:127), Wertkopf lernte die Ausgaenge auswendig.
- **Brier je Runde** (Haupt-Prereg par.10.16): g1 liegt in jeder Runde hinter Tessa, der Abstand
  waechst bis R5 (+0,0157); lambda-Profil E (frueh Ausgang, spaet Suchwert) ist auf dem WDL-Kopf im
  Brier besser (par.4e), fuer Ast M nicht uebernommen (par.4j).
- **Warmstart gegen Kaltstart** (Auswertung aller 84 Trainings-Manifeste, Haupt-Prereg par.10.17):
  Kaltstarts haben das Brier-Minimum 19 von 20 Mal in Epoche 1, Warmstarts meist in Epoche 2-7;
  Tessas Wertkopf ist ueber viele Warmstart-Generationen gewachsen.
- **Projektlehren** (Projektgedaechtnis, in dieser Sitzung nicht neu gemessen): Zwei-Klassen-Fenster
  (Policy-Sockel plus wertlastiger Schwarm) seit v20; Policy im Warmstart-Regime frueh gesaettigt,
  Wertkopf datenhungrig; in der v33-Aera war Volumen KEIN Hebel mehr (`PREREG_v33_window.md`
  par.6d); Korpora mit alten Regeln nie wieder ins Fenster; RAM-Grenze rund 5 Mio. Zustaende.

## par.3 Erzeuger und Suche

- **Erzeuger:** das Netz, das nach Ast M feststeht (Ast-M-Netz, wenn es die Uebernahmeregel in M3
  erfuellt, sonst g1). Grund: eine Generation auf einem Kopf, der gleich ersetzt wird, waere
  verschenkt; und die Vorstufe par.6b muss mit demselben Netz laufen.
- **Spec:** Linien-Spec `models/entity_line_tiling_s0.spec.json` (Sims je Knotenart R2 plus Netz-Tiling S0, seit 2026-12-01), der
  Hauptentscheid nach dem Ergebnis von par.6b; Strafleisten-Korrektur und Huelle nach dem Stand von
  Ast H / Ast M (Kruecken der Ast-M-Seite auf 0, sobald gemessen).
- **Streuung wie im DAgger-Rezept** (`models/entity_g1_dagger.recipe.json`): Weg C
  `deviate_prob` 1,0, `tau_argmax_from_move` 1, `start_slot_random_p` 0,15, `tie_mirror_p` 0,5,
  `return_order_random_p` 0,81, `label_rng_split`, eigene Inferenz an.
- **Schwarm wie im v35-Fenster in zwei Unterklassen** (`models/v35_b02.recipe.json`, gelesen
  2026-12-01; Nutzer: *"beim wertschwarm hatten wir ja auch ausfluege und weg c varianten"*):
  `value-deviate` (value-only, Weg C `deviate_prob` 1,0) und `value-excursion` (value-only, Ausflug
  Weg B `excursion_prob` 1,0, KL-Abzweig `excursion_kl_weight` an, `no_root_noise`), dazu
  `excursion_reshuffle`. Im Policy-Sockel Weg C wie oben, keine Ausfluege. Die Wuerfel-Klasse der
  Eroeffnung aus v35 (`policy-dice-v2-r1`) offen, siehe par.8.

## par.4 Klassen und Mengen (Vorschlag, HERLEITUNG)

- **Policy-Klasse (Sockel):** 4.000 Partien mit dem Hauptentscheid aus par.6b; Policy- und
  Wertziele. Kosten: g1 allein 2,96 s je Partie bei 10 Threads und @400 (Haupt-Prereg par.10.15),
  also rund 3,3 h (Hochrechnung; mit 565 Sims am Hauptentscheid eher mehr).
- **Wert-Schwarm (nur wenn par.6b ihn traegt):** 4.000-8.000 Partien mit kleinerem Hauptentscheid,
  Policy maskiert, nur Wertziele (Ausgang bzw. Rest-Margin bei Ast M; `root_q` nur, wenn die
  Beimischung in M5 traegt). Begruendung: der Wertkopf ist der Engpass (par.10.16, par.10.17).
  Faellt par.6b so aus, dass die Suche erst ab hohen Sims vor dem Netz liegt, entfaellt der
  Schwarm-Anteil von `root_q`, die Ausgaenge bleiben nutzbar.
- **Altbestand:** das g1-Fenster vollstaendig (korrigiert nach K1/K2, gleiche Regeln) als
  Policy-Traeger, weil Tessas und v34-b01s Policy-Ziele noch staerker sind als die des Erzeugers;
  ueber die Generationen wird der Anteil per A/B "Fenster mit gegen ohne aelteste Aera"
  (Val-Brier je Runde, externer Val-Satz) abgebaut.
- **DAgger-Korpus:** als Policy-Traeger mit (Tessa-Ziele auf Stellungen des Schuelers), Wertziele
  aus den g1-Partien; offen, siehe par.8.
- Groesse (HERLEITUNG): 3,6 Mio. (g1-Fenster) + rund 0,75 Mio. (4.000 Partien zu rund 190 Zustaenden)
  + Schwarm; die RAM-Grenze von rund 5 Mio. Zustaenden erzwingt beim Schwarm entweder kleinere
  Mengen oder das Abtrennen eines Teils des Altbestands.

**ENTSCHIEDEN 2026-12-02 (Nutzer), ersetzt die Mengen oben:** *"6000 sockel spiele -> 2000 tessa und 4000 g1,
20000 schwarm spiele -> 8000 g1, 8000 tessa, 4000 v34. dann bekommt der value head 26k spiele"*, dazu *"du kannst
die self plays so oder so machen. dann haben wir bereits puffer fuer die verdopplungskurven"*.

| Quelle | Sockel (Policy + Wert) | Schwarm (nur Wert) | Bestand nutzbar | neu zu erzeugen |
| --- | --- | --- | --- | --- |
| Erzeuger der Generation ("g1" im Wortlaut) | 4.000 | 8.000 | 0 | 12.000 |
| Tessa (v35-b16) | 2.000 | 8.000 | 2.500 (250 Trainingsdateien; die 1.500 Val-Partien bleiben draussen) | rund 7.500 |
| v34-b01 | - | 4.000 | 16.000 (davon Schwarm deviate/excursion 8.000) | 0 |

Bestand gezaehlt 2026-12-02 aus `data/window_entity_g1_k12_{train,val}.txt` (Dateien je Klasse, 10 Partien je
Datei). Groesse (HERLEITUNG): 26.000 Partien zu rund 195 Zustaenden (g1-Fenster: 3.609.480 / 18.500) = rund
5,1 Mio. Zustaende, mit duennen Policy-Zielen rund 2,37 KB je Zustand = rund 12 GB; Spitzenbedarf von train.py
nicht gemessen. **Die Mengen werden voll erzeugt**; die Verdopplungskurve (`PREREG_entity_g2_dose_curve.md` par.7b) laeuft auf Teilmengen davon
als MESSUNG mit (Puffer), nicht als Stopp-Regel der Erzeugung. **Offen, Lesart des Koordinators (nicht vom Nutzer
bestaetigt):** (1) "g1" = der Erzeuger dieser Generation, also der M3-Kandidat `entity-marginlam03a1`, falls M3
besteht; (2) die 4.000 v34-Partien kommen aus den bestehenden Schwarm-Klassen deviate/excursion (je 2.000); die
v34-Policy-Klassen fallen damit aus dem Fenster; (3) die neuen Tessa-Partien werden mit dem korrigierten Motor
(K1-K12) und der Tessa-Spec erzeugt; ihre Erzeugung haengt nicht an M3 und kann davor laufen.

## par.4b-4d Sims der Tessa-Erzeugung: AUSGELAGERT

Frage: mit wie vielen Sims spielt der Tessa-Schwarm, spielt Tessa @100 so stark wie @400, und ist die zusaetzliche
Abweichung hoeherer Sims Information oder Rauschen? Verdikt: der Schwarm bleibt @400 (keine Stufe erfuellt die Regel
der Vorstufe; @100 verliert gepaart -11,96 Punkte je Partie), @800 gegen @400 ist Information, aber klein. Datei
`PREREG_entity_g2_generation_sims.md` (par.4b Vorstufe samt Divergenz Netz gegen Suche, par.4c Staerkeabstand,
par.4d @400 gegen @800 und Zugvergleich; Absatznummern unveraendert).

## par.5 Training

Warmstart vom Erzeuger (nicht kalt; Grund par.2), Rezept wie g1 bis auf den Kopf (Ast M) und die
Epochenzahl; Auswahl nach Brier, zusaetzlich Epochen-Checkpoints (`--save-epoch-models`).

**Vorbereitet 2026-12-03 (Nutzer: *"bereite mal b01 vor, geh aber davon aus dass nicht alle self plays im data
ordner dann zu verwenden sind"*), nichts gestartet:** Rezept `models/entity_g2_train.recipe.json` (Klasse `base`,
wie `entity_margin_booked.recipe.json` lam03booked, geaendert nur Fenster, `--load g1-b58`, Val-Split) und
Fensterliste per `tools/build_window_entity_g2.py` -> `data/window_entity_g2.txt`: explizite Liste mit Sollzahl je
Klasse (Abbruch bei Abweichung), 2.600 Dateien = Erzeuger 1.200 (Sockel 400, Schwarm 800), Tessa 1.000 (Sockel 200
von 250 ohne die 150 Val-Dateien, seed-gezogen, Schwarm 800), v34-b01 400 (je 200 aus value-deviate/value-excursion `-k12`, seed-gezogen).
Nicht im Fenster: `*-nodev`, `value-plain`, DAgger, v34-Policy-Klassen. Gesetzt als VORSCHLAG, offen beim Nutzer:
(a) ~~Tessa-Sockel voll 2.500~~ ENTSCHIEDEN (Nutzer 2026-12-03: *"wir nehmen nur 2000 tessa partien"*): 2.000, Fenster
26.000 Partien; (c) ~~Epochen 4 wie g1~~ ENTSCHIEDEN (Nutzer 2026-12-03: *"g2-b01 mit 8 Epochen, alle anderen Arme mit der Zahl,
die b01 zeigt (voraussichtlich 4), lr_t_max ueberall fest auf 12"*): g2-b01 trainiert 8 Epochen; die uebrigen Arme der
Tabelle par.5b bekommen die Epochenzahl des Brier-Minimums von g2-b01 (Epochen-Checkpoints); `lr_t_max` 12 in allen
Armen, damit die ersten Epochen jedes Arms dieselbe LR-Kurve haben wie g2-b01. Early Stopping (Patience 5, beide
Koepfe, `train.py`) bleibt an und kann g2-b01 vor Epoche 8 beenden;
(d) g2-b01 hat ohne A1-Nachtraining keine Rundenbloecke, der Erzeuger spielt mit ihnen (`_leafeu`), fuer das Tor
par.9 also A1 vorher (A1 ist Standardschritt jedes Arms, Punkt e); (e) ~~Namensregel je Seed gegen Armtabelle~~ ENTSCHIEDEN (Nutzer
2026-12-03: *"dann machen wir bei gleichem netz aber anderem seed g2-b01s1"*): die Nummern der Tabelle par.5b sind
Arme, Seeds bekommen das Suffix `s1`/`s2` (`g2-b01s1`, `g2-b01s2`; `docs/generation_naming.md`); das
A1-Nachtraining ist Standardschritt jedes Arms, `g2-bXXsN` ist das Modell nach A1, der Stand davor heisst
`g2-bXXsN_p` (Nutzer 2026-12-03: *"ich dachte nachtraining mit a1 ist nun das standardrezept?"*, *"nenn in _p. das
reicht"*; vorher kurz als eigener Arm g2-b15 gefuehrt, Nutzer ebenfalls 2026-12-03, ersetzt *"nachtraining wird dann g2-b01"*: *"jeder arm bekommt eine b nummer, das nachtraining mit
den seeds bekommt dann den s suffix. dann bleibt es konsistent"*; `docs/generation_naming.md`). **ENTSCHIEDEN (Nutzer 2026-12-03: *"val split ueber die erzeuger
partien"*):** Val-Split nach par.6 aus den Erzeuger-Partien, im Rezept 40 Dateien `selfplay_g1-b58-policy_` (val_frac 0,0154 von 2.600); die
150 Tessa-Val-Dateien bleiben ausserhalb des Fensters als fester externer Val-Satz.
**Policy-Maske auf dem Schwarm (ENTSCHIEDEN, Nutzer 2026-12-03: *"Ja, ueber Manifest maskieren"*):** das Rezept setzt
`MOSAIC_IGNORE_POLICY_TARGET_VALID=1`, damit greift die value_only-Markierung `policy_target_valid=false` der
Schwarm-Records nicht (`corpus_dataset.py:2061`), und die Policy lernte auf allen 26.000 Partien statt wie in par.4
auf den 6.000 Sockel-Partien (g1 genauso: g1-b03 mit Manifest "jede Fensterdatei traegt", g1-b56 ohne Manifest).
Korrektur ueber das Traeger-Manifest `data/policy_carrier_manifest_entity_g2.json` (Praefixe der drei Sockel-Klassen,
`corpus_dataset._is_policy_carrier`); die Datei-Bloecke sind traegeragnostisch, die Maske kommt beim Zusammenfuegen
(`build_cache_incremental.py:117`, `merge(..., mask_parts=...)`), schon gebaute Bloecke bleiben gueltig. Der Arm g2-b02
(Sockel ohne Weg C) braucht ein eigenes Manifest mit den `-nodev`-Praefixen.
**Gegenbefund und Pruefweg (Nutzer 2026-12-03: *"vielleicht war es absicht weil wir draufgekommen sind dass die
policy nicht wirklich gesaettigt hat"*, dann *"aber das koennen wir uns ja noch immer ansehen mit der verdopplung"*):**
das Unmaskieren war die b16-Lehre (`PREREG_v35_window.md` Tabelle Zeile 1195-1197: b10 Schwarm als Traeger +6,22,
b16 alle 1.600 Dateien Traeger +6,63, beide SPRT-Stopp; Zeile 1219-1221: Policy-Val steigt monoton, der Kopf hat mehr
Kapazitaet als die Traegerdateien fuellen; uebernommen in `PREREG_entity_search_generations.md` Zeile 353-354). Die
Maske bleibt fuer g2-b01 vorerst gesetzt; ob die Policy auf 6.000 Sockel-Partien satt ist, liest die Verdopplungskurve
`PREREG_entity_g2_dose_curve.md` par.7b (Policy getrennt vom Wert). Ist sie nicht satt, ist "Schwarm als Policy-Traeger" der naechste Arm (Rezept ohne
`MOSAIC_CARRIER_MANIFEST`; nur neues Zusammenfuegen der Bloecke, kein Neubau).

## par.5b Geplante Arme des g2-Trainings (angelegt 2026-12-03; Nutzer: *"leg mir mal bitte alle geplanten g2-b nummern an, damit wir bereits abschaetzen koennen was wir alles zu tun haben in g2"*)

PLAN, nichts davon trainiert. Die Nummern sind eine Vergabe des Koordinators zur Uebersicht; Reihenfolge und Umfang
entscheidet der Nutzer. Jeder Arm aendert EINE Sache gegen g2-b01 und bekommt seine Regel vor dem Lauf in der
genannten Quelle. Gesammelt aus Stammdatei par.6c (Wiedervorlagen), par.4m, par.9b R3, Wertziel-Prereg (Schluss),
diesem Fenster und `PREREG_entity_deviation_excursion_benefit.md` ("Weg-C-Prereg").

| Arm | Was sich gegen g2-b01 aendert | Frage | Braucht vorher | Quelle |
| --- | --- | --- | --- | --- |
| ~~g2-b01~~ | Basis: Fenster par.4 (26.000 Partien), Warmstart vom Erzeuger g1-b58, Wertziel lam03, Epochen-Checkpoints | Kandidat der Generation; Tor und Fortschrittsmarke par.9 | Erzeugung, Netz-Audit (Stammdatei par.6c Nr. 9) | par.5 |
| g2-b02 | Sockel des Erzeugers ohne Weg C (`policy-nodev`, `policy-dice-v2-r1-nodev`) | bringt Weg C im Sockel etwas (Policy, Wert, Arena)? | 4.000 Partien ohne Weg C | Weg-C-Prereg par.5 |
| g2-b03 | `value-plain` an Stelle von value-excursion | bringt der Ausflug dem Wertkopf etwas? | Klasse `value-plain` (Arbeitsname; 4.000 Partien auf der zweiten Maschine eingetaktet, Nutzer 2026-12-03) | Weg-C-Prereg par.6 |
| g2-b04 | `value-plain` an Stelle von value-deviate | bringt Weg C im Schwarm dem Wertkopf etwas? | wie g2-b03 | Weg-C-Prereg par.6 |
| g2-b05 | Wertziele vor der Abweichstelle maskiert | faellt die gemessene Verschiebung (-3,84 Punkte) ins Gewicht? | Abweichstelle je Partie (Zaehlregel offen) | Weg-C-Prereg par.7 K2 |
| g2-b06 | ohne die Wuerfel-Klasse | Effekt der Wuerfel-Klasse, auch die Reaktion auf eine ungewohnte Eroeffnung | Arena mit Wuerfel-Seite (ungeprueft) | Stammdatei par.6c, par.8 Nr. 5 |
| g2-b07 | die aelteste Aera (4.000 Schwarm-Partien von v34-b01, par.4) ERSETZT durch gleich viele Schwarm-Partien des Erzeugers | traegt der Altbestand noch, bei gleicher Menge? | Ersatzpartien des Erzeugers (siehe unten) | par.3, par.8 Nr. 2 |
| g2-b08, g2-b17, g2-b18, g2-b27 | lambda-Sweep OHNE Traeger-Maske, 8 Epochen (umgestellt 2026-12-03, `PREREG_entity_g2_lambda_sweep.md` par.1): 0,15 (b08) / 0,5 (b17) / 0,7 (b18) / 1,0 (b27, reiner Ausgang), der Punkt 0,3 ist g2-b25 (vorher g2-b01); je Stufe ein eigener Arm (Nutzer 2026-12-03: *"die lambda stufen bekommen eigene b nummer"*), Nummern hinten angehaengt, damit b09 bis b16 bleiben | wo liegt das Optimum auf eigenen Partien, gibt es einen Knick, und braucht es die Beimischung des Suchwerts ueberhaupt? | Trainings-Monolith von g2-b20/g2-b25 | Stammdatei par.6c; Ergebnis `PREREG_entity_g2_lambda_sweep.md` |
| g2-b09 | Beimischung als zerlegte Kreuzentropie gegen `root_win_p` (M5) | besseres Beimischungs-Ziel als `root_q`? | `root_win_p` ist P(Sieg) in den g2-Records | Wertziel-Prereg, Schluss |
| ~~g2-b10~~ | Epochen entkoppeln: Rumpf der Policy-besten Epoche eingefroren, Wertkopf samt A1 neu | Policy der spaeten mit Wert der fruehen Epoche? | g2-b01 mit Epochen-Checkpoints | Stammdatei par.6c; Ergebnis `PREREG_entity_g2_value_head_retrain.md` par.2 |
| g2-b11 | kleinerer Kopf 512 -> 32 -> 111, seit 2026-12-04 in der Tuerme-Bauform (Phase 2 auf `g2-b35sN_p1`, kalt, gegen g2-b36); am gemeinsamen Netz nie gelaufen | ist der Wertkopf zu gross? | Knopf fuer die Kopfbreite fehlt | `PREREG_entity_shared_base_towers.md` par.5b, Absatz "g2-b11 in der Tuerme-Bauform"; Herkunft Stammdatei par.6c |
| g2-b12 | Abbau der Punkte-Koepfe (M6), seit 2026-12-04 in der Tuerme-Bauform: g2-b35 mit `points`-Gewicht 0 in Phase 1; am gemeinsamen Netz nie gelaufen | tragen die Punkte-Koepfe noch, braucht die geteilte Basis `points`? | g2-b35 | `PREREG_entity_shared_base_towers.md` par.5b, Absatz "Hilfskoepfe an der geteilten Basis"; Herkunft Wertziel-Prereg, Schluss |
| g2-b39 | NEU GEFASST 2026-12-06 (`PREREG_entity_tower_aux_heads.md` par.2: `points` und `opp_points` an der Basis, Phase 2 128 kalt, danach A1 als g2-b59; dazu g2-b58/g2-b60 mit beiden Koepfen am Wert-Turm und g2-b12/g2-b61 ohne Hilfskoepfe). Urfassung: g2-b35 mit zusaetzlichem `opp_points`-Kopf an der geteilten Basis, nur im Training (kein Export, keine Inferenz) | wird die Basis besser, wenn sie auch die Gegnerpunkte lernt? | g2-b35, Kopf im Tuerme-Netz (nicht gebaut) | `PREREG_entity_shared_base_towers.md` par.5b, Absatz "Hilfskoepfe an der geteilten Basis" |
| g2-b13 | Skalen-Umbau der Eingaenge (Buchung `/12`, Kanaele 77/78 auf [0, 1]), im Netz-Graphen, Cache von g2-b01 (Bauform nach par.5b, "Paket") | schaden schlecht skalierte Eingaenge? | Netz-Audit (1), Netz-Flag und ONNX-Kennung | Stammdatei par.6c |
| g2-b14 | Chip-Gedaechtnis C im Netzeingang (`MOSAIC_CHIP_MEMORY_FEATURES`), auf dem Teilfenster (Absatz "g2-b14 auf dem Teilfenster") | hilft das Gedaechtnis ueber verdeckte und verbrauchte Chips? | Cache mit den Feldern | Stammdatei par.4m |
| g2-b29 | Zwilling von g2-b14 OHNE Chip-Gedaechtnis, gleiches Teilfenster und Rezept; Referenz von g2-b14 | - (Kontrolle) | Teilfenster | par.5b, Absatz "g2-b14 auf dem Teilfenster" |
| ~~g2-b15~~ | ENTFALLEN (Nutzer 2026-12-03): A1 ist Standardschritt jedes Arms (par.5 Punkt e). Die Frage "Rundenbloecke als Blattwert auch in g2" wird zur Abnahme innerhalb jedes Arms: `_p` gegen das Modell nach A1, Brier je Runde, Regel wie Wertziel par.10.36 (keine Runde schlechter). Nummer bleibt frei | - | - | Stammdatei par.6c |
| g2-b16 | S1: Netz legt die Steine (rund 467 Aktionen), eigener Strang parallel | kann das Netz das Tiling uebernehmen? | Tiling-Felder der g2-Records, neue Caches | Netz-Tiling par.4i, Stammdatei par.9b R3 |
| g2-b23 | S2: Minisuche im Tiling (Gumbel ueber alle Kinder, Arme 8/16/32 Sims), Policy-Ziel completed-Q; aendert gegen g2-b16, nicht gegen g2-b01 | traegt eine Suche ueber den Tiling-Zuegen gegenueber der reinen Netz-Imitation? | g2-b16 bestanden | Netz-Tiling par.4i |
| g2-b24 | S3: Chips zerlegt (Reihe, 15 Chip-Arten, Abschluss, Aufhoeren bei offener Chip-Option), Eingangsblock fuer offene Stufe und Restvorrat an Chips; aendert gegen g2-b23 | kann das Netz auch die Chips uebernehmen? | g2-b23 bestanden, neue Caches (Eingang und Aktionsraum) | Netz-Tiling par.4i |
| ~~g2-b25~~ | ohne Traeger-Maske (alle Dateien tragen Policy, wie g2-b20) UND 8 Epochen wie g2-b01; Arena-Checkpoint = Policy-val-beste Epoche | wo liegt das Policy-Minimum ohne Maske, und wie spielt dieser Stand? | Leseregel "Maske faellt" (`PREREG_entity_g2_dose_curve.md` par.7b) erfuellt | `PREREG_entity_g2_dose_curve.md` par.7b, Nutzer 2026-12-03; Ergebnis `PREREG_entity_g2_carrier_mask_arena.md` |
| g2-b28 | g2-b25 am Checkpoint der Epoche 2 (`_p_ep2`) mit A1 nachtrainiert; kein neues Rumpf-Training | traegt der Wegfall der Traeger-Maske ALLEIN in der Arena, an einem Stand ohne Wertverlust? | Epochen-Checkpoints von g2-b25 (zweite Maschine; lokal nicht vorhanden), A1 je Seed | `PREREG_entity_g2_carrier_mask_arena.md` par.4 |
| g2-b30 | Akteur und Kritiker aus zwei fertigen Netzen, kein Training: policy von g2-b25sN (Policy-Epoche 7 mit A1), alle anderen Ausgaenge von g2-b28sN (Epoche 2 mit A1), doppelte Inferenz je Blatt | bringt es Spielstaerke, wenn Policy und Wert je ihren besten Stand haben? | Arena-Stand g2-b25sN mit A1 (`.pth`, `_leafeu.onnx`, Spec) auf der Hauptmaschine | par.5b, Absatz "g2-b30: Akteur und Kritiker aus zwei fertigen Netzen" |
| ~~g2-b31~~ (ENTSCHIEDEN 2026-12-05: keine Lesung erfuellt, keine Arena; Absatz "g2-b31", ERGEBNIS) | Rezept von g2-b25 (lambda 0,3, ohne Traeger-Maske, 8 Epochen), aber die Wert-Unterstichprobe zieht PARTIEN statt Zeilen: je Epoche traegt ein Viertel der Partien den Wertverlust mit allen Zeilen, jede Partie genau in jeder vierten Epoche | haelt der Wertkopf seinen Stand ueber die Epochen, wenn er jede Partie nur 2-mal statt 8-mal sieht (direkter Test auf Auswendiglernen)? | neuer Knopf in `train.py` (nicht gebaut), 2 Seeds | par.5b "g2-b31" |
| g2-b81 bis g2-b85 | EIN gemeinsames Netz in drei Stufen: (1) g2-b81 = Rezept von g2-b25 ueber die ersten 3 Epochen mit Zwischenstaenden je Viertel-Epoche, (2) g2-b82 / g2-b83 = vom Brier-besten Zwischenstand weiter bis Epoche 8, Policy normal, Form-Ziel des Wert-Hauptkopfs vom Lehrer (derselbe Zwischenstand), mu 0,0 / 0,5, (3) g2-b84 / g2-b85 = A1 darauf | kann die Policy weiterlernen, ohne dass der Wert verfaellt, in EINEM Netz mit einfacher Inferenz (g2-b30 destilliert)? | beide Schalter gebaut (`--epoch-snapshots`, `--lr-schedule-start-epoch`), echter Lauf ungeprueft, 2 Seeds | par.5b, Absatz "g2-b81 bis g2-b85" |
| ~~g2-b32~~ (GESTRICHEN, Nutzer 2026-12-04) | AKTEUR-Turm: Rezept von g2-b25, aber der Rumpf lernt nur Policy (Wert-, `points`- und `opp_points`-Verlust mit Gewicht 0); Epoche = kleinste `policy_val_loss` | wird die Policy besser, wenn der Rumpf den Wert nicht mittragen muss? | neuer Knopf Verlustgewichte (nicht gebaut), 2 Seeds | `PREREG_entity_shared_base_towers.md` par.5 |
| ~~g2-b33~~ (GESTRICHEN, Nutzer 2026-12-04) | KRITIKER-Turm: Rezept von g2-b25, aber der Rumpf lernt nur Wert, `points` und `opp_points` (Policy-Verlust mit Gewicht 0); Wert-Maske nach dem Ergebnis von g2-b31; danach A1 | haelt bzw. verbessert sich der Wert, wenn die Policy den Rumpf nicht mitzieht? | derselbe Knopf, 2 Seeds; NACH g2-b31 | `PREREG_entity_shared_base_towers.md` par.5 |
| ~~g2-b34~~ (GESTRICHEN, Nutzer 2026-12-04) | zusammengesetztes Netz wie g2-b30, aber aus den eigens trainierten Tuermen: `policy` von g2-b32sN, alles andere von g2-b33sN; kein Training | tragen zwei eigens trainierte Tuerme in der Arena, gegen g2-b28 und gegen das zusammengestoppelte g2-b30? | `tools/export_actor_critic_onnx.py` (vorhanden), tract beide Seiten | `PREREG_entity_shared_base_towers.md` par.5 |
| g2-b35 | EIN Netz mit drei Teilen: geteilte Basis S1 mit dem `points`-Kopf, darauf Policy-Turm S2 und Wert-Turm S3; `opp_points` entfaellt | traegt eine gemeinsame Basis, die an den Punkten lernt, zwei getrennt optimierbare Tuerme, bei weniger Inferenzkosten als zwei ganze Netze? | neue Netzklasse, Export, Inferenzpfad (nichts gebaut); Schnitt und Gradientenfluss offen | `PREREG_entity_shared_base_towers.md` |
| g2-b36, g2-b37, g2-b38 | Breite des Wert-Turms von g2-b35 in Phase 2: Wert-Fusion 512 kalt (b36, Kontrolle fuer den Start), 256 (b37), 128 (b38), alle auf der eingefrorenen Basis von `g2-b35sN_p1` | bremst ein schmalerer Wert-Turm das Auswendiglernen, ohne den Wert zu verschlechtern? | Phase 2 von g2-b35 mit Breiten-Knopf | `PREREG_entity_shared_base_towers.md` par.5b |
| ~~g2-b26~~ | Verfahren von g2-b10 (Rumpf eingefroren, Wert-Hauptkopf samt A1 neu) auf dem g2-b25-Checkpoint der Policy-val-besten Epoche | gleiche Frage wie b10, auf dem Netz ohne Traeger-Maske | Kopplung (Policy-Minimum von b25 spaeter als Brier-Minimum); eigene Nummer, weil g2-b10 auf g2-b01 sitzt (Nutzer 2026-12-03) | `PREREG_entity_g2_dose_curve.md` par.7b; `PREREG_entity_g2_value_head_retrain.md` par.1 (Kopplung), par.3 |
| ~~g2-b19~~ | Dosis Policy: Sockel plus 600 Schwarm-Dateien als Policy-Traeger, 2 Epochen | Policy-Kurve, untere Stufe | Traeger-Manifest `pdose600` | `PREREG_entity_g2_dose_curve.md` par.7b |
| ~~g2-b20~~ | Dosis Policy: alle 2.000 Schwarm-Dateien Policy-Traeger (= keine Maske, Rezept wie g1), 2 Epochen | Policy-Kurve, obere Stufe; Leseregel "Maske faellt" | Traeger-Manifest `pdose2000` | `PREREG_entity_g2_dose_curve.md` par.7b |
| ~~g2-b21~~ | Dosis Wert: Sockel plus 500 Schwarm-Dateien, 2 Epochen | Wert-Kurve, untere Stufe | Fensterliste `vdose500` | `PREREG_entity_g2_dose_curve.md` par.7b |
| ~~g2-b22~~ | Dosis Wert: Sockel plus 1.000 Schwarm-Dateien, 2 Epochen | Wert-Kurve, mittlere Stufe (volle Stufe = g2-b01) | Fensterliste `vdose1000` | `PREREG_entity_g2_dose_curve.md` par.7b |

Durchgestrichen = ERLEDIGT, Stand 2026-12-04 (Nutzer: *"streiche in der tabelle ... jene durch die wir bereits erledigt haben"*): der Arm ist trainiert und sein Ergebnis registriert. g2-b01 (Basis; Tor und Fortschrittsmarke par.9), g2-b10 (kein Arena-Signal), g2-b25 (schadet gegen g2-b01, Maske bleibt), g2-b26 (offline wirkungslos), die Ergebnisse von g2-b25 in `PREREG_entity_g2_carrier_mask_arena.md`, von g2-b10 und g2-b26 in `PREREG_entity_g2_value_head_retrain.md`, von g2-b01 in par.9; g2-b19 bis g2-b22 (Dosis-Messpunkte, `PREREG_entity_g2_dose_curve.md` par.7b). g2-b15 ist durchgestrichen, weil ENTFALLEN. Offen bleiben alle uebrigen Zeilen; g2-b27 hat erst Seed 1 trainiert.

Die Dosis-Arme g2-b19 bis g2-b22 (Nutzer 2026-12-03, Rueckfrage zur Namenskonvention; vorher kurz als
`g2-dose-<stufe>s<seed>` angelegt, nie trainiert) sind Messpunkte: Modelle `g2-bXXsN_p`, OHNE A1, verglichen mit
`g2-b01sN_p` Epoche 2.

Die Tiling-Arme g2-b23 und g2-b24 (Nutzer 2026-12-03: *"S2 und S3 noch in g2 als Arme aufnehmen"*; Anlass: Netz-Tiling
soll in g3 komplett sein, `PREREG_entity_g3_window.md` par.3) bauen als Kette auf g2-b16 auf: jede Stufe wird gegen
die vorige gemessen, nicht gegen g2-b01. Abnahmeregeln vor dem Lauf in `PREREG_entity_net_tiling.md`.

**g2-b25 (Auftrag, Umsetzung, Umgebung von A1, ERGEBNIS samt "Nachtrag Epochenverlauf gegen g2-b01") und die
Arenen "g2-b25 gegen g2-b01" und "g2-b28 gegen g2-b01": AUSGELAGERT nach `PREREG_entity_g2_carrier_mask_arena.md`.**
Frage: wie spielt das Netz ohne Traeger-Maske gegen g2-b01? Verdikt: g2-b25 (Policy-Epoche 7) schadet (gepoolt -2,19
Punkte je Partie, z -3,00), g2-b28 (Epoche 2) ohne nachgewiesenen Unterschied (z +1,70); die Rezeptfrage hat der
Nutzer zurueckgestellt, die Maske bleibt bis auf Weiteres.

**"Kopplung mit g2-b10", "Schranke Rueckrichtung", g2-b10 (Bau, Erstlauf s2, s1, Arenen), "2x2-Diagnose Maske x
Wertkopf-Nachtraining" und "ERGEBNIS g2-b26 und 2x2": AUSGELAGERT nach `PREREG_entity_g2_value_head_retrain.md`.**
Frage: bringt ein neu trainierter Wertkopf auf eingefrorenem Rumpf Spielstaerke, und wechselwirkt das mit dem Wegfall
der Maske? Verdikt: kein Arena-Signal (g2-b10 und g2-b26 nicht signifikant), keine Interaktion nachgewiesen.

**Auswahlregel des Arena-Stands: eine Groesse besser, die andere gleich (Nutzer 2026-12-03: *"sprich eine kann klar
besser sein, die andere sollte aber gleich bleiben"*, dann *"registrier die regel so in par.5b"*; registriert VOR dem
lambda-Sweep und vor der Arena g2-b28):**
Anlass: g2-b25 ging an der Policy-besten Epoche 7 in die Arena, mit Policy-Val -0,06 / -0,07 und Brier +0,009 / +0,007
gegen g2-b01 (Nachtrag "Epochenverlauf gegen g2-b01", `PREREG_entity_g2_carrier_mask_arena.md` par.2). Beide Zahlen standen im Manifest; es fehlte eine Regel, die
verbietet, die eine gegen die andere zu tauschen. Nutzer dazu: *"offline metriken taugen nur wenig. zum schluss zaehlt
die arena"*. Offline wird deshalb nur noch ausgesiebt, nicht gekroent.
1. **Kandidaten:** je Arm und Seed alle Epochen-Checkpoints `_p_epE` (Hauptkopf, vor A1).
2. **Wert bleibt gleich:** Brier je Runde gegen den reinen Ausgang auf dem festen Tessa-Val-Satz (150 Dateien,
   `checkpoint_val_eval.py`, Block `round_brier`), gepaarte Differenz Kandidat minus Bezugspunkt mit Datei-Bootstrap
   (1.000 Ziehungen, `dose_curve_pairs.py`). Eine Epoche besteht, wenn in keiner der Runden 3-5 das 95-%-KI ganz ueber
   0 liegt (dieselbe Schwelle wie die Leseregel "Maske faellt", `PREREG_entity_g2_dose_curve.md` par.7b). R1, R2 und gesamt werden mitberichtet.
3. **Policy darf gewinnen:** unter den Epochen, die Punkt 2 bestehen, ist der Arena-Stand die mit der kleinsten
   `policy_val_loss` auf dem Val-Split der eigenen Partien (40 Dateien, `epoch_history`). Grund fuer die zwei Saetze:
   der Brier rechnet gegen den Ausgang und ist auf dem festen Satz ueber Generationen vergleichbar (par.6); das
   Policy-Ziel des Tessa-Satzes ist Tessas Besuchsverteilung und misst Aehnlichkeit zu Tessa, das des eigenen Splits
   die Suche des eigenen Erzeugers.
4. **Besteht keine Epoche Punkt 2,** hat der Arm keinen Arena-Stand und faellt heraus; das wird berichtet, nicht
   umgangen. Liegt die gewaehlte Epoche bei der Policy nicht unter dem Bezugspunkt, geht der Arm ebenfalls nicht in
   die Arena (nichts gewonnen).
5. **Danach wie bisher:** A1 auf dem gewaehlten Checkpoint, A1-Abnahme (keine Runde R1-R4 schlechter als der
   Hauptkopf), Paritaet, Arena. Die Regel misst den Hauptkopf; in der Arena lesen R1-R4 die A1-Bloecke, nur R5 den
   Hauptkopf. Die A1-Abnahme ist deshalb der zweite Haltepunkt, kein Ersatz.
6. **Bezugspunkte (Festlegung des Koordinators; BESTAETIGT vom Nutzer 2026-12-04, zusammen mit den Runden 3-5):**
   - g2-b25 gegen g2-b01: Bezugspunkt ist der Hauptkopf-Stand von g2-b01sN (Brier-beste Epoche, s1 Epoche 2, s2
     Epoche 1). **g2-b28 bleibt wie registriert Epoche 2**; die Regel wird fuer g2-b25 nachgerechnet, sobald die
     Epochen-Checkpoints dort ausgewertet sind, und eine abweichende Epoche wird gemeldet, nicht still getauscht.
     Anhalt aus den Manifesten (g2-Val-Split, keine KIs, also NICHT die Regel selbst): Brier-Abstand zu g2-b01 in
     Epoche 2 +0,0015 / +0,0003, Epoche 3 +0,0025 / +0,0018, Epoche 4 +0,0049 / +0,0029, Epoche 7 +0,0089 / +0,0065.
   - lambda-Sweep (g2-b08, g2-b17, g2-b18, g2-b27): Bezugspunkt ist g2-b25sN an der Epoche von g2-b28 (lambda 0,3
     ohne Maske, Hauptkopf vor A1). **Jeder Punkt, der besteht, geht in die Arena gegen g2-b28sN** (A = g2-b28sN,
     Bauform wie g2-b28 gegen g2-b01: gespiegelt, @400, Blockgroesse 5, Basis-Seed 20263101, feste 200 Paare je Seed
     ohne SPRT-Stopp; Margin B minus A, gepoolt ueber 80 Bloecke, z >= 2 / z <= -2 / dazwischen kein Unterschied
     nachgewiesen). Gleiche Paarnummern und gleiche Seite A machen die Punkte untereinander je gemeinsamem Block
     vergleichbar (Hinweis, kein direktes Paar).
7. **Grenzen (HERLEITUNG):** "KI enthaelt 0" ist kein Nachweis von Gleichheit; die Breite des KI wird mitberichtet,
   und ein Arm mit auffaellig breitem KI wird als "nicht pruefbar" gefuehrt statt als bestanden. Acht Epochen je Lauf
   sind acht Tests in die milde Richtung (eine Epoche besteht leichter zufaellig). Die gespiegelte Form (Brier besser,
   Policy gleich) ist hier nicht geregelt, weil `policy_val_loss` aus der `epoch_history` kein KI traegt; braucht sie
   ein Arm, wird sie vorher registriert. Kosten: nur Rechenzeit (Val-Auswertung der Epochen-Checkpoints), keine
   gemessene Dauer fuer diesen Aufbau.

**Ohne eigene Nummer, aber Arbeit in g2:**
- Netz-Audit vor dem Training (Stammdatei par.6c Nr. 9): Residuen-Report, Zielpruefungen, Perspektiv-Test,
  Wirkungs-Inventur; die Eingangs-Inventur ist erledigt.
- M4: Blattwert P(Sieg) gegen E[u], eine Arena, kein Training (Stammdatei par.6c).
- Tor gegen den Erzeuger und Fortschrittsmarke gegen Tessa (par.9); Arena "volle gegen halbe Menge" nur, wenn die
  Offline-Kurve knapp ist (`PREREG_entity_g2_dose_curve.md` par.7b Nr. 5).

**Umfang (ZAEHLUNG aus der Tabelle, keine Zeitschaetzung):** 23 Arme (g2-b01 bis g2-b18 ohne das entfallene b15, dazu g2-b23 bis g2-b28 (b26 wie b10 ein Sondenlauf auf eingefrorenem Rumpf, b28 nur A1 auf einem Checkpoint von b25, beide kein volles Training); die lambda-Punkte sind b08, b17, b18, b27). Bei 2 Seeds je Arm sind
das 42 Trainings, jedes mit A1 als Standardschritt, davon g2-b16, g2-b23 und g2-b24 ein eigener Strang; dazu die Dosis-Arme g2-b19 bis g2-b22 (je 2 Seeds, 8 kurze Trainings ohne A1).
Eine gemessene Dauer fuer ein Training der Entity-Linie auf einem Fenster dieser Groesse wurde in
`docs/measured_runtimes.md` nicht gefunden; ohne sie gibt es hier keine Stundenzahl. Neue Partien brauchen g2-b02
(4.000, entschieden) und g2-b03/b04 (`value-plain`, auf der zweiten Maschine eingetaktet). Nicht jeder Arm braucht eine Arena: offline entscheidbar
sind nach heutigem Stand g2-b08 bis g2-b13, g2-b17, g2-b18 und g2-b27 (Brier, U-Brier, Policy-Fehler je Runde), eine Arena ist
vorgesehen fuer g2-b01, g2-b02, g2-b06, g2-b14, g2-b16, g2-b23, g2-b24, g2-b25, g2-b28 und bei einem Unterschied fuer g2-b03 bis g2-b05 und g2-b07.

**Seeds: ENTSCHIEDEN (Nutzer 2026-12-03: *"Ueberall 2 Seeds"*).** Jeder Arm der Tabelle laeuft mit 2
Trainings-Seeds, auch die Punkte des lambda-Sweeps und die Kopf-Arme auf eingefrorenem Rumpf. Die vom Koordinator
vorgeschlagene Staffelung (ein Seed zuerst, zweiter nach Regel) ist damit verworfen. Grund fuer 2 Seeds (gelesen):
der Seed bewegt die Metrik 4- bis 6-mal staerker als jeder Knopf (CLAUDE.md, Abschnitt Irrtumskosten), die
Seed-Streuung des Brier je Runde liegt bei 0,001 bis 0,0025 (Wertziel par.10.33).

**Zu g2-b07 (Nutzer 2026-12-03: *"koennen wir sauber kompensieren, mit zusaetzlichen schwarm partien aus der
erzeugung. die brauchen wir sowieso fuer die excursion frage"*):** der Arm laesst die v34-Partien nicht ersatzlos
weg, sondern tauscht sie gegen gleich viele Schwarm-Partien des Erzeugers; damit misst er die Aera und nicht die
Menge. Als Ersatz dienen die normalen Schwarm-Partien, die fuer g2-b03/b04 ohnehin erzeugt werden (Arbeitsname
`value-plain`, zweite Maschine). Weil jeder Arm ein eigenes Training ist, koennen dieselben Partien in g2-b03,
g2-b04 und g2-b07 jeweils einen anderen Block ersetzen; eigene Partien nur fuer g2-b07 braucht es nicht. Menge
(Nutzer 2026-12-03: *"auf der zweiten maschine laufen alle g1 schwarm partien + 4000 plain schwarm partien"*):
4.000, das reicht fuer jeden der drei Arme. Mitzulesen
(HERLEITUNG): die v34-Partien sind value-deviate und value-excursion, je 2.000 (Lesart par.4), der Ersatz ist
normales Spiel; g2-b07 aendert also Aera UND Klassenart. Trennen laesst sich das ueber g2-b03 und g2-b04: zeigen
beide, dass die Klassenart nichts ausmacht, ist g2-b07 ein reiner Aera-Test. Die strenge Fassung (Ersatz durch je
2.000 value-deviate und value-excursion des Erzeugers) wuerde 4.000 weitere Partien kosten und ist nicht geplant.

**lambda-Sweep ohne Maske (g2-b08, g2-b17, g2-b18, g2-b27): AUSGELAGERT nach `PREREG_entity_g2_lambda_sweep.md`**
(Absaetze "Zu g2-b08, g2-b17, g2-b18", "Umstellung des Sweeps und Punkt 1,0", "Rundentabelle des Sweeps", "ERGEBNIS
lambda-Sweep ohne Maske", "ERGEBNIS Arenen der Sweep-Punkte gegen g2-b28sN", "Dieselben drei Arenen JE RUNDE
gelesen", "Train/Val-Brier-Test nach dem Sweep"). Verdikt: der Wertverfall waechst mit lambda (Kopplungs-Hypothese
widerlegt), die Beimischung des Suchwerts ist noetig, kein Sweep-Punkt unterscheidet sich in der Arena von g2-b28
(lambda 0,15 gepoolt z -1,71), und der Wertkopf lernt die Trainingspartien auswendig (alle 10 Laeufe).

**g2-b30: Akteur und Kritiker aus zwei fertigen Netzen (Auftrag des Koordinators 2026-12-04 im Namen des Nutzers;
registriert VOR dem Lauf; Werkzeuge gebaut 2026-12-04, nichts gemessen):**
- **Anlass:** der Wert-Brier ist nach Epoche 1-2 am besten und verfaellt danach, die Policy erreicht ihr Minimum erst
  in Epoche 7; beide teilen einen Rumpf. g2-b25 (Epoche 7) verlor gegen g2-b01, g2-b28 (Epoche 2) nicht (Absaetze
  "ERGEBNIS Arena g2-b25 gegen g2-b01" und "ERGEBNIS Arena g2-b28 gegen g2-b01", `PREREG_entity_g2_carrier_mask_arena.md` par.3 und par.4); ein neuer Wertkopf auf dem spaeten
  Rumpf (g2-b10, g2-b26) brachte in der Arena nichts. Geprueft wird hier ohne Training, ob die Trennung von Akteur
  (Policy) und Kritiker (Wert) Spielstaerke bringt.
- **Netz g2-b30sN:** ein ONNX mit zwei vollstaendigen Entity-Netzen nebeneinander, `policy` aus g2-b25sN, alle anderen
  Ausgaenge (`value`, `value_p`, `value_eu`, Margin-Logits, A1-Bloecke, `points`, `opp_points`) aus g2-b28sN, Blattwert
  `eu` wie bei den Einzelexporten. Export `tools/export_actor_critic_onnx.py` (nutzt den Exportweg von
  `export_onnx.py`, Herkunft mit SHA256 in `.onnx.sources.json`), Spec = Spec von g2-b28sN (hashgleich zu g2-b25sN und
  g2-b26sN, geprueft 2026-12-04 an g2-b28sN/g2-b26sN; die Kette prueft b25 gegen b28 vor dem Start). Geprueft
  2026-12-04: beide Checkpoint-Familien haben Flachbreite 890, Planes 79 Kanaele, d_model 48, Policy 415; A1 aendert
  nur die Rundenbloecke (g2-b28s1 gegen `alphazero_g2-b25s1_p_ep2.pth`: alle 65 gemeinsamen Tensoren bitgleich).
- **Inferenzpfad: tract auf BEIDEN Seiten, nicht nativ.** Die native Entity-Inferenz erkennt ein Netz am Initializer
  `conv.pos` (`engine/src/entity_infer.rs` `onnx_is_entity`) und liest benannte Gewichte eines einzigen Netzes; im
  zusammengesetzten Graphen heissen sie `actor.*`/`critic.*` (HERLEITUNG aus der torch-Namensgebung, die Paritaet
  prueft die Ablehnung). Mit `MOSAIC_ENTITY_NATIVE=1` fiele g2-b30 still auf tract zurueck (`engine/src/net.rs`
  `build_entity_native` gibt `None`), die Einzelseite liefe nativ. Ein nativer Pfad fuer zwei Teilnetze waere eine
  Engine-Aenderung (Wheel-Bau, Anker-Invarianz, Nutzer-Entscheid) und ist NICHT gebaut. Die Kette setzt
  `MOSAIC_ENTITY_NATIVE=0`. Folge: diese Arenen sind mit den nativen Arenen der Linie nicht direkt gepaart; tract und
  nativ duerfen je Ausgabewert bis 1e-3 abweichen (Lade-Selbstpruefung, `net.rs` ENTITY_NATIVE_SELFCHECK_TOL).
- **Paritaet VOR der Arena** (`tools/probes/actor_critic_parity.py`, tract ueber `mosaic_rust.onnx_eval`, 120
  Zustaende aus `data/selfplay_v35-b16-policy-s400_*.pkl`, Toleranz 1e-3 je Ausgabewert): Policy gleich dem
  Arena-ONNX von g2-b25sN, Wertzeile und `points` gleich dem von g2-b28sN, tract gleich PyTorch; Gegenprobe, dass
  Policy von g2-b28sN und Wert von g2-b25sN abweichen; die native Inferenz muss das ONNX ablehnen. Rot heisst: keine
  Arena, Log melden.
- **Native Inferenz fuer das zusammengesetzte Netz (Nutzer 2026-12-04, zu den Arena-Kosten ueber tract: *"bau was
  eigenes als tract"*; Engine-Aenderung auf Anweisung, IN ARBEIT, nicht gebaut):** geplante Bauform: der native Lader
  liest die beiden Netze aus den Initializern `actor.*` und `critic.*` desselben ONNX, rechnet den Kritiker wie ein
  Einzelnetz und ersetzt nur die Policy durch die des Akteurs; der Pfad fuer Einzelnetze bleibt unveraendert. Vor dem
  ersten Einsatz: `cargo test --release`, Wheel-Bau, Anker-Invarianz Zug fuer Zug (`/mosaic-anchor-invariance`) und
  Paritaet nativ gegen PyTorch (`tools/probes/actor_critic_native_parity.py`), alles in einem Fenster ohne Messlauf.
  Die g2-b30-Arenen BEIDER Seeds laufen wie registriert ueber tract zu Ende (Seed 2 nach dem Wheel-Neubau weiter mit
  `MOSAIC_ENTITY_NATIVE=0`), damit die vier Arenen denselben Inferenzpfad haben; nativ spielt erst g2-b34.
- **Lesegrenze (Nutzer 2026-12-04, waehrend der ersten Arena, vor jedem Ergebnis: *"genau derselbe aufbau ist es
  nicht. das ist ein zusammengestoppeltes netz"*):** g2-b30 ist KEIN Zwei-Tuerme-Training. Beide Teile sind Netze, die
  mit gemeinsamem Rumpf auf Policy UND Wert trainiert wurden; keiner ist auf seine Rolle allein optimiert (eigene
  Epochenzahl, eigenes Rezept, eigene Breite). Gewinnt g2-b30, ist das eine untere Schranke fuer getrennte Tuerme.
  Gewinnt es nicht, ist damit nur gezeigt, dass DIESE spaete Policy mit DIESEM fruehen Wert nicht besser spielt;
  die Frage, ob eigens trainierte Tuerme tragen, bleibt offen und braucht einen eigenen Arm (Nutzer-Entscheid).
- **Bauform:** je Seed zwei gespiegelte Arenen, Kette `tools/chains/entity_g2_b30.ps1`: (1) A = g2-b28sN, B = g2-b30sN
  (nur die Policy verschieden: Epoche 7 statt 2 bei gleichem Wert); (2) A = g2-b25sN, B = g2-b30sN (nur Wert, `points`
  und `opp_points` verschieden). Je Arena feste 200 Paare mit mitgeschriebenem SPRT (`--fixed-length`, H1 0,65), @400
  beide Seiten, c_puct 1,5, Blockgroesse 5 (40 Bloecke je Seed), Basis-Seed 20263101, eigene Specs,
  `--log-games`, `--no-promote-winner`, 14 Threads.
- **Entscheidungsmetrik:** je Arena Margin B minus A (Punkte je Partie; Grundmenge Paare der Arena; Block-SE aus
  Bloecken zu 5 Paaren), je Seed (40 Bloecke) und gepoolt ueber beide Seeds (80 Bloecke), mit z und 95-%-KI. Siege und
  Block-z der Siegquote werden mitberichtet, entscheiden aber nicht.
- **Leseregel (gepoolt, je Arena):**
  - **Gewinn:** gegen g2-b28 z >= 2 UND gegen g2-b25 z >= 2. Die Trennung bringt Staerke ueber beide Einzelstaende.
    Folgefrage (Wert-Gradient vom Rumpf abklemmen, zwei Tuerme im Training) oeffnet sich NUR als Nutzer-Entscheid,
    nichts davon wird aus diesem Ergebnis heraus gebaut oder gestartet.
  - **Null:** gegen g2-b28 |z| < 2. Die spaete Policy bringt auf dem fruehen Wert keine nachweisbare Staerke; die Linie
    "Akteur und Kritiker trennen" ist damit GESCHLOSSEN (neue Arme dieser Linie nur mit neuer Registrierung).
  - **Schaden:** gegen g2-b28 z <= -2. Die Policy der Epoche 7 schadet selbst auf dem Wert der Epoche 2; Linie
    geschlossen wie bei Null.
  - **Gemischt:** gegen g2-b28 z >= 2, gegen g2-b25 aber z < 2: kein Gewinn, Befund an den Nutzer.
  - Die Arena gegen g2-b25 allein beantwortet die Wertfrage bei fester spaeter Policy (traegt der fruehe Wert die
    spaete Policy?); sie wird immer mitberichtet. "KI enthaelt 0" ist kein Nachweis von Gleichheit, die Breite des KI
    steht dabei.
- **Dazu die sechs Kennzahlen** (`CLAUDE.md`), je Seite und Seed, als Differenz A minus B mit 95-%-KI ueber die Paare:
  Reihenfuellung, Spalten (voll, max. Hoehe, >= 3 / >= 4), Strafleiste, Plattenpunkte je Kriterium, eigene Punkte,
  Margin (`arena_column_probe.py`, `plate_points_from_arena.py`, `per_pair_scores`), dazu Tiling-Punkte und
  Rundenstrafen wie bei g2-b28. Hinweis ohne Entscheid: gleiche Paarnummern und Basis-Seed wie die Arenen gegen g2-b01
  erlauben einen Blick je gemeinsamem Block, wegen des anderen Inferenzpfads aber schwaecher als dort.
- **Voraussetzung, Stand 2026-12-04 (geprueft per Dateiliste `models/`):** `alphazero_g2-b28sN.pth`,
  `alphazero_g2-b28sN_leafeu.onnx` und `g2-b28sN.spec.json` liegen auf der Hauptmaschine; von g2-b25 liegen nur die
  Epochen-Checkpoints `_p_ep1..8`, NICHT der Arena-Stand mit A1 (`alphazero_g2-b25sN.pth`, `_leafeu.onnx`,
  `g2-b25sN.spec.json`). Der liegt auf der zweiten Maschine (A1 dort gelaufen, `round_block_posttrain_g2-b25sN.json`,
  Basis `_p_ep7`). Die Kette haelt ohne diese Dateien an; ein lokaler Nachbau per A1 waere nicht bitgleich (g2-b26:
  Bloecke reproduzieren A1 nur bis Brier-Differenzen unter 1e-5) und ist nicht vorgesehen.
- UNGEPRUEFT bis zum Lauf: dass tract den zusammengesetzten Graphen laedt und die Kernausgaenge per Name findet
  (Paritaet); ob die Suche `points`/`opp_points` ueberhaupt liest (die Spec setzt `score_utility_c` 0); Dauer. Anhalt
  (HERLEITUNG, keine Planungsgroesse): Netz-Aufruf Entity einthreadig tract 530 us gegen nativ 215 us bei Batch 1
  (`docs/measured_runtimes.md`, Zeile g1k), g2-b30 rechnet zwei Netze je Blatt; die nativen Arenen g2-b28 gegen
  g2-b01 brauchten 5,82 / 5,86 s je Partie bei 14 Threads. Die Arenen hier werden deutlich laenger dauern.
- **ERGEBNIS Seed 1 (2026-12-04; EIN Seed, das Verdikt der Leseregel gibt es erst gepoolt ueber beide Seeds).**
  Quellen: `evaluations/artifacts/paired_g2-b28s1_vs_g2-b30s1_s20263101_fixed200.json`,
  `paired_g2-b25s1_vs_g2-b30s1_s20263101_fixed200.json`, dazu `plate_points_b30_*`, `arena_columns_b30_*` und die
  Rundenlesung `arena_round_breakdown_b30_s1.json`. Je Arena n = 200 Paare = 400 Partien = 40 Bloecke zu 5 Paaren,
  Grundmenge alle Partien der Arena. Margin = Punkte B minus Punkte A je Partie, Mittel ueber Blockmittel, z aus der
  Block-SE (`arena_round_breakdown.py`, Zeile "Endstand").
  - **Arena (1), A = g2-b28s1 (nur die Policy verschieden): kein Unterschied.** Margin B minus A +0,74, z +0,98.
    Siege 205:195 fuer g2-b28s1 (Paare 50 / 45 / 105 geteilt, McNemar p = 0,68). Punkte 55,99 gegen 56,73,
    Strafleiste 8,93 gegen 9,21, Spalten >= 4 je Partie 2,31 gegen 2,35, volle Spalten 0,953 gegen 0,950; je
    Kriterium kein Paar-KI ohne 0 (am naechsten Spezialfelder A minus B -0,62 [-1,26; +0,01], 89 Paare).
    **Je Runde:** Margin kumuliert ohne Endwertung nach R1 bis R5 +0,22 (z +2,03) / +0,60 (+2,24) / +1,29 (+2,69) /
    +0,97 (+1,49) / +0,32 (+0,47); g2-b30s1 liegt bis R3 vorn und gibt den Vorsprung in R4 und R5 ab (Rundensaldo
    R4 -0,32, R5 -0,65; Rundenstrafe in R4 +0,53, z +2,30). Endwertung +0,42 (z +1,20).
  - **Arena (2), A = g2-b25s1 (nur der Wert verschieden): g2-b30s1 klar vorn.** Margin B minus A +5,30, z +5,58.
    Siege 242:158 (SPRT-Schranke H0 schon bei Block 8 gekreuzt; fuer diese Richtung nicht ausgelegt). Punkte 53,66
    gegen 58,96, Strafleiste 9,75 gegen 8,88, Spalten >= 4 je Partie 2,21 gegen 2,44, volle Spalten 0,920 gegen
    1,000. Plattenpunkte: Eckplatten A minus B -0,96 [-1,74; -0,18] (68 Paare), Aeussere Felder -0,48 [-0,76;
    -0,21] (89 Paare), die uebrigen Kriterien mit 0 im KI. **Je Runde:** Margin kumuliert ohne Endwertung -0,24
    (z -2,29) / +0,15 (+0,43) / +2,65 (+3,84) / +5,23 (+6,38) / +4,47 (+5,09); der Vorsprung entsteht in R3 und R4
    (Rundensaldo +2,50, z +5,26, und +2,58, z +4,42), R5 gibt 0,76 zurueck (z -1,45). Er kommt aus dem Legen:
    Tiling-Punkte Summe +5,26 (z +8,26), im Drafting vollgemachte Musterreihen +0,97 je Partie (z +9,60), gelegte
    Steine +0,91 (z +10,48). Endwertung +0,83 (z +2,08).
  - **Lesung bis hierher (HERLEITUNG, ein Seed):** der fruehe Wert (Epoche 2) traegt die spaete Policy deutlich
    besser als der spaete Wert; die spaete Policy bringt auf dem fruehen Wert nichts Nachweisbares. Das passt zur
    Richtung "Null" der Leseregel, entschieden ist es erst mit Seed 2.
  - **Laufzeit:** Arena (1) 10.379 s Wanduhr, 48.832 s CPU; Arena (2) 10.493 s Wanduhr, 49.215 s CPU; je 14 Threads,
    25,95 bzw. 26,23 s je Partie (tract, zwei Netze je Blatt).
  - **Berichtigung:** der Zwischenstand von Arena (1) nannte hier zunaechst "Margin +1,48, Paar-KI [-2,16; +5,12]".
    Das war die Zeile "marge" von `plate_points_from_arena.py` (eigene minus gegnerische Punkte, als Differenz
    zwischen den Seiten doppelt gezaehlt), nicht die registrierte Groesse. Punkte B minus A sind +0,74.
  - **Nebenlast:** waehrend Arena (2) lief einmal ein kurzes Python-Skript des Koordinators (Lesen des Artefakts
    von Arena (1), Dauer ungemessen, geschaetzt unter 1 s). Records nicht auf Auffaelligkeiten geprueft ueber die
    Bilanz-Waechter hinaus (Seitenzuordnung und Bilanz 400/400 in beiden Arenen).
- **ERGEBNIS Seed 2 und VERDIKT gepoolt (2026-12-05).** Quellen: `paired_g2-b28s2_vs_g2-b30s2_s20263101_fixed200.json`,
  `paired_g2-b25s2_vs_g2-b30s2_s20263101_fixed200.json`, `plate_points_b30_*s2*`, `arena_columns_b30_*s2*`, Rundenlesung
  je Seed und gepoolt `arena_round_breakdown_b30_vs_b28_pooled.json` und `arena_round_breakdown_b30_vs_b25_pooled.json`
  (alle unter `evaluations/artifacts/`). Je Arena n = 200 Paare = 400 Partien = 40 Bloecke zu 5 Paaren; gepoolt 400
  Paare = 800 Partien = 80 Bloecke. Margin = Punkte B minus A je Partie, Mittel ueber Blockmittel, z aus der Block-SE
  (`arena_round_breakdown.py`, Zeile "Endstand"). Seitenzuordnung und Bilanz in allen vier Arenen 400/400.
  - **Seed 2, Arena (1), A = g2-b28s2:** Margin +1,89, z +2,12. Siege 224:176 fuer g2-b30s2 (Paare 40 / 64 / 96
    geteilt, McNemar p = 0,024). Punkte 55,66 gegen 57,55, Strafleiste 8,89 gegen 8,89, volle Spalten 0,998 gegen
    1,065, Spalten >= 4 je Partie 2,32 gegen 2,35, >= 3: 3,25 gegen 3,33, Reihenfuellung (Summe) 17,96 gegen 18,10. Je
    Kriterium (A minus B, Paar-Mittel und SE, nur beidseitig aktive Paare): Vertikale Reihen -0,86 (SE 0,69, 61
    Paare), Spezialfelder -0,37 (SE 0,40, 89 Paare), die uebrigen betragsmaessig unter 0,4; keines ueber 2 SE.
    Je Runde: Margin kumuliert ohne Endwertung -0,10 / +0,12 / +0,22 / +0,84 / +1,44 (z +1,87), Endwertung +0,45
    (z +1,25); anders als Seed 1 entsteht der Vorsprung hier in R4 und R5. Tiling-Punkte Summe +1,58 (z +2,23), davon
    horizontal +1,12 (z +3,02).
  - **Seed 2, Arena (2), A = g2-b25s2:** Margin +6,69, z +7,64. Siege 255:145 (Paare 29 / 84 / 87). Punkte 52,88 gegen
    59,58, Strafleiste 10,36 gegen 9,06, volle Spalten 0,875 gegen 1,087, Spalten >= 4 je Partie 2,15 gegen 2,44,
    Reihenfuellung 17,46 gegen 18,63. Je Kriterium: Vertikale Reihen -1,95 (SE 0,70, 61 Paare), Aeussere Felder -0,35
    (SE 0,15, 89 Paare), die uebrigen unter 2 SE. Je Runde: Margin kumuliert -0,27 (z -2,03) / -0,22 / +2,29 / +5,22 /
    +5,52 (z +7,64), Rundensaldo R3 +2,52 (z +5,74) und R4 +2,92 (z +4,87); Endwertung +1,17 (z +3,37).
  - **Gepoolt gegen g2-b28 (80 Bloecke): Margin +1,31, z +2,25.** Margin kumuliert ohne Endwertung +0,06 / +0,36 (z
    +1,97) / +0,76 (z +2,31) / +0,90 (z +1,81) / +0,88 (z +1,71), Endwertung +0,44 (z +1,74). Tiling-Punkte Summe
    +1,23 (z +2,50), davon horizontal +0,84 (z +3,16); im Drafting weniger Zuege in Reihe 4-6 in R2 (-0,12, z -3,41).
  - **Gepoolt gegen g2-b25 (80 Bloecke): Margin +6,00, z +9,27.** Margin kumuliert -0,25 (z -3,03) / -0,03 / +2,47 /
    +5,22 / +5,00 (z +8,80), Rundensaldo R3 +2,51 (z +7,81), R4 +2,75 (z +6,61), Endwertung +1,00 (z +3,79);
    Tiling-Punkte Summe +5,29 (z +10,61). In R1 liegt g2-b30 in beiden Seeds leicht zurueck.
  - **VERDIKT nach der Leseregel: GEWINN** (gegen g2-b28 z +2,25 >= 2 UND gegen g2-b25 z +9,27 >= 2). Die Trennung
    von spaeter Policy und fruehem Wert bringt Staerke ueber beide Einzelstaende.
  - **Wie fest das ist:** die Schwelle gegen g2-b28 ist knapp genommen, und die Seeds tragen ungleich (Seed 1 +0,74,
    z +0,98; Seed 2 +1,89, z +2,12); der Rundenverlauf des Vorsprungs ist zwischen den Seeds verschieden (Seed 1 bis
    R3, Seed 2 ab R4). Gegen g2-b25 ist der Befund in beiden Seeds gleich gross und gleich gelagert (R3 und R4, aus
    dem Legen). Die Leseregel "Null" (|z| < 2 gegen g2-b28), nach Seed 1 die erwartete Richtung, ist gepoolt NICHT
    erfuellt.
  - **Folge:** die in der Leseregel genannte Folgefrage (zwei Tuerme im Training) ist vom Nutzer schon entschieden und
    freigegeben (`PREREG_entity_shared_base_towers.md` par.5, 2026-12-04); g2-b35 laeuft.
  - **Laufzeit Seed 2:** Arena (1) 10.206,8 s Wanduhr, 84.896,5 s CPU; Arena (2) 9.974,0 s, 84.866,3 s CPU; je 14
    Threads, `--board-calls parallel`, 25,52 bzw. 24,94 s je Partie; GEBREMST (daneben GPU-Training g2-b31 bis 23:25).
  - **Nebenlast Seed 2:** neben den Arenen liefen mehrere kurze Python- und Grep-Aufrufe des Koordinators
    (Manifest-Lesungen, Index-Generator) und durchgehend das GPU-Training. Bloecke 1 und 2 von Arena (1) sind danach
    exklusiv und unter Build-Last Feld fuer Feld gleich reproduziert (`arena_load_bytecheck_*.json`); die uebrigen
    Bloecke sind nicht einzeln nachgeprueft.

**Auslastungssonde des Entity-Netzes: AUSGELAGERT nach `PREREG_entity_capacity_probe.md`.** Frage: ist das
Entity-Netz passend gross, oder traegt es ungenutzte Kapazitaet? Verdikt: Rumpf und Fusion zeigen keinen Hinweis auf
ueberschuessige Breite; tot ist nur ein Teil der versteckten Wertkopf-Schicht.

**Nutzer-Entscheide 2026-12-04 nach Sweep, Arenen und Train/Val-Brier-Test** (Wortlaut: *"1 nicht, 2 neu fassen, 3
direkter test registrieren, 4 nein, 5 nachziehen, 11 streichen, 10 bestaetigt, 6 wird eventuell abgeloest durch die
zwei tuerme"*; die Nummern sind die der Vorlage des Koordinators):
1. **Kein Punkt unter lambda 0,15.** Der untere Rand des Sweeps bleibt offen und wird nicht gemessen.
2. **Leseregel "lambda je Runde" neu gefasst** (Wortlaut Koordinator, im Auftrag): ein rundenabhaengiges lambda ist
   nur gestuetzt, wenn sich die WIRKUNG zwischen den Runden unterscheidet, nicht schon, wenn sie in einer fruehen
   Runde signifikant ist. Gemessen wird die Differenz der Differenzen: (Brier lambda hoch minus Brier 0,3) in der
   fruehen Runde (R1 bzw. R2) minus dieselbe Differenz in R5, an derselben Epoche, gepaart mit Datei-Bootstrap ueber
   den Tessa-Val-Satz. Gestuetzt, wenn deren KI in beiden Seeds die Null ausschliesst UND die Differenz in R5 selbst
   nicht signifikant schlechter ist. Ist der Schaden in allen Runden gleich gerichtet und nur verschieden gross,
   gilt "nicht gestuetzt". Die Anwendung auf den Sweep steht aus (Nachrechnung ohne neuen Lauf, zusammen mit
   Punkt 5); bis dahin traegt der Sweep KEINE Aussage fuer einen Arm mit rundenabhaengigem lambda.
3. **Direkter Test auf Auswendiglernen: Arm g2-b31, registriert, nicht gebaut** (Absatz "g2-b31" unten).
4. **Keine Diagnose-Arena zur Trennung von Epoche und Seed** bei lambda 0,15; die Lesung "der Stil haengt an der
   Epoche" bleibt eine Herleitung.
5. **"Beimischung noetig" wird an Epoche 1 statt 2 gegen g2-b25 nachgerechnet** (ohne neuen Lauf; steht aus).
6. g2-b10 als Standard im Rezept: ENTSCHIEDEN, NEIN (Nutzer 2026-12-04: *"Somit sind b10 und b26 durch bzw. werden
   von den zwei tuermen abgeloest"*). g2-b10 und g2-b26 (Wertkopf-Nachtraining auf eingefrorenem Rumpf) sind
   abgeschlossen und werden kein Rezept-Standard; die Frage "Wert getrennt von der Policy trainieren" traegt ab hier
   g2-b35 (`PREREG_entity_shared_base_towers.md`). Keine Wiedervorlage.
10. Die drei Festlegungen der Auswahlregel sind BESTAETIGT (g2-b28 bleibt Epoche 2; Bezugspunkt des Sweeps g2-b25sN an
   Epoche 2; Runden 3-5).
11. pdose-Stufen auf 4 Epochen: GESTRICHEN (`PREREG_entity_g2_dose_curve.md` par.7b).

**g2-b31: Wert-Unterstichprobe auf Partie-Ebene (Nutzer 2026-12-04: *"3 direkter test registrieren"*; registriert VOR
dem Bau und VOR dem Lauf):**
- **Anlass:** der Train/Val-Brier-Test (`PREREG_entity_g2_lambda_sweep.md` par.5) stuetzt "Auswendiglernen auf Partie-Ebene" in allen 10 Laeufen. Heute zieht
  `value_subsample_mask` (`engine/py/margin_dist.py:200`) je Partie rund ein Viertel der ZEILEN, in jeder Epoche neu:
  jede Partie ist in jeder der 8 Epochen vertreten und zeigt dem Wertkopf achtmal denselben Ausgang.
- **Eingriff (einziger Unterschied zu g2-b25):** die Maske waehlt Partien statt Zeilen. Jede Partie traegt den
  Wertverlust mit ALLEN ihren Zeilen in genau jeder vierten Epoche (Versatz aus hash(Partie, Seed)), in den anderen
  drei gar nicht. Zahl der Wert-Zeilen je Epoche im Erwartungswert wie bisher (ein Viertel), jede Partie wird in 8
  Epochen 2-mal statt 8-mal gesehen. Policy, `points`, lambda 0,3, Fenster, Cache und Epochenzahl wie g2-b25.
- **Bezug:** g2-b25sN (dieselben Seeds), Epochen-Checkpoints 1-8 liegen lokal.
- **Entscheidungsmetrik (vor dem Lauf, je Runde gelesen):**
  1. **Verfall gebremst:** Brier R3-R5 auf dem Tessa-Val-Satz, g2-b31 gegen g2-b25 an derselben Epoche, gepaart mit
     Datei-Bootstrap; gestuetzt, wenn g2-b31 an Epoche 7 in beiden Seeds in mindestens zwei der drei Runden
     signifikant besser und in keiner signifikant schlechter ist. R1 und R2 werden mitberichtet.
  2. **Luecke kleiner:** Val minus Train an Epoche 8 (Verfahren des Train/Val-Brier-Tests, dieselben 40 + 40
     Dateien) in beiden Seeds unter der von g2-b25 (0,038 / 0,034), mit disjunkten KI.
  3. **Nichts verloren am Anfang:** an Epoche 1 und 2 in R3-R5 nicht signifikant schlechter als g2-b25 (die Maske
     aendert, welche Zeilen zusammen im Batch stehen: weniger verschiedene Partien je Schritt).
  4. **Arena nur ueber die Auswahlregel:** besteht eine Epoche ab 4 die Regel (Bezug g2-b25sN Epoche 2), geht sie mit
     A1 gegen g2-b28sN in die Arena (Bauform wie die Sweep-Punkte), ausgewertet je Runde. Besteht keine, gibt es
     keine Arena, und der Arm ist offline entschieden.
- **Lesung:** 1 und 2 erfuellt: das Auswendiglernen haengt an der Wiederholung der Partie, die Maske wird
  Rezept-Kandidat (Nutzer-Entscheid). 2 erfuellt, 1 nicht: die Luecke schrumpft, aber der Val-Verfall hat eine
  andere Ursache. Keines: der Hebel liegt nicht in der Wiederholung.
- **Kosten (HERLEITUNG aus den Sweep-Laeufen):** zwei Trainings zu je rund 3.000-3.150 s, Auswertung rund 20 min.
- **Bau:** neuer Knopf in `train.py` und Maske in `engine/py/margin_dist.py`, Test der Maske (jede Partie genau
  2-mal in 8 Epochen, Zeilenanteil je Epoche), eigene Rezeptklasse; Knopf in den Resume-Fingerabdruck und das
  Manifest. Bau freigegeben (Nutzer 2026-12-04: *"ja alles bauen"*), Lauf freigegeben (Nutzer 2026-12-04: *"Ja, b31 starten"*): beide Seeds auf der GPU, sobald die Tests der Partie-Maske gruen sind, parallel zur Arena g2-b30 Seed 2 auf der CPU; die Trainingslaufzeit ist dann als gebremst zu markieren. Nutzer dazu: der Arm ist die Basis fuer den Wert-Turm von g2-b35 (`PREREG_entity_shared_base_towers.md` par.2).
- **ERGEBNIS g2-b31 (2026-12-05): KEINE der Lesungen erfuellt, der Hebel liegt nicht in der Wiederholung; keine
  Arena.** Training beider Seeds 2026-12-04 18:00-23:25 (Seed 2: 10.569 s, GEBREMST durch die Arena g2-b30 Seed 2).
  - **Lesung 1 (Verfall gebremst): NICHT gestuetzt.** Tessa-Val-Satz (`data/window_entity_g1_k12_val.txt`, 302.995
    Wert-Zeilen), g2-b25sN minus g2-b31sN an derselben Epoche, gepaarter Datei-Bootstrap, 95-%-KI, positiv = g2-b31
    besser (`tools/probes/dose_curve_pairs.py`, Artefakte `evaluations/artifacts/b31_vs_b25_tessa_val_eval.json` und
    `b31_vs_b25_tessa_pairs.json`). An Epoche 7: R3 -0,0075 [-0,0109; -0,0039] / -0,0052 [-0,0085; -0,0018], R4
    -0,0081 [-0,0114; -0,0049] / -0,0070 [-0,0105; -0,0032], R5 -0,0052 [-0,0075; -0,0026] / -0,0057 [-0,0084;
    -0,0029] (Seed 1 / Seed 2): g2-b31 ist in allen drei Runden und beiden Seeds signifikant SCHLECHTER. Dasselbe
    Vorzeichen mit KI ganz unter 0 an allen 8 Epochen, in R3, R4, R5 und gesamt, in beiden Seeds (48 von 48 Zellen
    R3-R5).
  - **Lesung 3 (nichts verloren am Anfang): VERLETZT.** Epoche 1: R3 -0,0092 / -0,0107, R4 -0,0095 / -0,0089, R5
    -0,0045 / -0,0029; Epoche 2: R3 -0,0100 / -0,0101, R4 -0,0097 / -0,0072, R5 -0,0043 / -0,0036; alle KI unter 0.
  - **Lesung 2 (Luecke kleiner): NICHT erfuellt, die Luecke ist groesser.** Train/Val-Brier-Test auf denselben 40 + 40
    Dateien (`train_val_brier_g2-b31sN_{val,train}.json`, Auswertung mit `train_val_brier_readout.evaluate_run`,
    Artefakt `train_val_brier_b31_vs_b25_readout.json`; Rundenmenge all_rounds, Luecke = Val minus Train, zwei
    unabhaengige Datei-Bootstraps): Epoche 8 g2-b31 +0,0439 [+0,0295; +0,0583] / +0,0393 [+0,0239; +0,0545] gegen
    g2-b25 +0,0377 [+0,0231; +0,0522] / +0,0339 [+0,0198; +0,0474]. Train-Brier Epoche 8: 0,1542 / 0,1589 gegen
    0,1559 / 0,1579; Val-Brier 0,1982 / 0,1982 gegen 0,1936 / 0,1917. Die Luecke steht bei g2-b31 schon an Epoche 2
    offen (+0,0198 / +0,0184, KI ueber 0), bei g2-b25 erst an Epoche 4. Selbstpruefung gegen `epoch_history` in allen
    vier Laeufen PASS (die Val-Liste ist der Val-Split der Laeufe).
  - **Lesung 4 (Arena ueber die Auswahlregel): keine Epoche besteht.** Gegen g2-b25sN Epoche 2 sind die Epochen 4-8
    in R3 um 0,014 bis 0,019 und in R4 um 0,012 bis 0,020 schlechter (alle KI unter 0), in R5 um 0,003 bis 0,006
    (Seed 2 Epoche 5 und 7 mit 0 am KI-Rand). Keine Arena, kein A1; der Arm ist offline entschieden.
  - **Policy (mitberichtet):** an derselben Epoche -0,0025 bis -0,0048 schlechter, alle KI unter 0, beide Seeds.
  - **Lesung (HERLEITUNG):** seltenere Wiederholung derselben Partie macht den Wertkopf nicht besser, sondern
    schlechter, bei unveraendert fallendem Train-Brier. Mit ganzen Partien je Schritt sieht der Wertkopf weniger
    verschiedene Partien je Batch und je Epoche nur ein Viertel der Ausgaenge; ob der Schaden daher kommt, ist nicht
    getrennt gemessen. Der Eindruck aus dem Trainings-Val von Seed 1 (Minimum bei Epoche 4) wiederholt sich in Seed 2
    nicht und traegt auf dem Tessa-Val-Satz nicht.
  - **Folge fuer g2-b35:** Phase 2 laeuft mit der Zeilen-Maske (`phase2_row`); `phase2_game` wird nicht gefahren.
  - **Laufzeit der Auswertung:** Tessa-Val 32 Checkpoints 816,3 s Wanduhr (CUDA, neben dem Training g2-b35s1_p1,
    GEBREMST).

**g2-b81 bis g2-b85: Policy lernt weiter, der Wert haelt sich am Lehrer (registriert 2026-12-08, VOR Bau und Lauf).**
Nutzer 2026-12-08: *"die allgemeine frage ist wie wir nun den value head und die policy gemeinsam trainieren"*; auf
den Vorschlag des Koordinators (Lehrer-Ziel ab dem Brier-Minimum): *"dann waere es aber wirklich sinnvoll auch
zwischenstaende zu haben damit wir wirklich brierbest erwischen. das dann gepaart mit dem rundenbloecken und der
stauchung."*, dann *"Ja, registrieren"*.
- **Anlass (gemessen):** die Policy faellt bis Epoche 7, der Wert hat sein Brier-Minimum in Epoche 1 oder 2 und
  verfaellt danach (`PREREG_entity_g2_lambda_sweep.md` par.5: Auswendiglernen auf Partie-Ebene gestuetzt). g2-b28
  haelt deshalb BEIDE Koepfe auf Epoche 2. g2-b30 (Policy Epoche 7 auf Wert Epoche 2, zwei Netze, doppelte Inferenz)
  schlaegt g2-b28 gepoolt mit z +2,25 (Absatz "g2-b30"). Ausgeschieden sind: jede Partie seltener zeigen (g2-b31),
  mehr Suchwert im Ziel (lambda-Sweep), neuer Wertkopf auf spaetem Rumpf (g2-b10, g2-b26), getrennte Tuerme
  (zurueckgestellt 2026-12-08).
- **Frage:** laesst sich der Gewinn von g2-b30 in EIN Netz mit einfacher Inferenz holen, wenn der Wert-Hauptkopf ab
  seinem Brier-Minimum gegen einen festen Lehrer lernt statt gegen das harte Partie-Ende? HYPOTHESE, nicht
  gemessen: der Verfall haengt am FORM-Teil des Ziels (je Partie konstant und hart, Tuerme-Prereg par.5d); der
  Lehrer ersetzt nur diesen Teil, der Seiten-Teil (0,3 Ende plus 0,7 Suchwert) bleibt. Der Wert wird damit nicht
  besser als sein Lehrer; geprueft wird, ob er seinen Stand haelt, waehrend die Policy weiterlernt.
- **Stufe 1, g2-b81sN_p:** Rezept `models/entity_g2_b25.recipe.json` Klasse `base` (Warmstart g1-b58, lambda 0,3,
  q 0,25, ohne Traeger-Maske, Lernrate 5e-05, Cosine `lr_t_max` 12), aber nur 3 Epochen und mit Zwischenstaenden
  bei 1/4, 1/2 und 3/4 JEDER Epoche; mit den drei Epochenstaenden 12 Staende je Seed. Der Lauf ist ein neues
  Training, kein Nachlesen von g2-b25sN (ob das Training bei gleichem Seed bitgleich wiederholt, ist UNGEPRUEFT).
- **Standwahl (Regel VOR dem Lauf):** je Seed der Stand mit dem kleinsten zeilengewichteten Brier ueber R3 bis R5
  auf dem Tessa-Val-Satz (`data/window_entity_g1_k12_val.txt`, n = 302.995 Wert-Zeilen ueber alle Runden,
  Grundmenge der Regel die Zeilen R3 bis R5, Einheit Brier des Hauptkopfs gegen den reinen Ausgang), dieselbe Regel
  wie bei g2-b67 / g2-b68 / g2-b45 (`tools/chains/entity_g2_b65_remote_pick.py`, `weighted_late_brier`). Liegt das
  Minimum am letzten Stand (Epoche 3), wird Stufe 1 um eine Epoche verlaengert, bevor gewaehlt wird.
- **Stufe 2, g2-b82sN (mu 0,0) und g2-b83sN (mu 0,5):** Start am gewaehlten Stand, weiter bis zum Ende von Epoche 8
  im SELBEN Lernraten-Plan (kein Neustart bei 5e-05). Policy, `points`, `opp_points` und der Seiten-Teil des
  Wertziels unveraendert; Form-Ziel des Wert-Hauptkopfs = mu * Form(echtes Ende) + (1 - mu) * Form(Lehrer am selben
  Zustand), Lehrer = der gewaehlte Stand desselben Seeds (`--margin-form-teacher`, Quelle `same`, Ausgang `main`;
  Tuerme-Prereg par.5d, g2-b49 Quelle `a`). mu als zwei Stufen statt eines gesetzten Werts. Je Seed alle
  Epochenstaende sichern; gelesen wird der Verlauf von Policy-Val und Brier R3 bis R5 je Epoche gegen g2-b25sN.
- **Stufe 3, g2-b84sN (auf g2-b82sN) und g2-b85sN (auf g2-b83sN):** A1 wie bei g2-b28 (`round_block_probe.py`,
  Rezept `entity_g2_b25` Klasse `base`, 4 Epochen, Lernrate 5e-05), Export `--margin-leaf-mode eu`, native Paritaet,
  Spec = Kopie von `models/g2-b28sN.spec.json`. Ausgangsstand je Seed: die Epoche mit der kleinsten
  `policy_val_loss`, SOFERN ihr Brier R3 bis R5 den des Lehrers um hoechstens 0,0005 uebersteigt (Schwelle wie beim
  Stufen-Entscheid g2-b42, Tuerme-Prereg par.5e; hier GESETZT, nicht fuer diese Frage gemessen); sonst die spaeteste
  Epoche, die das erfuellt. Erfuellt keine Epoche nach dem Start die Schwelle, ist das der Befund und der Arm geht
  nicht in die Arena.
- **Entscheidungsmetrik:** gepaarte Arena gegen g2-b28sN in der Bauform der Tags t9 ff. (200 Paare je Seed, @400,
  Blockgroesse 5, nativ; Kandidat Seite B, Margin B minus A), Tags t15 (g2-b84) und t16 (g2-b85); gepoolt 80 Bloecke
  ueber beide Seeds, GEWINN bei z >= 2, VERLUST bei z <= -2, sonst kein Unterschied nachgewiesen. Obermarke zum
  Einordnen ist g2-b30 gegen g2-b28 (z +2,25); eine eigene Arena gegen g2-b30 nur bei GEWINN und auf Nutzer-Entscheid
  (g2-b30 laeuft nur ueber tract). Geht nur eine mu-Stufe in die Arena, entfaellt der andere Tag.
- **Kombinierter Ast (Nutzer 2026-12-08: *"b81 ueberlappt sich dann aber mit den rundenbloecken derivaten. aber das
  ist ok, es ist mal ein kombinierter ast."*):** Stufe 3 nimmt die Rundenbloecke in der Form von g2-b28 (freie
  Logits, hartes Ziel), damit sich der Arm von g2-b28 nur in Rumpf, Policy und Hauptkopf unterscheidet. Die Derivate
  der Bloecke laufen getrennt (`PREREG_entity_round_result_heads.md` par.10, g2-b72 bis g2-b77); gewinnt dort eines,
  wird es hier als eigener Schritt auf den Stand der Stufe 2 gesetzt und eigens registriert.
- **Stauchung (BEDINGT, eigener Schritt):** das Spec-Feld `leaf_value_round_scale` wirkt nach dem Netz und laesst
  sich mit jedem Stand kombinieren. Die Faktoren werden je Netz neu gefittet; die Fit-Basis ist offen
  (`PREREG_entity_value_metric_validation.md` par.7f). Eine gestauchte Seite des Gewinners wird dort registriert,
  sobald par.7f entschieden ist und der Arm hier nicht verliert.
- **Bau, Stand 2026-12-08 (VOR dem Lauf):**
  - **(a) Zwischenstaende je Epoche: GEBAUT.** Neuer Schalter `--epoch-snapshots` in `train.py` (Anteile in (0, 1);
    Dateien `alphazero_<name>_e<E>p<NN>.pth`, fuer Epoche 1 dieselben Namen wie `--first-epoch-snapshots`, beide
    Schalter schliessen sich aus; zusaetzliches Feld `snapshot_epoch`; ueber Rezept setzbar, steht in Manifest und
    Fingerabdruck). Ohne den Schalter ist der Bestandspfad unveraendert (Diff vom Koordinator gelesen). Tests
    `test_epoch_snapshots` und `test_epoch_snapshots_parser_and_train_signature` in
    `tools/tests/test_towers_value_arms.py`; gelaufen 58 Tests OK (Bericht des Subagenten). UNGEPRUEFT: ein echter
    Trainingslauf mit dem Schalter (Schreiben der Staende, Bitgleichheit der Epochen, Verhalten nach `--resume`).
  - **Auswertung der Staende:** `tools/checkpoint_val_eval.py` nimmt eine ausdrueckliche Checkpoint-Liste und kann
    sie lesen; die Ketten globben nur `_e1p*` (`tools/chains/entity_g2_value_arms.ps1`) und finden `_e2p*` nicht.
    Fuer Stufe 1 wird die Liste von Hand bzw. in einer eigenen Kette uebergeben (Angabe des Subagenten, nicht
    nachgelesen).
  - **(b) Startweg der Stufe 2: GEBAUT am 2026-12-08 (Nutzer: *"Ja, bauen"*), Schalter
    `--lr-schedule-start-epoch K`** (`lr_schedule_start_epoch_error`, `cosine_lr_factor`, `build_cosine_scheduler` in
    `train.py`; Default 0 = Bestandsaufruf). Epoche 1 des Laufs bekommt in jeder Parametergruppe die Lernrate der
    Epoche K + 1 eines durchgehenden Laufs mit gleichem T_max. Verlangt `--lr-schedule cosine`, ein ausdrueckliches
    `--lr-t-max` und K plus `--epochs` <= T_max; schliesst `--resume` aus (ein abgebrochener Stufe-2-Lauf startet
    von vorn). Der Wert steht nur bei K > 0 im Manifest. Vom Koordinator nachgerechnet: K = 2, T_max 8, 6 Epochen
    gegen einen durchgehenden Plan, Abweichung 0, Startfaktor 0,8536 (eine Parametergruppe). Tests
    `LrScheduleStartEpoch` in `tools/tests/test_towers_value_arms.py` (62 Tests OK, Bericht des Subagenten),
    `tools/tests/test_train_manifest_flags.py` (12 Tests OK, selbst gelaufen). UNGEPRUEFT: ein echter Lauf von
    `train()` mit K > 0 (Druckzeile, Manifest, Lernraten im Log). Befund aus dem Code, der den Schalter noetig
    machte: der Cosine-Plan schreitet einmal je Epoche fort, die Lernrate ist innerhalb einer Epoche konstant. `--load` laedt einen
    Zwischenstand als reinen Gewichts-Warmstart (Optimierer frisch, Plan beginnt bei Schritt 0); `--resume` greift
    nur an Epochengrenzen und verlangt dasselbe Rezept, ein geaendertes Wertziel bricht dort ab; der Zwischenstand
    traegt weder Optimierer- noch Zufallszustand (Angaben des Subagenten mit Fundstellen, vom Koordinator nur der
    Plan nachgelesen). FOLGE fuer die Registrierung: Stufe 2 startet am gewaehlten Stand als Warmstart und laeuft
    in GANZEN Epochen; der Rest der angefangenen Epoche wird nicht in derselben Batch-Reihenfolge nachgeholt.
    K = Zahl der im Ursprungslauf fertigen Epochen. Der Optimierer startet frisch; ob das eine Rolle spielt,
    ist UNGEPRUEFT. Epochenzahl der Stufe 2 = 8 minus K, damit der Plan dort endet, wo der von g2-b25 endet.
  - **(c)** Das Lehrer-Ziel am Hauptkopf des gemeinsamen Netzes ist nie gelaufen; die Eingangspruefung verlangt
    keine Tuerme (`margin_form_teacher_error`, `train.py`), und `--margin-form-teacher` nimmt einen Zwischenstand
    als Namen an (Angabe des Subagenten). Ein Lauf ist UNGEPRUEFT.
- **Kosten (HERLEITUNG aus Epochenzahlen, keine Laufzeit):** je Seed 3 Epochen Stufe 1 plus je mu-Stufe rund 5 bis
  7 Epochen Stufe 2, dazu je Stand ein A1 (g2-b75s1: 3.292 s, GEBREMST) und je Tag zwei Arenen.
- **Kennungen:** g2-b81 bis g2-b85, t15, t16 am 2026-12-08 frei (grep ueber `evaluations/`, `docs/`, `tools/`,
  `models/`; vergeben waren g2-b79, g2-b80, w10, w11).

**Zwei Tuerme auf geteilter Basis (g2-b35) und die gestrichenen Arme g2-b32 bis g2-b34: AUSGELAGERT nach
`evaluations/PREREG_entity_shared_base_towers.md`** (Nutzer 2026-12-04: *"mach eine eigene prereg daraus. die
stammdatei ist viel zu gross"*). Hier bleiben g2-b30 (zusammengesetztes Netz, untere Schranke), g2-b31 (Partie-Maske)
und die rollenbezogene Auslastungssonde; die neue Datei verweist auf sie.

**Rollenbezogene Auslastungssonde (Nutzer 2026-12-04: *"ja, plane die rollenbezogene sonde nach den b30 arenen
ein"*; registriert VOR dem Bau und VOR dem Lauf, DIAGNOSE):**
- **Frage:** braucht die Policy im Akteur-Turm bzw. der Wert im Kritiker-Turm von g2-b30 nur einen Teil der Breite
  von Rumpf und Fusion, und nutzen beide Koepfe dieselben oder verschiedene Einheiten? Die Auslastungssonde (`PREREG_entity_capacity_probe.md`)
  misst nur die Varianz der Aktivierungen, nicht, welcher Kopf sie verwendet.
- **Netze:** Akteur `alphazero_g2-b25s{1,2}.pth` (Policy-Epoche 7 mit A1), Kritiker `alphazero_g2-b28s{1,2}.pth`
  (Epoche 2 mit A1); an JEDEM Netz beide Rollen, damit "Rolle" und "Netzstand" getrennt lesbar sind.
- **Daten:** Tessa-Val-Satz (`data/window_entity_g1_k12_val.txt`, 150 Dateien), Auswahl- und Pruefhaelfte wie bei
  A1 (Seed 20261201, je 75 Dateien); je Runde R1-R5 gleich viele Zeilen, Ziehung mit festem Seed, dieselben Zeilen
  fuer alle Netze. Die Zeilenzahl je Runde wird beim Bau festgelegt und VOR dem Lauf hier nachgetragen.
- **Verfahren (geplant, nicht gebaut):** je Schicht (Rumpf-Bloecke, abgeflachter Ausgang, Flach-Zweig, Fusion 1 und
  2) bekommt jede Einheit auf der Auswahlhaelfte je Rolle eine Wichtigkeit (Betrag von Gradient mal zentrierter
  Aktivierung; Policy: Kreuzentropie gegen das Policy-Ziel, Wert: Verlust des Wert-Hauptkopfs). Auf der Pruefhaelfte
  werden die 25 / 50 / 75 % unwichtigsten Einheiten der Schicht auf ihren Mittelwert gesetzt (ohne Nachtraining) und
  gemessen: Policy-Verlust und KL zum unveraenderten Policy-Ausgang, Brier des Wert-Hauptkopfs, alles je Runde.
  Dazu die Kreuzprobe (Rangfolge der einen Rolle, Schaden der anderen) und die Ueberlappung der wichtigsten 50 %
  beider Rangfolgen je Schicht (Jaccard; bei Unabhaengigkeit 1/3).
- **Leseregel (beide Seeds muessen dieselbe Aussage tragen, sonst "nicht entschieden"; Schwellen GESETZT, nicht
  hergeleitet):**
  1. **Rolle kommt mit halber Breite aus:** bei 50 % Ablation nach eigener Rangfolge in Rumpf UND Fusion steigt der
     Policy-Verlust um hoechstens 0,005 (Einheit wie `policy_val_loss`) bzw. der Brier R3-R5 um hoechstens 0,002,
     gepaart auf der Pruefhaelfte mit Datei-Bootstrap.
  2. **Rollen nutzen getrennte Einheiten:** Jaccard der oberen Haelften hoechstens 0,25 in Rumpf UND Fusion, UND die
     Kreuzprobe schadet der jeweils anderen Rolle bei 50 % staerker als deren eigene Rangfolge.
  3. Runden werden einzeln berichtet; eine Aussage "Runde r braucht weniger" verlangt Regel 1 in dieser Runde bei
     beiden Seeds.
- **Festlegungen beim Bau (2026-12-04, VOR dem Lauf; Bericht des Subagenten, Code vom Koordinator noch nicht
  gegengelesen, nichts ausgefuehrt):** eigenes Werkzeug `tools/probes/entity_role_ablation_probe.py` statt Erweiterung
  der ersten Sonde (importiert deren Abgriffe). 4.000 Zeilen je Runde UND Haelfte (20.000 Auswahl, 20.000 Pruefung),
  Ziehungs-Seeds 20261205 / 20261206. Abgriffe `trunk.block{i}.out`, `trunk.flat`, `flat_branch.relu`,
  `fusion.relu1`, `fusion.relu2`; "Rumpf und Fusion gemeinsam" = alle Block-Ausgaenge plus Fusion 1 und 2, OHNE
  abgeflachten Ausgang und OHNE Flach-Zweig. Einheit bei Token-Schichten: der Kanal (in allen 36 Token stillgelegt).
  Policy-Verlust gepoolt wie `policy_val_loss_pooled`, nur Zeilen mit Policy-Gewicht; Wert-Rolle = Verlust des
  Hauptkopfs mit lambda 0,3, ohne die Trainings-Unterstichprobe. Stufe je Netz: "erfuellt", wenn die obere KI-Grenze
  unter der Schwelle liegt, "verfehlt", wenn die untere darueber liegt, sonst "unklar"; ueber die Seeds nur bei
  gleichem Urteil eine Aussage.
- **Grenzen (vor dem Lauf):** Mittelwert-Ablation ohne Nachtraining ueberschaetzt den Schaden gegenueber einem
  schmaler TRAINIERTEN Netz und sagt nichts ueber Spielstaerke; besteht eine Rolle Regel 1, ist das ein Hinweis fuer
  einen Groessen-Arm, kein Ersatz dafuer (Nutzer-Entscheid). Eine Wichtigkeit erster Ordnung uebersieht Einheiten,
  die nur gemeinsam tragen.
- **Lauf:** exklusiv, GPU, in einem Fenster ohne Arena: fruehestens zwischen den g2-b30-Ketten von Seed 1 und Seed 2
  (Nutzer 2026-12-04: *"wann machst du die umfangreichere sonde fuers netz?"*), sonst nach beiden; Werkzeug als Erweiterung von
  `tools/probes/entity_capacity_probe.py`, mit `laufzeit`-Block und Fortschrittszeilen. UNGEPRUEFT bis zum Bau: ob
  sich die Schichten des Entity-Netzes ohne Eingriff in `train.py` per Hook abgreifen und ueberschreiben lassen.
- **ERGEBNIS (2026-12-05, `evaluations/artifacts/entity_role_ablation_probe.json`; 4 Netze: g2-b25s1/s2 als Akteur,
  g2-b28s1/s2 als Kritiker; je Netz 20.000 Zeilen Auswahl und 20.000 Pruefung, 4.000 je Runde und Haelfte, Policy-Rolle
  14.476 bzw. 14.597 Zeilen mit Gewicht; KI 95 % per Datei-Bootstrap): KEINE Regel trifft zu.**
  - **Regel 1 (halbe Breite reicht), Policy: nicht zutreffend, weit verfehlt.** 50 % Ablation nach eigener Rangfolge
    in Rumpf und Fusion: Policy-Verlust +0,307 [0,296; 0,317] / +0,316 [0,306; 0,326] (Akteur) und +0,289 [0,279;
    0,299] / +0,299 [0,288; 0,309] (Kritiker) gegen die Schwelle 0,005, in jeder Runde verfehlt.
  - **Regel 1, Wert:** Brier R3-R5 +0,0061 [0,0021; 0,0100] / +0,0062 [0,0012; 0,0115] (Akteur: verfehlt / unklar =
    nicht entschieden) und +0,0066 [0,0040; 0,0091] / +0,0077 [0,0049; 0,0104] (Kritiker: nicht zutreffend) gegen
    die Schwelle 0,002. Der Schaden beim Wert ist klein gegen den bei der Policy, liegt aber ueber der Schwelle.
  - **Regel 2 (getrennte Einheiten): nicht zutreffend.** Jaccard der oberen Haelften im Rumpf 0,41 bis 0,71 (Bloecke
    0 und 1, alle vier Netze; Unabhaengigkeit waere 1/3), also UEBERLAPPEND; in der Fusion 0,16 bis 0,22 (erste
    Schicht) und 0,27 bis 0,34 (zweite). Die Rollen teilen sich den Rumpf und trennen sich erst in der Fusion.
  - **Nutzungskarte (Diagnose ohne Verdikt):** die Traegermenge (90 % der Wichtigkeit) umfasst fuer jeden
    Verbraucher 70 bis 88 % der Breite jeder Schicht (g2-b25s1: Rumpf-Bloecke 81 bis 88 % fuer alle acht
    Verbraucher; erste Fusionsschicht Policy 86 %, Wert 71 %, points 70 %, opp_points 70 %). Die Gegenprobe per
    Ablation bestaetigt die Karte nur vereinzelt (je Netz 1 bis 2 von 6 Schichten, g2-b28s1 keine): die Klassen der
    Karte sagen den Ablationsschaden meist nicht richtig voraus. Die Karte ist damit auf diesen Netzen als
    Zuordnung "welche Einheit gehoert wem" NICHT belastbar; belastbar ist nur die Groessenaussage, dass kein
    Verbraucher mit einem kleinen Teil der Breite auskommt.
  - **Lesung (HERLEITUNG):** kein Hinweis, dass eine Rolle mit halber Breite auskaeme; ein schmalerer Akteur-Turm ist
    aus dieser Sonde nicht zu begruenden. Der geteilte Rumpf stuetzt die Bauform von g2-b35 (eine Basis, Trennung
    erst in den Tuermen). Die Sonde sagt nichts ueber ein schmaler TRAINIERTES Netz (Grenze oben); die Breiten-Arme
    g2-b36 bis g2-b38 und g2-b11 bleiben die eigentliche Antwort fuer den Wert-Turm.
  - **Laufzeit:** 685,2 s Wanduhr, 171,3 s je Netz, CUDA, GEBREMST (daneben Training g2-b35s1_p1).

**Nutzungskarte der Breite (Erweiterung der rollenbezogenen Sonde; Nutzer 2026-12-04: *"Modifiziere die
auslastungssonde, um zu messen wofuer die breite genutzt wird. Koennen wir in Zukunft sicher brauchen"*; registriert
VOR dem Bau und VOR dem Lauf, DIAGNOSE OHNE VERDIKT, die Leseregel der rollenbezogenen Sonde bleibt unveraendert):**
- **Frage:** welcher Anteil der Einheiten je Schicht traegt welchen Verbraucher, und in welcher Runde und Phase?
  Die rollenbezogene Sonde beantwortet nur "halbe Breite?" und "getrennt?" fuer Policy und Wert; die Karte soll fuer
  jedes Entity-Netz (gemeinsam und Tuerme, g2-b35 ff.) wiederverwendbar sagen, WOFUER die Breite steht.
  Nutzniesser: die Breiten-Arme g2-b36 bis g2-b38 (`PREREG_entity_shared_base_towers.md` par.5b) und jede spaetere
  Groessenfrage.
- **Verbraucher:** Policy, Wert-Hauptkopf, `points`, `opp_points` (falls vorhanden), Rundenbloecke (falls vorhanden,
  je Block die Zeilen seiner Runde). Wichtigkeit je Einheit und Verbraucher wie in der rollenbezogenen Sonde
  (|Gradient mal zentrierte Aktivierung| auf der Auswahlhaelfte), zusaetzlich aufgeteilt je Runde R1-R5 und, soweit
  die Daten die Phase tragen, je Phase (Drafting, Tiling).
- **Groessen je Schicht (Schwellen GESETZT, nicht hergeleitet):** (a) Traegermenge je Verbraucher = kleinste Menge von
  Einheiten, die 90 % seiner Wichtigkeit in der Schicht traegt, als Anteil der Breite; dazu die effektive
  Einheitenzahl (Teilnahmequote des Wichtigkeitsvektors). (b) Klassen je Einheit nach Zugehoerigkeit zu den
  Traegermengen: von keinem getragen, genau ein Verbraucher (je Verbraucher), mehrere (je Kombination); Anteil der
  Breite je Klasse. (c) Ueberlappung je Verbraucherpaar (Jaccard der Traegermengen, Rangkorrelation). (d) Je
  Verbraucher die Traegermenge je Runde und Phase, Jaccard zwischen den Runden, Anteil der Einheiten, die nur in
  einer Runde tragen.
- **Gegenprobe auf der Pruefhaelfte:** jede Klasse aus (b) mit mindestens 2 % der Breite wird per Mittelwert
  stillgelegt und der Schaden je Verbraucher gemessen (gepaart, Datei-Bootstrap wie in der rollenbezogenen Sonde).
  Die Karte gilt fuer eine Schicht als bestaetigt, wenn das Stilllegen der Klasse "nur Verbraucher X" X staerker
  schadet als jedem anderen Verbraucher (in seiner eigenen Einheit, relativ zum Schaden bei Stilllegen der ganzen
  Traegermenge); sonst steht im Artefakt "Karte nicht bestaetigt", und die Anteile werden nicht zitiert.
- **Grenzen (vor dem Lauf):** wie bei der rollenbezogenen Sonde (erste Ordnung, kein Nachtraining, keine Aussage
  ueber Spielstaerke). Die 90-%-Schwelle bestimmt die Anteile mit; verglichen wird dieselbe Schicht zwischen Netzen,
  Runden und Verbrauchern, nicht der absolute Anteil. Beim Tuerme-Netz liest der Wert die Basis abgeklemmt: ein
  Gradient des Werts in die Basis existiert im Training nicht, die Karte misst dort, was der Wert-Turm LIEST, nicht
  was er formt.
- **Bau und Lauf:** in `tools/probes/entity_role_ablation_probe.py` (dort liegt die Gradienten-Maschinerie), Lauf im
  selben Fenster wie die rollenbezogene Sonde. BAU GESCHRIEBEN 2026-12-04, NICHTS AUSGEFUEHRT (weder Sonde noch
  Tests; Bericht des Subagenten, vom Koordinator gegengelesen sind nur `compute_grouped_importance` und
  `carrier_set`). Karte unter dem Artefakt-Schluessel `usage_map`, abschaltbar mit `--no-usage-map`; die Ausgaben
  der Regeln 1-3 bleiben laut Bericht unveraendert (ungeprueft bis zum Testlauf).
- **Festlegungen beim Bau (VOR dem Lauf):**
  1. **Phase** aus dem Sicht-One-Hot P.7 des Flachvektors (Spalten 758-763, Indextabelle aus
     `tools/probes/value_residual_report.py`): Drafting, Tiling, sonstige. Fehlt das Bit oder ist es nicht eindeutig,
     meldet die Sonde "nicht verfuegbar" und teilt nicht auf. UNGEPRUEFT, ob der Tessa-Val-Cache P.7 traegt. Die
     Policy hat im Tiling keine Zeilen mit Gewicht, dort gibt es keine Traegermenge.
  2. **Verluste:** `points` und `opp_points` wie im Training (`train.py`, HL-Gauss-Kreuzentropie bzw. Quadratfehler,
     Gewichte wie dort), Rundenbloecke mit der zerlegten Kreuzentropie auf den Zeilen ihrer Runde; ohne die
     Trainings-Unterstichprobe.
  3. **Rundenbloecke:** das Netz rechnet sie auf abgeklemmten Features, ihre Wichtigkeit vor dem Lesepunkt waere
     sonst null. Die Sonde rechnet sie auf dem abgegriffenen Lesepunkt neu (Fusion, beim Tuerme-Netz Wert-Fusion),
     prueft die Gleichheit mit dem Netzausgang und bricht sonst ab. Auch hier misst die Karte, was die Bloecke LESEN.
  4. **Traegermenge:** absteigend, Gleichstand nach Index; genau 90 % zaehlt als erreicht; Summe 0 heisst keine
     Traegermenge. Keine Mindestzeilenzahl je Runde oder Phase.
  5. **Gegenprobe:** stillgelegt werden jede Klasse ab 2 % der Breite (auch "von keinem getragen") und je Verbraucher
     seine ganze Traegermenge (Nenner des relativen Schadens). Das Urteil vergleicht PUNKTSCHAETZER, nicht KI-Grenzen;
     ohne Klasse "nur X" ab 2 % oder bei nicht positivem Nenner lautet es "Karte nicht bestaetigt".
  6. **Tuerme-Netz:** additiver Schalter `detach_value_base` (Standard an, kein Puffer, nicht im Checkpoint) in
     `engine/py/entity_towers_net.py`; die Sonde schaltet ihn nur fuer die Wichtigkeit der Karte aus. Im Rollenteil
     bleibt die Wert-Wichtigkeit in der Basis null; die Wert-Fusion erscheint dort als Einzelschicht. Ein Lauf auf
     einem Tuerme-Netz braucht `--checkpoints`, `--net-roles` und `--net-seeds` (Standard sind g2-b25 / g2-b28).
  7. Karte ueber alle Ablationsschichten, auch den abgeflachten Rumpf-Ausgang und den Flach-Zweig. Im Artefakt stehen
     die Gesamt-Wichtigkeitsvektoren und die Indizes der Traegermengen, je Runde und Phase nur die Anteile.

**Abhaengigkeiten, die die Reihenfolge festlegen (HERLEITUNG):** g2-b14 aendert den Cache, g2-b13 nur das Netz (Weg B); faellt einer
positiv aus, laufen spaetere Arme auf dem neuen Cache, also zuerst. g2-b10 braucht den Checkpoint von
g2-b01. Die Fenster-Arme g2-b02 bis g2-b07 sind voneinander unabhaengig.

**Paket fuer die zweite Maschine (Nutzer 2026-12-03: *"passt b14 auch in das paket?"*, *"da es sowieso einen cache
neubau gibt koennen wir b13 evtl dazunehmen?"*, *"dann hat die zweite maschine ein schoenes paket"*):** g2-b13, g2-b14
und S1 (g2-b16) teilen sich EINEN Bau- und Pruefdurchgang (ein Wheel, eine Lib-Suite, eine Anker-Invarianz,
Paritaets-Fixture), laufen aber als getrennte Arme mit je eigenem Paar (eigener Cache fuer b14 und S1, b13 auf dem
Cache von g2-b01); S2/S3 (g2-b23/b24) folgen dort
als Kette. Reihenfolge auf der zweiten Maschine: b13 und b14 auf NUM_ACTIONS 415 (Cache und Training), erst danach der
Python-Teil von S1 (NUM_ACTIONS 451) und der S1-Cache; so aendert jeder Arm gegen g2-b01 genau eine Sache. Hier gebaut
wird erst nach dem Ende der Dosis-Kette (laufende Trainings importieren die Python-Module frisch).
- Stand g2-b14: Rust- und Python-Teil gebaut (Stammdatei, "Bau Ast C"); Teilfenster und Zwilling siehe unten.
- **Bau- und Pruefdurchgang (2026-12-03, Stand Commit c6275b1f plus Warmstart-Fix):** Lib-Suite 976 gruen, 0 rot,
  28 ignoriert; `cargo test --release --no-run` gruen; Wheel gebaut und installiert. Ein Lauf der Lib-Suite unter
  Nebenlast (Feldpruefung ueber 2.000 Pickles parallel) war in `self_play::opponent_net_tests::role_swap_gives_the_same_game`
  rot (Seed 21) und allein wie im lastfreien Gesamtlauf gruen: Lastabhaengigkeit, kein Befund der Aenderungen.
  **Anker-Invarianz** gegen `hv4_anchor` in beiden Modi GRUEN, 1.763 Schritte Feld fuer Feld
  (`anchor_v2_drift_live_wheel_20261203.json`, `anchor_v2_conservation_20261203.json`); neu sind nur additive
  Record-Felder. **Paritaet eines 920er-Netzes** (Testnetz: A1-Netz g2-b01s1 mit verbreiterter erster Schicht und
  zufaelligen Chip-Gewichten, n = 600 Zustaende aus `selfplay_g1-b58-policy_*`): nativ gegen PyTorch max. 3,8e-5,
  bestanden (`entity_native_margin_parity_chiptest920.json`); Kurz-Arena desselben Netzes in der nativen Suche
  (4 Partien, 20 Sims) vollstaendig. Die Paritaets-Fixture der Engine ist Teil der Lib-Suite. S1 ruht im Wheel
  hinter dem Tor "Policy-Breite >= 451"; sein Python-Teil folgt nach den Trainings von b13, b14 und b29.
- **Warmstart-Fund (2026-12-03, behoben):** `train.py` haengte bei verbreitertem Eingang die Nullspalten HINTEN an.
  g1-b58 hat 890 = 888 + Buchungs-Block, g2-b14 920 = 888 + 30 Chip-Werte + Buchungs-Block; die Buchungs-Gewichte
  waeren auf die ersten zwei Chip-Werte gefallen und die Buchung haette Null bekommen. Jetzt
  `train.widen_flat_input_weight`: die neuen Spalten kommen vor den Buchungs-Block (Test
  `tools/tests/test_widen_flat_input_weight.py`, gleiche Ausgabe vor und nach dem Verbreitern).
- **Anweisung fuer die zweite Maschine:** `tools/chains/entity_g2_package_remote.md` mit den Ketten
  `entity_g2_b13_followup.ps1` und `entity_g2_b14_followup.ps1`.
- **g2-b13 und die Auswahlregel (Nutzer 2026-12-03 *"Ja, anpassen"*):** A1-Stand nach der Regel wie registriert
  (Tessa-Val-Satz, Bezugspunkt g2-b01sN an seiner Brier-besten Epoche, s1 Epoche 2, s2 Epoche 1). b13 hat keine
  Arena; "nichts gewonnen" bricht die Kette deshalb nicht ab, nur "keine Epoche besteht" (berichtet).

**g2-b14 auf dem Teilfenster (Nutzer 2026-12-03: "Teilfenster + Kontrolle"; registriert VOR jedem Lauf):** Die
Chip-Felder (`hidden_bonus_chip_kinds`, `spent_bonus_chips`) tragen erst Records ab 3d3e0fcf. Im g2-Fenster fehlen sie
in 600 Dateien (Tessa-Sockel `v35-b16-policy-s400-k12` 200, v34-b01-Schwarm 400; Stichprobe je Klasse), im
Tessa-Val-Satz in allen geprueften 75 von 150 Dateien; der Record-Export bricht dort bewusst ab.
- **Teilfenster:** `data/window_entity_g2_chipmem.txt`, 2.000 Dateien = g2-Fenster ohne diese drei Klassen, gebaut mit
  `tools/build_window_entity_g2_chipmem.py`; Feldpruefung jeder Datei: alle 2.000 tragen das Feld. Val-Split
  val_frac 0,02 = dieselben 40 Dateien wie g2-b01 (nachgerechnet).
- **Paar:** g2-b14 (Klasse `chipmem`, Knopf an, Eingang 920) gegen den Zwilling **g2-b29** (Klasse `twin`, Knopf aus),
  Rezept `models/entity_g2_b14.recipe.json` (sonst wie g2-b01: Traeger-Maske, Warmstart g1-b58, 8 Epochen), je
  2 Seeds. Das Paar aendert genau den Eingang; gegen g2-b01 waere zusaetzlich das Fenster anders.
- **Abnahme:** Val und A1 auf den 40 g2-Val-Dateien (Pruefhaelfte = 20 Dateien, duenn). **Epochen nach der
  Auswahlregel des Arena-Stands** (Absatz oben; fuer b13/b14 uebernommen, Nutzer 2026-12-03 *"Ja, anpassen"*):
  g2-b29 ist Bezugspunkt und geht mit seiner Brier-besten Epoche; g2-b14 waehlt per `tools/select_arena_epoch.py`.
  Zwei Abweichungen von der Regel, beide erzwungen: der Wert wird auf den 40 g2-Val-Dateien gepaart statt auf dem
  Tessa-Val-Satz (der traegt die Chip-Felder nicht), und Kandidat (920) und Bezugspunkt (890) werden je in ihrer
  Umgebung ausgewertet. Besteht keine Epoche, faellt g2-b14 heraus (berichtet); "nichts gewonnen" heisst A1 und
  Offline ja, Arena nein. Die Lesart "Uebernahme steht fest" (par.4m) gilt fuer b14 damit nur, wenn die Regel einen
  Arena-Stand liefert (HERLEITUNG: die neuere, vom Nutzer fuer b14 uebernommene Regel geht vor). Grenze: bei 40
  Dateien sind die KIs breit; ihre Breite steht im Artefakt `arena_epoch_g2-b14sN.json` und wird nach Punkt 7 der
  Regel von Hand gelesen (das Werkzeug prueft nur die Seite des KI). Offline: Brier und U-Brier je Runde, Policy-Val, gepaart b29 gegen b14 mit Datei-Bootstrap
  (`dose_curve_pairs.py` ueber zwei Artefakte, je Arm in seiner Umgebung ausgewertet). Arena nach Stammdatei
  par.4m: gespiegelt, A = g2-b29sN, B = g2-b14sN, 400 Sims, Blockgroesse 5, **feste 200 Paare ohne SPRT-Stopp**
  (`--fixed-length`, SPRT nur mitgeschrieben; Nutzer 2026-12-03 *"ja feste 200"*, Leitwert `docs/working_rules.md`:
  Vergleich zweier Arme derselben Generation), Seed 20261401 + 10 x Seed, sechs Kennzahlen, dazu Chip-Komplettierungen und ungenutzte Chips am Ende. Lesart wie
  par.4m (Uebernahme steht fest; nur "signifikant schlechter" geht als Befund an den Nutzer).
- Stand g2-b13: gelaufen, Ergebnis unten ("ERGEBNIS Paket"). **Bauform ENTSCHIEDEN: Skalierung im Netz-Graphen** (Nutzer 2026-12-03: *"Ja, Weg B"*). Anlass:
  die Kanaele 77/78 liegen im Cache roh als uint8 (`corpus_dataset.py:223-247` `_pack_planes`, geprueft), Werte wie 1/6
  sind dort nicht speicherbar. Das Netz teilt deshalb selbst am Anfang des `forward` (Buchung x 100/12, Kanal 77 /6,
  Kanal 78 /3); Merkmalsbau und Caches bleiben unveraendert, **g2-b13 trainiert auf dem Cache von g2-b01** und aendert
  gegen g2-b01 nur das Netz. Kennung `mosaic.input_rescale` in den ONNX-`metadata_props`; gebraucht nur vom nativen
  Rust-Pfad, der das Netz selbst nachrechnet (`entity_infer.rs`). m_now liest weiter die rohen Buchungswerte mit /100.

**ERGEBNIS Paket der zweiten Maschine: g2-b13, g2-b14 mit Zwilling g2-b29 (registriert 2026-12-07).** Gerechnet auf der
zweiten Maschine (2026-12-04 bis 2026-12-07), Bericht `tools/chains/entity_g2_package_report.md` (Agenten-Befund; die
Zahlen unten sind vom Koordinator am Artefakt nachgelesen bzw. nachgerechnet, der Rest des Berichts nicht).
- **g2-b13 (Eingangsskalierung, Weg B) gegen g2-b01: offline NEUTRAL.** Artefakte
  `evaluations/artifacts/b13s{1,2}_vs_b01_pairs_all.json`; n 150 Tessa-Val-Dateien, Datei-Bootstrap mit 1.000
  Ziehungen, diff = Referenz minus Kandidat (positiv = g2-b13 besser), Einheit Kreuzentropie je Policy-Zeile bzw.
  Brier je Zustand:

  | Seed | Policy-Val | Brier R5 | Brier R1-4 |
  | --- | --- | --- | --- |
  | 1 | +0,0000 [-0,0004; +0,0003] n.s. | -0,0002 [-0,0007; +0,0003] n.s. | -0,0002, n.s. |
  | 2 | +0,0125 [+0,0109; +0,0143] signifikant | +0,0030 [+0,0012; +0,0046] signifikant | -0,0001, n.s. |

  Seed 1 vergleicht Epoche 2 gegen Epoche 2 und zeigt null. Seed 2 vergleicht laut Bericht g2-b13 Epoche 3 gegen
  g2-b01 Epoche 1 (Epochenangabe nicht am Artefakt nachgelesen); der Vorsprung dort kann am spaeteren Stand liegen.
  Eine Arena hat g2-b13 nicht (offline entscheidbar, par.5b). Antwort auf die registrierte Frage "schaden schlecht
  skalierte Eingaenge?": nicht messbar.
- **ENTSCHIEDEN (Nutzer 2026-12-07, auf den Vorschlag "neutral, fuer g3 vorgemerkt, in g2 nicht uebernommen": *"ja
  trag es so ein"*, dazu *"ich wuerd es auch gleich in g3 prereg PREREG_entity_g3_window uebernehmen"*):** in g2
  aendert sich nichts (g2-b28 bleibt Bezug, alle laufenden Aeste sitzen auf unskalierten Eingaengen); fuer g3 ist die
  Skalierung Standard (`PREREG_entity_g3_window.md` par.8).
- **Warmstart unskaliert -> skaliert: GEPRUEFT, erlaubt.** `train.py:1757-1776` (`input_rescale_load_error`): none ->
  v1 laedt, nur der Marker-Buffer kommt neu, die Gewichte bleiben; v1 -> none bricht ab. Genau so ist g2-b13
  entstanden (`cli_args` beider Manifeste `models/manifest_train_g2-b13s{1,2}_p_*.json`: `load` g1-b58,
  `input_rescale_v1` true; g2-b01 mit demselben `load` ohne Flag). Der neutrale Befund schliesst die Umstellung beim
  Warmstart also schon ein. `--resume` geht nur in derselben Fassung (`train.py:1779-1794`). UNGEPRUEFT: ob das
  Tuerme-Netz das Flag durchreicht (`entity_towers_net.py:397` ruft `rescale_inputs`, der Konstruktor ist nicht
  nachgelesen).
- **g2-b14 (Chip-Gedaechtnis) gegen den Zwilling g2-b29: VERLIERT in der Arena.** Artefakte
  `paired_g2-b29s{1,2}_vs_g2-b14s{1,2}_s202614{11,21}.json`, A = g2-b29, B = g2-b14, 200 Paare je Seed, @400. Siege A:B
  232:168 (Seed 1) und 204:196 (Seed 2). Margin je Partie A minus B, nachgerechnet auf Block-Ebene (40 Bloecke zu 5
  Paaren je Seed): Seed 1 +2,43 (SE 1,07, z 2,27), Seed 2 +1,72 (SE 1,17, z 1,47), gepoolt +2,07 (SE 0,79, z 2,63,
  80 Bloecke); Punkte A : B 57,34 : 54,91 und 55,31 : 53,60. Offline uneinheitlich (Bericht Abschnitt 4, nicht
  nachgelesen). Die sechs Standard-Kennzahlen stehen im Bericht Abschnitt 5b (nicht nachgelesen). Laufzeit Arena
  3.733,4 s (Seed 1, zwei Segmente, GEBREMST) und 2.320,2 s (Seed 2), 14 Threads, zweite Maschine (Angabe des Berichts).
- **g2-b14 wird in g3 als eigener Ast wiederholt (Nutzer 2026-12-07 laut Bericht Abschnitt 7, vom Koordinator nicht
  selbst gehoert):** auf Daten des Erzeugers g1-b58 (Lehrer ohne Chip-Block) ist die Frage "hilft das Gedaechtnis"
  nicht beantwortbar.
- **Nicht uebernommen:** `models/entity_g2_b13.recipe.json` und `models/entity_g2_b14.recipe.json` der zweiten Maschine
  sind nicht bytegleich mit hier (Angabe der Verbindungssitzung; ob nur Zeilenenden, ungeprueft).

## par.5c Netz-Audit vor dem Training von g2-b01: AUSGELAGERT

Datei `PREREG_entity_g2_net_audit.md` (par.5c unveraendert nummeriert, dazu die Abnahme-Regel Zelle R5 x Ego 10+ aus
par.9 als par.9a). Verdikt: kein Defekt in Eingaengen, Zielen oder Kodierer, kein Korrektur-Umbau vor g2-b01 noetig.

## par.6 Validierung

- **Fester externer Val-Satz** fuer den Vergleich ueber Generationen: die 150 Tessa-Val-Dateien des
  g1-Fensters (`data/window_entity_g1_k12_val.txt`), Brier je Runde gegen den reinen Ausgang
  (`tools/checkpoint_val_eval.py`, Block `round_brier`). Bleibt in allen Generationen gleich.
- **Val-Split der neuen Partien** (nach Partien getrennt) fuer die Epochenwahl.
- Zusaetzlich die Trennung "Datenmangel gegen Verteilungsverschiebung" aus Haupt-Prereg par.6b
  (zurueckgehaltene v34-b01-Dateien).

## par.7 Record-Felder VOR der Erzeugung (Projektlehre: ein Feld, das erst nach dem Start ins Wheel kommt, fehlt der ganzen Generation)

- **Zweiter Wurzelwert P(Sieg)**, falls die Suche mit V2 = E[u] spielt (Haupt-Prereg par.4j: dann ist
  `root_q` keine Siegwahrscheinlichkeit).
- **Tiling-Records fuer Netz-Tiling S1-S3** (Haupt-Prereg par.4i): heute traegt die Tiling-ID kein
  `space_index` und der Record nennt nur die Chip-Reihe, nicht die verbrauchten Chips; damit g2
  schon Lernmaterial fuer S1 liefert, muessen Zelle (Reihe, Slot, Feld) und Chip-Allokation (nach
  Farbsignatur) additiv in den Record.
- **F3, schwebende Wahl an Zwischenknoten** (Haupt-Prereg, K5-Befund F3; ENTSCHIEDEN, Nutzer 2026-12-01: *"ja, F3 vor g2 einbauen"*): Zustandsfelder der offenen Teilstufe (Platte und Slot vor der Rotation, offene Rueckgabe-Menge, offene Mondsteine samt bisheriger Reihenfolge) additiv in den Record, ohne Leck verdeckter Information; die neue Eingabebreite (Block aus `pending_stage.rs`) ist eine spaetere Netz-Aenderung.
- **Zaehler der Sims je Knotenart** im Self-Play-Einstieg (heute nur in der Arena verdrahtet,
  Haupt-Prereg par.10.20).
- Pruefung vor dem Start: je Feld einen Record des Probelaufs oeffnen und das Feld suchen.
- Teil e (Nutzer 2026-12-01: *"die ausgegebenen chips sollten nicht aus der hand verschwinden"*):
  ausgegebene Chips je Spieler als Gedaechtnis und die noch verdeckten Chips je Art.

**GEBAUT (2026-12-01, Commits `735639bd` Strafleisten-Feld, `3d3e0fcf` Record-Felder; Eintrag
Haupt-Prereg par.10.23):** additive Felder `tiling_choice` (Waehler s0/solver, S0-Zaehler,
verbrauchte Chips mit Farbsignatur und Art; die volle Zielzelle mit `space_index` stand schon in
`policy[0].action`), `root_win_p` (Besuchsmittel der unkorrigierten Blatt-P(Sieg), Umstellpunkt fuer
V2 `net_mcts.rs` `leaf_win_prob`), `search_sims` (Knotenart, Budget, gelaufen), im Zustand
`pending_stage` (F3) und `hidden_bonus_chip_kinds`, je Spieler `spent_bonus_chips`. Probelauf 20
Partien g1 mit Linien-Spec (`data/g2_fields_probe_20261201/`): Zugverlauf und alle Bestandsfelder
bytegleich zum vorigen Wheel, jedes Feld belegt (4.112 Records, Chip-Bilanz 20 in jedem Record).
Netzeingang und NUM_ACTIONS unveraendert.

## par.7b Dosispruefung: reichen die Partien? AUSGELAGERT

Datei `PREREG_entity_g2_dose_curve.md` (Plan, Ausfuehrung 2026-12-03 mit den Dosis-Armen g2-b19 bis g2-b22, Leseregel
"Maske faellt", Gegenprobe, ERGEBNIS; Absatznummer unveraendert). Verdikt: die Policy ist nicht satt und
datenhungrig, die Leseregel "Maske faellt" ist erfuellt; der Wert ist offen, die Stufe 4.000 ist nicht ausgeloest
(Nutzer-Entscheid bei Bedarf).

## par.7c Sims und Partien je Klasse (Nutzer 2026-12-01: *"fuer mich stellen sich immer zwei fragen: welche sim anzahl und wieviel partien"*, dann *"nimm das so ins g2-fenster auf"*)

Beide haengen ueber die Rechenzeit zusammen (Kosten rund Partien x Sims). Aufteilung nach Kopf
(HERLEITUNG, gestuetzt auf die Projektlehren in par.2): die Policy braucht Sims (ihr Ziel ist die
Suchverteilung), aber wenige Partien; der Wert braucht Partien (sein Ziel ist der Ausgang bzw. die
Rest-Margin), aber kaum Sims.

| Klasse | Sims | Partien |
| --- | --- | --- |
| Policy-Sockel | Hauptentscheid aus Haupt-Prereg par.6b (kleinste Zahl, bei der die Suche in R1-R4 klar vor dem Netz liegt) | bis die Policy-Kurve der Dosispruefung (`PREREG_entity_g2_dose_curve.md` par.7b) satt ist |
| Wert-Schwarm | so wenig wie moeglich, solange die Partien sinnvoll gespielt sind (par.7d) | bis die Brier-Kurve der Dosispruefung satt ist |

## par.7d Werden die Schwarm-Partien sinnvoll gespielt? (Nutzer 2026-12-01: *"wie ueberpruefst ob die partien sinnvoll gespielt werden?"*)

Das Risiko ist nicht nur Rauschen: der Wertkopf lernt den erwarteten Ausgang UNTER DER POLITIK, die
die Partie zu Ende spielt. Spielt der Schwarm schwaecher als der Erzeuger, lernt der Kopf den Wert
einer Stellung fuer einen schwaecheren Spieler (verzerrtes Ziel). Pruefung je Kandidaten-Sims-Zahl
des Schwarms, vor der Massen-Erzeugung:
1. **Staerkeabstand:** kleine gepaarte Arena Schwarm-Einstellung gegen Erzeuger-Einstellung (gleiches
   Netz), z.B. 100 Partien, Margin je Partie auf Block-Ebene. Schwelle vor dem Lauf festlegen
   (Vorschlag: Margin-Abstand hoechstens rund 3 Punkte je Partie, Groessenordnung von Ast R).
2. **Zugqualitaet:** eine Stichprobe von rund 500 Schwarm-Entscheiden mit der Erzeuger-Suche neu
   suchen: Anteil der Schwarm-Zuege, die dort unter den Top-3 liegen, und Wertverlust (Q des
   gewaehlten Kinds minus Q des besten) in Siegwahrscheinlichkeit; je Runde und Knotenart.
3. **Stellungsverteilung:** die sechs Standard-Kennzahlen, Partielaenge, Haeufigkeit der Knotenarten
   je Runde des Schwarms gegen die Policy-Klasse; grosse Abweichungen heissen, der Schwarm erzeugt
   Stellungen, die der Erzeuger nie erreicht.
4. **Wirkung auf den Wert:** im Rahmen der Dosispruefung (`PREREG_entity_g2_dose_curve.md` par.7b) ein Training mit gegen ohne
   Schwarm, gemessen auf dem Val-Split der POLICY-Klasse und dem festen Tessa-Val-Satz: hilft der
   Schwarm dort nicht oder schadet, ist er zu schwach oder zu verschoben.
Gewaehlt wird die kleinste Schwarm-Sims-Zahl, die 1 und 2 besteht; 3 und 4 entscheiden, ob der
Schwarm ueberhaupt ins Fenster kommt.

**Abgrenzung zu Weg C und Ausfluegen:** beide verschieben die Stellungsverteilung ABSICHTLICH (ein
oder wenige Zuege abseits der eigenen Politik, danach spielt der Erzeuger-Einstellung weiter); das
ist gewollte Abdeckung, kein Fehler. Punkt 3 wird deshalb getrennt gelesen: (a) Stellungen VOR dem
Abzweig gegen die Policy-Klasse (muessen gleich verteilt sein), (b) Stellungen NACH dem Abzweig nur
als Bericht. Die Punkte 1 und 2 pruefen die Spielweise NACH dem Abzweig, denn deren Staerke bestimmt
das Wertziel. Laenge des Ausflugs und Abzweigpunkt wie in v35 (Weg B,
`PREREG_targeted_branching.md` par.7); ob die dortigen Einstellungen fuer das Entity-Netz passen, ist
ungeprueft.

**Ein Ast-Wechsel je Generation (Stammdatei par.9b R3, ENTSCHIEDEN 2026-12-01):** g2 bekommt Ast M, falls M3 besteht; dann wird S1 NICHT mit dem g2-Training trainiert, sondern mit g3 (die Tiling-Record-Felder aus par.7 werden trotzdem vor g2 gebaut, damit g2 das Lernmaterial liefert). Besteht Ast M nicht, bekommt g2 S1. **Geaendert 2026-12-02 (Nutzer: Mittelweg fuer S1):** Ast M hat bestanden;
S1 wird trotzdem parallel zum g2-Training auf den g2-Records trainiert und darf das g2-Netz nach bestandenen
Abnahmen (Treffer gegen S0, gespiegelte Arena "nicht deutlich schlechter") begleiten (Stammdatei par.9b, R3).

## par.8 Offene Nutzer-Entscheide

1. ~~DAgger-Korpus ins g2-Fenster (als Policy-Traeger) oder nicht.~~ ENTSCHIEDEN (Nutzer 2026-12-02: *"er bleibt
   draussen"*): die 2.000 DAgger-Partien (`selfplay_g1k-dagger-tessa400_*`, 200 Dateien) kommen NICHT ins g2-Fenster.
2. ~~Altbestand vollstaendig oder sofort teilweise (z.B. nur Tessa-Korpus plus ein Teil v34-b01).~~
   ENTSCHIEDEN (Nutzer 2026-12-02: *"dann musst halt vom speicher her auslagern. das darf nicht unser
   bottleneck sein wenn es dem value head hilft."*): der Arbeitsspeicher entscheidet NICHT ueber die
   Fenstergroesse. Was dem Wertkopf hilft, bestimmen die Dosispruefung (`PREREG_entity_g2_dose_curve.md` par.7b) und das A/B "mit gegen
   ohne aelteste Aera"; reicht der Speicher dafuer nicht, wird der Ladepfad ausgelagert (Bau, Haupt-Prereg
   par.6c). Damit entfaellt die RAM-Grenze in par.4 als Begrenzung des Schwarms. Gemessen (2026-12-02,
   h5py, Summe der Datensatzgroessen): das g1-Fenster `data/.cache_d4872bcafb95.h5` belegt entpackt
   11,49 GB fuer 3.609.480 Zustaende (3,2 KB je Zustand), davon `states` 6,41 GB (888 x float16) und
   `policies` 3,00 GB (415 x float16, dicht, auch fuer Zeilen ohne Policy-Ziel); Rechner 31,9 GB.
   Der tatsaechliche Spitzenbedarf von train.py ist NICHT gemessen.
   Duenne Policy-Ziele seit 2026-12-02 gebaut (Haupt-Prereg par.6c): `policies` belegt im RAM 0,07 statt 3,00 GB.
3. ~~Mengen der Policy-Klasse und des Schwarms (nach par.6b).~~ ENTSCHIEDEN 2026-12-02, siehe par.4 (26.000 Partien).
4. ~~Ob g2 schon mit Netz-Tiling-Records erzeugt wird.~~ ENTSCHIEDEN (Nutzer 2026-12-01: *"ja,
   felder vor der g2-erzeugung bauen"*): die Tiling-Felder aus par.7 (volle Zelle mit
   `space_index`, verbrauchte Chips nach Farbsignatur, Marker fuer S0-Entscheide) werden vor der
   Erzeugung gebaut und im Probelauf nachgeprueft. g2 spielt das Tiling mit S0 (Linien-Spec), S0 ist
   damit der Lehrer fuer S1 (Haupt-Prereg par.4i), nicht mehr der Loeser. S1 wird mit dem
   g2-Training trainiert (Erweiterung auf rund 467 Aktionen faellt mit den neuen Caches zusammen);
   S2/S3 danach, S4 frueestens eine Generation spaeter und getrennt gemessen.
5. ~~Ob die Eroeffnungs-Wuerfel-Klasse wieder mit hinein soll.~~ ENTSCHIEDEN (Nutzer 2026-12-01:
   *"ja, wuerfelklasse wieder mit rein. die bringt keine echte staerke, soll aber das netz
   vorbereiten dass die erste kuppelplatte halt nicht immer an einer position liegt"*): Klasse
   `policy-dice-v2-r1` wie in `models/v35_b02.recipe.json` (Wuerfel nur Runde 1, Platzwahl eps 0,02,
   Platte aus dem Prior mit T 2, Platzsuche @600; Linien-Spec statt Tessa-Spec), Wertmaske der
   Wuerfelphase im Training (`MOSAIC_MASK_DICE_PHASE_VALUE`, steht schon im g1-Rezept). Zweck
   Abdeckung, nicht Staerke; deshalb kein eigenes Tor, nur Bericht der sechs Kennzahlen.
   **Zweck praezisiert (Nutzer 2026-12-02):** *"das netz kann sie von mir aus immer gerne auf die selbe position legen.
   aber es soll auch darauf reagieren koennen wenn es sein gegner nicht tut"*. Gemeint ist also die REAKTION der normal
   spielenden Seite auf eine ungewohnte Eroeffnung des Gegners (im v35-Vorlauf: KL der G-Seite +16 %, signifikant;
   neue Stellungen nicht eindeutig, `PREREG_asymmetric_selfplay.md` par.5d3a/b). Aufteilung im Rezept 2.000 policy /
   2.000 Wuerfel (ENTSCHIEDEN, Nutzer 2026-12-02: *"ja, 2000/2000 passt"*); der Effekt wird im g2-Training gemessen (Wiedervorlage Stammdatei par.6c).
6. **Weg C im Sockel, value-deviate und value-excursion: tragen sie?** AUSGELAGERT am 2026-12-03 (Nutzer: *"splitte
   die weg c und excursion frage evtl. in eine eigene prereg"*) nach
   `PREREG_entity_deviation_excursion_benefit.md`: dort Lage, die Messung der Nebenwirkung (abweichende Seite -3,84
   Punkte je Partie, n 774), der Entscheid zu den Vergleichsklassen ohne Weg C (2 x 2.000 Partien, Rezept
   `models/entity_g2_generation_no_deviate.recipe.json`) und die geplanten Fenstervergleiche. Nichts davon ist fuer
   das Fenster entschieden; die Erzeugung laeuft mit dem Bestand aus par.4.

## par.9 Entscheidungsmetrik der Generation

Wie Haupt-Prereg par.7: Tor gegen den Erzeuger @400 (gepaart, Blockgroesse 5, SPRT), Fortschrittsmarke
gegen die ehrliche Live-Tessa mit ihrer eigenen Spec; dazu Brier je Runde auf dem festen Val-Satz und
die sechs Standard-Kennzahlen.

**Zweite Leseregel: Fortschritt ist eine eigene Aussage (Nutzer 2026-12-03: *"sollte der kandidat nicht staerker
sein?"*, dann *"trag es so in die working rules und die leseregel ein"*).** Regel und Leitwert zum Fruehstopp:
`docs/working_rules.md`, Abschnitt "Fruehstopp oder feste Laenge in der Arena".
- **Tor (unveraendert):** Schutz gegen Rueckschritt. Gespiegelt, Referenz Seite A, der SPRT prueft "Referenz deutlich
  besser"; bestanden bei H0 oder am Deckel, also *nicht unterlegen*. Fruehstopp erlaubt. Ein Kandidat ohne Gewinn
  besteht es (g2-b25: gepoolt -0,02).
- **Fortschritt (neu):** die Generation bzw. der Arm gilt als Fortschritt gegen den Erzeuger, wenn bei FESTER Laenge
  (200 Paare je Seed, `--fixed-length`, sonst Bauform des Tors) die untere Grenze des 95-%-KI der gepoolten Margin
  Kandidat minus Erzeuger (Block-Ebene, beide Seeds) ueber 0 liegt. Liegt das KI ganz unter 0, ist es ein Rueckschritt;
  sonst "kein Fortschritt nachgewiesen".
- **Erzeugerwahl fuer g3:** bestehen mehrere Arme das Tor, entscheidet der direkte Arm-Vergleich bei fester Laenge
  (wie g2-b25 und g2-b28 gegen g2-b01), nicht das Tor.
- **Folge fuer die schon registrierten Tore (gelesen im Abschnitt "Stand beider Seeds" unten und par.5b):** g2-b01
  gepoolt +2,16 [+0,39; +3,91] stammt aus zwei FRUEHGESTOPPTEN Laeufen (H0 nach 105 und nach 35 Paaren, 28 Bloecke).
  Der Stopp fiel zugunsten des Kandidaten, die Margin ist in diese Richtung verzerrt: nach der neuen Regel ein
  HINWEIS auf Fortschritt, kein Beleg. g2-b25: s1 Stopp nach 80 Paaren, s2 am Deckel von 200; gepoolt -0,02, kein
  Fortschritt nachgewiesen. Ein Fortschritts-Lauf fester Laenge gegen g1-b58 war bis 2026-12-05 fuer keinen Arm gespielt (seit 2026-12-06: g2-b28, Absatz "ERGEBNIS (a)" unten); ob er
  nachgeholt wird (fuer den Arm, der Erzeuger von g3 werden soll), ist Nutzer-Entscheid.

**Fortschritts-Laeufe gegen g1-b58 ANGESETZT (2026-12-06, vor dem ersten Lauf).** Nutzer 2026-12-05: *"ziel fuer g2
waere es eine konfiguration/ast zu finden der besser ist als g1-b58"*; g2-b30 gegen g1-b58 braucht es nicht
(*"g2-b30 gegen b1-b58 brauchst nicht."*). Gespielt werden nach der Fortschritts-Regel oben, je 200 Paare fest und
beide Seeds: (a) **g2-b28sN** (staerkstes Einzelnetz, Bezug aller festen Arm-Arenen) und (b) **g2-b41sN** (der
Tuerme-Stand, wie er gegen g2-b28 gespielt hat: g2-b35 Phase 2 Epoche 1 plus A1). Bauform wie das Tor: g1-b58 Seite A,
Kandidat Seite B, jede Seite mit ihrer Spec (alle drei Spec-Dateien sind inhaltsgleich, nachgelesen 2026-12-06), @400,
c_puct 1,5, Blockgroesse 5, Basis-Seed 20263101, native Inferenz auf beiden Seiten (wie die Tore). Kette
`tools/chains/entity_g2_progress_arena.ps1`, Artefakte `progress_g1-b58_vs_<kandidat>_s20263101_fixed200.json` plus
`progress_<kandidat>_{rounds,columns,plate_points}.json`. Gelesen wird je Kandidat die gepoolte Margin Kandidat minus
g1-b58 ueber 80 Bloecke: Fortschritt / Rueckschritt / "kein Fortschritt nachgewiesen" nach der Regel oben; je Seed
einzeln nur berichtet. Erwartung fuer (b) aus dem Bestand (keine Leseregel): g2-b41 verlor gegen g2-b28 gepoolt mit
-2,00 Punkten (`PREREG_entity_shared_base_towers.md` par.5). Eine Erzeugerwahl fuer g3 folgt aus den Laeufen nicht
von selbst; sie bleibt Nutzer-Entscheid.

**ERGEBNIS (a) g2-b28 gegen g1-b58: FORTSCHRITT (2026-12-06).** Gelesen aus
`progress_g1-b58_vs_g2-b28s{1,2}_s20263101_fixed200.json` (`per_pair_scores`, Margin je Paar = (b_score - a_score) / 2,
Bloecke zu 5 Paaren). Grundmenge: je Seed 200 Paare = 400 Partien = 40 Bloecke; Einheit Punkte je Partie, Kandidat
minus g1-b58.

| | Margin | SE (Block) | z | 95-%-KI | Siege Kandidat : g1-b58 |
| --- | --- | --- | --- | --- | --- |
| Seed 1 (40 Bloecke) | +4,86 | 0,72 | +6,71 | +3,44 bis +6,28 | 252 : 148 |
| Seed 2 (40 Bloecke) | +3,80 | 0,90 | +4,23 | +2,04 bis +5,56 | 230 : 170 |
| **gepoolt (80 Bloecke)** | **+4,33** | 0,58 | +7,51 | **+3,20 bis +5,46** | 482 : 318 |

Die untere KI-Grenze liegt ueber 0: nach der Regel oben ist g2-b28 ein Fortschritt gegen den Erzeuger. Damit ist das
Nutzer-Ziel fuer g2 (*"besser ist als g1-b58"*) fuer diesen Arm bei fester Laenge belegt. Der mitgeschriebene SPRT
endet in beiden Seeds bei H0 (`sprt_decision_at_end`).

Standard-Kennzahlen (je Seed s1 / s2; Kandidat gegen g1-b58, je Seite 400 Bretter; Quellen
`progress_g2-b28sN_{rounds,columns,plate_points}.json`):
1. Reihenauslastung: Summe der Zeilenfuellung 18,49 gegen 17,48 / 18,29 gegen 17,78; volle Zeilen 0,158 gegen 0,068 /
   0,095 gegen 0,052; im Drafting vollgemachte Musterreihen je Partie +0,65 (z +6,4) / +0,31 (z +3,6), der Vorsprung
   entsteht in Runde 1 (+0,37 / +0,27); lange Reihen vollendet 3,21 gegen 3,15 / 3,22 gegen 3,14.
2. Spaltenauslastung: volle Spalten 1,085 gegen 0,845 / 1,067 gegen 0,860 (SE je Seite 0,036 bis 0,037); maximale
   Hoehe 5,76 gegen 5,62 / 5,74 gegen 5,62; Spalten >= 4: 2,42 gegen 2,26 / 2,41 gegen 2,32; >= 3: 3,39 gegen 3,22 /
   3,33 gegen 3,27.
3. Strafleiste: Strafpunkte je Partie 9,55 gegen 8,16 / 9,05 gegen 8,63 (gepaart +1,39, SE 0,43 / +0,42, SE 0,39);
   Rundenstrafen inklusive Startspielerstein +3,32 (z +8,6) / +2,01 (z +5,4). Der Kandidat zahlt mehr Strafe und
   gewinnt trotzdem.
4. Punkte je Wertungsplatte: Summe 8,53 gegen 6,65 (+1,88, SE 0,37) / 7,90 gegen 6,61 (+1,29, SE 0,37; je 200 Paare).
   Je Kriterium (nur Partien mit beidseitig aktivem Kriterium, 61 bis 89 Paare): Vertikale Reihen +2,07 (SE 0,66) /
   +2,24 (SE 0,58; 61 Paare), Eckplatten +0,93 (0,37) / +1,09 (0,39; 68 Paare), Spezialfelder +0,86 (0,38) / +0,17
   (0,34; 89 Paare), Aeussere Felder +0,46 (0,14) / +0,07 (0,13; 89 Paare); Diagonale, Horizontale, Farbenreiche
   Reihen und Mehrfarbige Felder in beiden Seeds innerhalb von 2 SE um 0.
5. Eigene Punkte: 58,18 gegen 53,31 / 57,25 gegen 53,45; Tiling-Punkte ueber die Partie +6,27 (z +8,9) / +4,05
   (z +6,8), Spezial-Punkte +0,97 (z +4,6) / +0,70 (z +3,1).
6. Margin: Tabelle oben. Je Runde (Rundensaldo, 40 Bloecke je Seed): R1 -0,65 (z -5,1) / -0,56 (z -4,6), R2 -0,14 /
   -0,20, R3 +1,36 (z +4,0) / +0,05, R4 +1,06 (z +2,2) / +1,72 (z +3,6), R5 +1,35 (z +2,3) / +1,49 (z +3,0). Der
   Kandidat gibt in Runde 1 ab und holt ab Runde 3 bzw. 4 auf; der Rest der Margin faellt in der Endwertung an.

Laufzeit, nativ, 14 Threads, `--board-calls parallel`: Seed 1 6.411,2 s (16,0 s je Partie, GEBREMST neben
GPU-Auswertungen), Seed 2 5.241,0 s (13,1 s je Partie; in den ersten rund 3 Minuten lief ein Commit-Haken, sonst
keine eigene Nebenlast; keine Planungsgroesse).

**ERGEBNIS (b) g2-b41 (Tuerme) gegen g1-b58: FORTSCHRITT (2026-12-06).** Gelesen wie (a) aus
`progress_g1-b58_vs_g2-b41s{1,2}_s20263101_fixed200.json`; Grundmenge je Seed 200 Paare = 400 Partien = 40 Bloecke,
Einheit Punkte je Partie, Kandidat minus g1-b58.

| | Margin | SE (Block) | z | 95-%-KI | Siege Kandidat : g1-b58 |
| --- | --- | --- | --- | --- | --- |
| Seed 1 (40 Bloecke) | +2,64 | 0,75 | +3,50 | +1,16 bis +4,12 | 223 : 177 |
| Seed 2 (40 Bloecke) | +2,80 | 0,94 | +2,99 | +0,97 bis +4,64 | 221 : 179 |
| **gepoolt (80 Bloecke)** | **+2,72** | 0,60 | +4,56 | **+1,55 bis +3,89** | 444 : 356 |

Die untere KI-Grenze liegt ueber 0: auch der Tuerme-Stand ist ein Fortschritt gegen den Erzeuger. Er liegt mit +2,72
unter g2-b28 (+4,33); der Abstand von 1,61 passt zur direkten Arena g2-b41 gegen g2-b28 (-2,00,
`PREREG_entity_shared_base_towers.md` par.5), ist hier aber nicht als eigener Test gelesen (zwei getrennte Laeufe,
gleiche Seeds der Bloecke). SPRT am Ende in beiden Seeds H0.

Standard-Kennzahlen (s1 / s2; Kandidat gegen g1-b58, je Seite 400 Bretter; `progress_g2-b41sN_*.json`):
1. Reihenauslastung: Summe der Zeilenfuellung 18,15 gegen 17,63 / 18,11 gegen 17,63; volle Zeilen 0,117 gegen 0,058 /
   0,140 gegen 0,072; im Drafting vollgemachte Musterreihen +0,40 (z +3,3) in beiden Seeds, davon Runde 1 +0,26 /
   +0,27; lange Reihen vollendet 3,17 gegen 3,15 / 3,02 gegen 3,18.
2. Spaltenauslastung: volle Spalten 0,958 gegen 0,892 / 0,925 gegen 0,865 (SE je Seite 0,035 bis 0,037, also kein
   klarer Unterschied; bei g2-b28 waren es rund 1,08 gegen 0,85); maximale Hoehe 5,66 gegen 5,64 / 5,62 gegen 5,66;
   Spalten >= 4: 2,36 gegen 2,31 / 2,37 gegen 2,36; >= 3: 3,35 gegen 3,26 / 3,29 gegen 3,27.
3. Strafleiste: Strafpunkte 9,12 gegen 9,02 / 10,20 gegen 8,96 (gepaart +0,10, SE 0,38 / +1,23, SE 0,45);
   Rundenstrafen inklusive Startspielerstein +0,89 (z +2,0) / +2,16 (z +3,8), fast ganz aus Runde 1 (+0,92 / +1,01).
4. Punkte je Wertungsplatte: Summe 7,99 gegen 6,34 (+1,65, SE 0,37) / 7,76 gegen 6,96 (+0,81, SE 0,37; je 200
   Paare). Je Kriterium (beidseitig aktiv): Spezialfelder +1,75 (SE 0,39) / +1,31 (SE 0,33; 89 Paare) in beiden
   Seeds; Eckplatten +0,78 (0,38) / +0,07 (0,40; 68 Paare); Aeussere Felder +0,46 (0,12) / -0,05 (0,14; 89 Paare);
   Vertikale Reihen +0,29 (0,63) / -0,17 (0,61; 61 Paare), also anders als g2-b28 KEIN Gewinn bei den Vertikalen;
   uebrige innerhalb 2 SE.
5. Eigene Punkte: 55,29 gegen 52,65 / 55,49 gegen 52,69; Tiling-Punkte +2,29 (z +4,1) / +4,60 (z +6,6).
6. Margin: Tabelle oben. Je Runde (Rundensaldo): R1 -0,97 (z -7,5) / -0,70 (z -5,3), R2 -0,48 / -0,47, R3 -0,80
   (z -2,5) / +0,57, R4 +2,06 (z +4,0) / +1,21 (z +2,3), R5 +1,19 (z +2,2) / +1,39 (z +2,5).

Laufzeit, nativ, 14 Threads, `--board-calls parallel`: Seed 1 7.532,5 s (18,8 s je Partie, ohne eigene Nebenlast),
Seed 2 8.567,1 s (21,4 s je Partie, GEBREMST: Bau, `cargo test` und ab 09:04 ein GPU-Training daneben).

**ENTSCHIEDEN (Nutzer 2026-12-03): das Entity-Netz spielt die Fortschrittsmarke mit SEINER Spec**, nicht mit der
Tessa-Spec wie g1 (par.10.9 der Stammdatei): *"unsere seite hat nun eine andere aufteilung. auch das gehoert zum
entity netz"*. Fuer g2-b01s1 heisst das `models/g2-b01s1.spec.json` (= `g1-b58.spec.json`): Drafting R1-4 je
Knotenart main 565 / rotation 64 / moon_order 96 / stack_sub 200 / slot_only 400, Startsetzung 565, Runde 5 400
(`net_mcts.rs:8712-8722`, `:8767-8771`); Tessa sucht mit ihrer Spec ueberall mit `--sims` 400. Die Zahl ist damit
nicht direkt mit der g1-Marke (9:31, Margin -11,7) vergleichbar.

**Abnahme-Regel Zelle R5 x Ego 10+: AUSGELAGERT nach `PREREG_entity_g2_net_audit.md` par.9a.** Ergebnis
*verbessert* in beiden Seeds (D s1 -0,0113, s2 -0,0254, KI ganz unter 0).

**Stand beider Seeds (2026-12-03; `g2-b01sN` nach A1, eigene Spec; Befund des Basisarms, die Erzeugerwahl fuer g3 faellt am Ende der Generation ueber alle Arme):**
- **Tor gegen g1-b58** (`evaluations/artifacts/paired_gate_g1-b58_vs_g2-b01s1_s20262002.json`, Seed 20262002, @400,
  Blockgroesse 5): SPRT **H0** nach 105 Paaren (210 Partien, LLR -3,33), Siege 102:108 (g1-b58:g2-b01s1),
  McNemar p 0,78. Margin g2 minus g1-b58 +1,88 Punkte je Partie, Block-Bootstrap ueber 21 Bloecke a 10 Partien
  KI [-0,13; +3,79]. **Seed 2** (`paired_gate_g1-b58_vs_g2-b01s2_s20262004.json`, zweite Maschine, Seed 20262004):
  H0 nach 35 Paaren (70 Partien, LLR -3,32), Siege 27:43, Sweeps 5:13, McNemar p 0,096, Margin +2,99 [-0,89; +6,60]
  ueber 7 Bloecke. Gepoolt (28 Bloecke, 280 Partien): Siegquote g2 53,9 %, Block-z +1,43, Margin +2,16 [+0,39; +3,91].
  **Lesart (BERICHTIGT am selben Tag):** der Tor-Lauf ist GESPIEGELT angelegt (Referenz g1-b58 Seite A, Kandidat
  Seite B, Konvention Stammdatei par.7a); der SPRT prueft "A ist besser" (`tools/paired_gating.py` Z. 62-76).
  H0 heisst also "g1-b58 nicht deutlich besser", d.h. g2-b01 ist in beiden Seeds **nicht unterlegen**. Die zuerst
  eingetragene Lesart "kein Nachweis einer Verbesserung von g2" war falsch, der SPRT hat diese Richtung nicht
  geprueft. Ueberlegenheit nach dem Tor-1-Kriterium (Block-z >= +1,96 oder gepoolt >= 52,5 % ohne Gegenbefund,
  par.7a): gepoolt 53,9 % erfuellt, Block-z +1,43 nicht; Gegenbefund-Kandidat ist die hoehere Strafleiste in s1.
  Das Tor-1-Kriterium verlangt 2 x 200 Paare, gespielt sind 105 + 35 (SPRT-Fruehstopp).
- **Kennzahlen** (`arena_columns_gate_...`, `plate_points_gate_...`, je 210 Bretter je Seite, Einheit je Partie):
  Punkte 55,56 / 57,44; volle Spalten 0,90 / 0,91; Teilspalten >= 4 2,34 / 2,41; volle Zeilen 0,07 / 0,12;
  Strafleiste 7,88 / 9,20 (g2 mehr, Block-Bootstrap der Differenz +1,32 [+0,37; +2,25]); Endwertung Platten
  7,27 / 9,24, groesste Posten Mehrfarbige Felder 3,39 / 6,17 (n 72 Bretter mit aktivem Kriterium) und
  Spezialfelder -10,24 / -8,51 (n 80); uebrige Kriterien innerhalb von 0,5.
  Seed 2 (je 70 Bretter): Punkte 54,20 / 57,19; volle Spalten 0,77 / 1,01; Teilspalten >= 4 2,43 / 2,34; volle
  Zeilen 0,06 / 0,04; Strafleiste 8,94 / 8,64 (hier KEIN Mehr der g2-Seite); Platten 9,04 / 8,84 (Spezialfelder
  -10,88 / -9,19, n 16; Vertikale Reihen 7,00 / 6,34, n 32). Das Platten-Plus von s1 wiederholt sich nicht.
- **Fortschrittsmarke gegen Tessa** (`paired_g2-b01s1_vs_tessa_live_s20262001.json`, Seed 20262001, @400, eigene
  Spec): SPRT H0 nach 40 Paaren (80 Partien, LLR -2,99), Siege 34:46, Punkte 59,6 / 62,8 (g2 / Tessa), Margin
  -3,20 je Partie, Block-Bootstrap ueber 8 Bloecke a 10 Partien [-5,53; -0,40]. **Seed 2**
  (`paired_g2-b01s2_vs_tessa_live_s20262003.json`, zweite Maschine, Seed 20262003, 14 Threads): H0 nach 50 Paaren
  (100 Partien, LLR -3,61), Siege 42:58, McNemar p 0,15, Punkte 55,5 / 56,1, Margin -0,55 [-4,97; +4,69] ueber 10
  Bloecke. In beiden Seeds Strafleiste der g2-Seite hoeher (9,0 / 7,0 und 9,5 / 7,7) und Plattenpunkte niedriger
  (9,7 / 11,0 und 7,6 / 9,0), groesster Plattenposten des Rueckstands Vertikale Reihen (s1 6,5 / 10,3, s2 6,8 / 7,9).
  Wegen der eigenen Spec nicht mit g1 vergleichbar (ENTSCHIEDEN oben).
- **A1 beider Seeds** (`round_block_posttrain_g2-b01s{1,2}.json`, Pruefhaelfte Tessa-Val 75 Dateien, Brier je
  Runde, Rundenbloecke minus Hauptkopf): s1 auf Epoche 2, keine Runde signifikant (R3 -0,00078 [-0,0021; +0,00038]);
  s2 (zweite Maschine) auf Epoche 1 (Brier-beste), R1 -0,0022 [-0,0041; -0,0004] und R2 -0,0010 [-0,0020; -0,0001]
  besser, R3/R4 ohne Befund. In keinem Seed eine Runde schlechter: A1 nach Wertziel par.10.36 abgenommen.
  Paritaet beider Exporte bestanden (Toleranz 0,001).
- Einordnung (HERLEITUNG): g2-b01 trainiert mit Traeger-Maske (Policy nur aus 560 Sockel-Dateien), g1-b56/b58
  ohne Maske (`manifest_train_g1-b56_*.json`: `carrier_manifest` null, 800 von 1.850 Trainingsdateien Schwarm). Ob
  die Maske den Wertgewinn aufzehrt, misst g2-b20 (`PREREG_entity_g2_dose_curve.md` par.7b).
