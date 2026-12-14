<!-- STATUS: ENTSCHIEDEN | Frage: Aus welchem Fenster (Erzeuger, Klassen, Mengen, Altbestand, Validierung) wird die zweite Generation der Entity-Linie trainiert, und welche Record-Felder muessen vor der Erzeugung im Wheel sein? | Beleg: GESCHLOSSEN auf Nutzer-Anweisung 2026-12-14; Fenster entschieden und erzeugt (par.4, par.8); g2-b01 gegen g1-b58 nicht unterlegen, Tessa nicht eingeholt (par.9); Fortschritt fester Laenge gegen g1-b58: g2-b28 gepoolt +4,33 [+3,20; +5,46], g2-b41 (Tuerme) +2,72 [+1,55; +3,89], g2-b87 +5,39 [+3,95; +6,82], je 80 Bloecke (par.9). Arme der Tabelle par.5b entschieden oder ausgelagert (Zeiger je Zeile); die offenen Reste (g2-b07, Nachrechnungen zum lambda-Sweep, Wert-Kurve, Schwarm-Pruefung par.7d, Erzeugerwahl) stehen seit 2026-12-08 in `PREREG_entity_g3_window.md` par.11. -->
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
  Eroeffnung aus v35 (`policy-dice-v2-r1`) offen, siehe par.8. (Stand 2026-12-08: ENTSCHIEDEN, Klasse kommt
  hinein, par.8 Nr. 5; ihr Effekt ist Arm g2-b06 in `PREREG_entity_dice_opening_class.md`.)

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
  (Val-Brier je Runde, externer Val-Satz) abgebaut. (Dieses A/B ist Arm g2-b07; seit 2026-12-08 in
  `PREREG_entity_g3_window.md` par.11 A.)
- **DAgger-Korpus:** als Policy-Traeger mit (Tessa-Ziele auf Stellungen des Schuelers), Wertziele
  aus den g1-Partien; offen, siehe par.8. (Stand 2026-12-08: ENTSCHIEDEN, er bleibt draussen, par.8 Nr. 1.)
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
**Stand 2026-12-08: die drei Punkte sind durch die Erzeugung und das Training von g2-b01 UMGESETZT, nicht mehr offen**
(eine ausdrueckliche Bestaetigung des Nutzers zur Lesart selbst wurde nicht gefunden; die Fundstellen belegen die
Umsetzung): (1) Erzeuger ist `g1-b58` (A1-Nachtraining auf `g1-b56`, `docs/generation_naming.md` Zeile 349), nicht
`entity-marginlam03a1` (das ist `g1-b53`/`g1-b54`, dort Zeile 339-340); Rezept `models/entity_g2_generation.recipe.json`
Spec `models/g1-b58.spec.json`, Training `--load g1-b58` (par.5). (2) Fensterliste par.5: v34-b01 400 Dateien, je 200
aus value-deviate/value-excursion; v34-Policy-Klassen nicht im Fenster. (3) Tessa-Schwarm mit
`models/v35_generation.spec.json` (`models/entity_g2_tessa.recipe.json`, Klassen des Tessa-Schwarms @400); Wheel K1-K12
laut `PREREG_entity_g2_generation_sims.md` par.4b fuer die Vorstufe nachgelesen, fuer den Schwarm selbst ungeprueft.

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
par.9 also A1 vorher (A1 ist Standardschritt jedes Arms, Punkt e) [Stand 2026-12-08: ENTSCHIEDEN mit Punkt e; Tor
und Fortschrittsmarke liefen auf `g2-b01sN` nach A1, par.9 "Stand beider Seeds"]; (e) ~~Namensregel je Seed gegen Armtabelle~~ ENTSCHIEDEN (Nutzer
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
**Stand 2026-12-08:** die Verdopplungskurve hat gelesen (Policy *nicht satt*, Leseregel "Maske faellt" erfuellt,
`PREREG_entity_g2_dose_curve.md` par.7b ERGEBNIS), der Arm ohne Maske ist gelaufen (g2-b25, g2-b28,
`PREREG_entity_g2_carrier_mask_arena.md` par.3 und par.4). Die Rezeptfrage "Maske faellt" ist NICHT entschieden
(vom Nutzer zurueckgestellt, dort par.4); offen gefuehrt dort und im g3-Fenster (`PREREG_entity_g3_window.md` par.4,
Vorbehalt), hier nicht doppelt.

## par.5b Geplante Arme des g2-Trainings (angelegt 2026-12-03; Nutzer: *"leg mir mal bitte alle geplanten g2-b nummern an, damit wir bereits abschaetzen koennen was wir alles zu tun haben in g2"*)

PLAN, nichts davon trainiert. Die Nummern sind eine Vergabe des Koordinators zur Uebersicht; Reihenfolge und Umfang
entscheidet der Nutzer. Jeder Arm aendert EINE Sache gegen g2-b01 und bekommt seine Regel vor dem Lauf in der
genannten Quelle. Gesammelt aus Stammdatei par.6c (Wiedervorlagen), par.4m, par.9b R3, Wertziel-Prereg (Schluss),
diesem Fenster und `PREREG_entity_deviation_excursion_benefit.md` ("Weg-C-Prereg").

| Arm | Was sich gegen g2-b01 aendert | Frage | Braucht vorher | Quelle |
| --- | --- | --- | --- | --- |
| ~~g2-b01~~ | Basis: Fenster par.4 (26.000 Partien), Warmstart vom Erzeuger g1-b58, Wertziel lam03, Epochen-Checkpoints | Kandidat der Generation; Tor und Fortschrittsmarke par.9 | Erzeugung, Netz-Audit (Stammdatei par.6c Nr. 9) | par.5 |
| g2-b02, g2-b03, g2-b04, g2-b05 (registriert in der Weg-C-Prereg) | Fenstervergleiche zu Weg C und Ausflug: Sockel ohne Weg C (b02), `value-plain` statt value-excursion (b03) bzw. statt value-deviate (b04), Wertziele vor der Abweichstelle maskiert (b05) | was bringen Weg C und Ausflug dem Policy- und dem Wertkopf? | siehe dort | `PREREG_entity_deviation_excursion_benefit.md` par.5 (b02), par.6 (b03, b04), par.7 K2 (b05) |
| g2-b06 (AUSGELAGERT 2026-12-08) | ohne die Wuerfel-Klasse | Effekt der Wuerfel-Klasse | siehe dort | `PREREG_entity_dice_opening_class.md` (Zeile woertlich in par.1, Plan par.2) |
| g2-b07 (VERSCHOBEN 2026-12-08 ins g3-Fenster; dort ABGESCHLOSSEN 2026-12-10, nicht aufloesbar) | Austausch der aeltesten Aera gegen Schwarm-Partien des Erzeugers | siehe dort | siehe dort | `PREREG_entity_g3_window.md` par.11 A (Zeile woertlich, dazu der Absatz "Zu g2-b07") |
| g2-b08, g2-b17, g2-b18, g2-b27 (ENTSCHIEDEN, `PREREG_entity_g2_lambda_sweep.md` par.3 und par.4; beide Seeds trainiert) | lambda-Sweep OHNE Traeger-Maske, 8 Epochen (umgestellt 2026-12-03, `PREREG_entity_g2_lambda_sweep.md` par.1): 0,15 (b08) / 0,5 (b17) / 0,7 (b18) / 1,0 (b27, reiner Ausgang), der Punkt 0,3 ist g2-b25 (vorher g2-b01); je Stufe ein eigener Arm (Nutzer 2026-12-03: *"die lambda stufen bekommen eigene b nummer"*), Nummern hinten angehaengt, damit b09 bis b16 bleiben | wo liegt das Optimum auf eigenen Partien, gibt es einen Knick, und braucht es die Beimischung des Suchwerts ueberhaupt? | Trainings-Monolith von g2-b20/g2-b25 | Stammdatei par.6c; Ergebnis `PREREG_entity_g2_lambda_sweep.md` |
| g2-b09 (AUSGELAGERT 2026-12-08) | Beimischung gegen `root_win_p` (M5) | besseres Beimischungs-Ziel als `root_q`? | siehe dort | `PREREG_entity_root_win_p_blend.md` (Zeile woertlich in par.1) |
| ~~g2-b10~~ | Epochen entkoppeln: Rumpf der Policy-besten Epoche eingefroren, Wertkopf samt A1 neu | Policy der spaeten mit Wert der fruehen Epoche? | g2-b01 mit Epochen-Checkpoints | Stammdatei par.6c; Ergebnis `PREREG_entity_g2_value_head_retrain.md` par.2 |
| g2-b11 (Tuerme-Bauform; Tuerme-Prereg seit 2026-12-08 ENTSCHIEDEN, par.14; g2-b11 steht nicht in der Rueckstellungsliste par.13, nie gelaufen) | kleinerer Kopf 512 -> 32 -> 111, seit 2026-12-04 in der Tuerme-Bauform (Phase 2 auf `g2-b35sN_p1`, kalt, gegen g2-b36); am gemeinsamen Netz nie gelaufen | ist der Wertkopf zu gross? | Knopf fuer die Kopfbreite fehlt | `PREREG_entity_shared_base_towers.md` par.5b, Absatz "g2-b11 in der Tuerme-Bauform"; Herkunft Stammdatei par.6c |
| g2-b12 (Tuerme-Fassung als g2-b61 zurueckgestellt; allgemeine Frage in `PREREG_entity_aux_heads.md`) | Abbau der Punkte-Koepfe (M6), seit 2026-12-04 in der Tuerme-Bauform: g2-b35 mit `points`-Gewicht 0 in Phase 1; am gemeinsamen Netz nie gelaufen | tragen die Punkte-Koepfe noch, braucht die geteilte Basis `points`? | g2-b35 | `PREREG_entity_aux_heads.md` par.2 (Tuerme-Arme, zurueckgestellt), par.7 (Vorschlag am gemeinsamen Netz); Vorgeschichte `PREREG_entity_shared_base_towers.md` par.5b, Absatz "Hilfskoepfe an der geteilten Basis"; Herkunft Wertziel-Prereg, Schluss |
| g2-b39 (Tuerme-Fassung als g2-b59 zurueckgestellt; allgemeine Frage in `PREREG_entity_aux_heads.md`) | NEU GEFASST 2026-12-06 (`PREREG_entity_aux_heads.md` par.2, bis 2026-12-08 `PREREG_entity_tower_aux_heads.md`: `points` und `opp_points` an der Basis, Phase 2 128 kalt, danach A1 als g2-b59; dazu g2-b58/g2-b60 mit beiden Koepfen am Wert-Turm und g2-b12/g2-b61 ohne Hilfskoepfe). Urfassung: g2-b35 mit zusaetzlichem `opp_points`-Kopf an der geteilten Basis, nur im Training (kein Export, keine Inferenz) | wird die Basis besser, wenn sie auch die Gegnerpunkte lernt? | g2-b35, Kopf im Tuerme-Netz (nicht gebaut) | `PREREG_entity_shared_base_towers.md` par.5b, Absatz "Hilfskoepfe an der geteilten Basis" |
| g2-b13 (ENTSCHIEDEN: offline neutral, Standard ab g3) | Skalen-Umbau der Eingaenge (Buchung `/12`, Kanaele 77/78 auf [0, 1]), im Netz-Graphen, Cache von g2-b01 (Bauform nach "Paket", jetzt `PREREG_entity_g2_input_package.md` par.1) | schaden schlecht skalierte Eingaenge? | Netz-Audit (1), Netz-Flag und ONNX-Kennung | `PREREG_entity_g2_input_package.md` par.2 ("ERGEBNIS Paket"); Herkunft Stammdatei par.6c |
| g2-b14 (ENTSCHIEDEN: verliert gegen g2-b29, in g3 wiederholt) | Chip-Gedaechtnis C im Netzeingang (`MOSAIC_CHIP_MEMORY_FEATURES`), auf dem Teilfenster (Absatz "g2-b14 auf dem Teilfenster", jetzt `PREREG_entity_g2_input_package.md` par.1) | hilft das Gedaechtnis ueber verdeckte und verbrauchte Chips? | Cache mit den Feldern | `PREREG_entity_g2_input_package.md` par.1 (Absatz "g2-b14 auf dem Teilfenster"), par.2; Herkunft Stammdatei par.4m |
| g2-b29 (ENTSCHIEDEN, Kontrolle von g2-b14) | Zwilling von g2-b14 OHNE Chip-Gedaechtnis, gleiches Teilfenster und Rezept; Referenz von g2-b14 | - (Kontrolle) | Teilfenster | `PREREG_entity_g2_input_package.md` par.1 (Absatz "g2-b14 auf dem Teilfenster"), par.2 |
| ~~g2-b15~~ | ENTFALLEN (Nutzer 2026-12-03): A1 ist Standardschritt jedes Arms (par.5 Punkt e). Die Frage "Rundenbloecke als Blattwert auch in g2" wird zur Abnahme innerhalb jedes Arms: `_p` gegen das Modell nach A1, Brier je Runde, Regel wie Wertziel par.10.36 (keine Runde schlechter). Nummer bleibt frei | - | - | Stammdatei par.6c |
| g2-b16, g2-b23, g2-b24 (gefuehrt in der Netz-Tiling-Prereg) | Netz-Tiling als Kette S1 (b16) -> S2 (b23) -> S3 (b24), jede Stufe gegen die vorige; braucht Tiling-Felder der g2-Records und neue Caches | kann das Netz das Tiling uebernehmen (Steine, Minisuche, Chips)? | siehe dort | `PREREG_entity_net_tiling.md` par.4i, par.4i-a (S2, S3), par.4i-b (S1); Regel fuer S1 Stammdatei par.9b R3 |
| ~~g2-b25~~ | ohne Traeger-Maske (alle Dateien tragen Policy, wie g2-b20) UND 8 Epochen wie g2-b01; Arena-Checkpoint = Policy-val-beste Epoche | wo liegt das Policy-Minimum ohne Maske, und wie spielt dieser Stand? | Leseregel "Maske faellt" (`PREREG_entity_g2_dose_curve.md` par.7b) erfuellt | `PREREG_entity_g2_dose_curve.md` par.7b, Nutzer 2026-12-03; Ergebnis `PREREG_entity_g2_carrier_mask_arena.md` |
| g2-b28 (ENTSCHIEDEN: kein Arena-Unterschied gegen g2-b01, gepoolt +1,02, z +1,70; Rezeptfrage Maske zurueckgestellt; `PREREG_entity_g2_carrier_mask_arena.md` par.4 "ERGEBNIS") | g2-b25 am Checkpoint der Epoche 2 (`_p_ep2`) mit A1 nachtrainiert; kein neues Rumpf-Training | traegt der Wegfall der Traeger-Maske ALLEIN in der Arena, an einem Stand ohne Wertverlust? | Epochen-Checkpoints von g2-b25 (zweite Maschine; lokal nicht vorhanden), A1 je Seed | `PREREG_entity_g2_carrier_mask_arena.md` par.4 |
| g2-b30 (ENTSCHIEDEN: GEWINN, gegen g2-b28 z +2,25) | Akteur und Kritiker aus zwei fertigen Netzen, kein Training: policy von g2-b25sN (Policy-Epoche 7 mit A1), alle anderen Ausgaenge von g2-b28sN (Epoche 2 mit A1), doppelte Inferenz je Blatt | bringt es Spielstaerke, wenn Policy und Wert je ihren besten Stand haben? | Arena-Stand g2-b25sN mit A1 (`.pth`, `_leafeu.onnx`, Spec) auf der Hauptmaschine | `PREREG_entity_g2_actor_critic.md` par.1 (Absatz "g2-b30: Akteur und Kritiker aus zwei fertigen Netzen") |
| ~~g2-b31~~ (ENTSCHIEDEN 2026-12-05: keine Lesung erfuellt, keine Arena; Absatz "g2-b31", ERGEBNIS, seit 2026-12-08 in `PREREG_entity_g2_lambda_sweep.md` par.7) | Rezept von g2-b25 (lambda 0,3, ohne Traeger-Maske, 8 Epochen), aber die Wert-Unterstichprobe zieht PARTIEN statt Zeilen: je Epoche traegt ein Viertel der Partien den Wertverlust mit allen Zeilen, jede Partie genau in jeder vierten Epoche | haelt der Wertkopf seinen Stand ueber die Epochen, wenn er jede Partie nur 2-mal statt 8-mal sieht (direkter Test auf Auswendiglernen)? | neuer Knopf in `train.py` (nicht gebaut), 2 Seeds | `PREREG_entity_g2_lambda_sweep.md` par.7 "g2-b31" |
| g2-b81 bis g2-b86 | AUSGELAGERT: EIN gemeinsames Netz, Wert-Hauptkopf ab dem Brier-Minimum gegen einen Lehrer; Stufen g2-b81, g2-b82/g2-b83, g2-b84/g2-b85 (A1), Nebenarm g2-b86 (kleine Lernrate) | kann die Policy weiterlernen, ohne dass der Wert verfaellt? | siehe dort | `PREREG_entity_brier_minimum_teacher.md` par.2 |
| ~~g2-b32~~ (GESTRICHEN, Nutzer 2026-12-04) | AKTEUR-Turm: Rezept von g2-b25, aber der Rumpf lernt nur Policy (Wert-, `points`- und `opp_points`-Verlust mit Gewicht 0); Epoche = kleinste `policy_val_loss` | wird die Policy besser, wenn der Rumpf den Wert nicht mittragen muss? | neuer Knopf Verlustgewichte (nicht gebaut), 2 Seeds | `PREREG_entity_shared_base_towers.md` par.5 |
| ~~g2-b33~~ (GESTRICHEN, Nutzer 2026-12-04) | KRITIKER-Turm: Rezept von g2-b25, aber der Rumpf lernt nur Wert, `points` und `opp_points` (Policy-Verlust mit Gewicht 0); Wert-Maske nach dem Ergebnis von g2-b31; danach A1 | haelt bzw. verbessert sich der Wert, wenn die Policy den Rumpf nicht mitzieht? | derselbe Knopf, 2 Seeds; NACH g2-b31 | `PREREG_entity_shared_base_towers.md` par.5 |
| ~~g2-b34~~ (GESTRICHEN, Nutzer 2026-12-04) | zusammengesetztes Netz wie g2-b30, aber aus den eigens trainierten Tuermen: `policy` von g2-b32sN, alles andere von g2-b33sN; kein Training | tragen zwei eigens trainierte Tuerme in der Arena, gegen g2-b28 und gegen das zusammengestoppelte g2-b30? | `tools/export_actor_critic_onnx.py` (vorhanden), tract beide Seiten | `PREREG_entity_shared_base_towers.md` par.5 |
| g2-b35 (GESCHLOSSEN: Tuerme-Prereg ENTSCHIEDEN 2026-12-08, par.14; Aeste zurueckgestellt par.13) | EIN Netz mit drei Teilen: geteilte Basis S1 mit dem `points`-Kopf, darauf Policy-Turm S2 und Wert-Turm S3; `opp_points` entfaellt | traegt eine gemeinsame Basis, die an den Punkten lernt, zwei getrennt optimierbare Tuerme, bei weniger Inferenzkosten als zwei ganze Netze? | neue Netzklasse, Export, Inferenzpfad (nichts gebaut); Schnitt und Gradientenfluss offen | `PREREG_entity_shared_base_towers.md` |
| g2-b36, g2-b37, g2-b38 (gelesen, `PREREG_entity_shared_base_towers.md` par.5b "ERGEBNIS g2-b36, g2-b37, g2-b38"; Tuerme-Prereg ENTSCHIEDEN, par.14) | Breite des Wert-Turms von g2-b35 in Phase 2: Wert-Fusion 512 kalt (b36, Kontrolle fuer den Start), 256 (b37), 128 (b38), alle auf der eingefrorenen Basis von `g2-b35sN_p1` | bremst ein schmalerer Wert-Turm das Auswendiglernen, ohne den Wert zu verschlechtern? | Phase 2 von g2-b35 mit Breiten-Knopf | `PREREG_entity_shared_base_towers.md` par.5b |
| ~~g2-b26~~ | Verfahren von g2-b10 (Rumpf eingefroren, Wert-Hauptkopf samt A1 neu) auf dem g2-b25-Checkpoint der Policy-val-besten Epoche | gleiche Frage wie b10, auf dem Netz ohne Traeger-Maske | Kopplung (Policy-Minimum von b25 spaeter als Brier-Minimum); eigene Nummer, weil g2-b10 auf g2-b01 sitzt (Nutzer 2026-12-03) | `PREREG_entity_g2_dose_curve.md` par.7b; `PREREG_entity_g2_value_head_retrain.md` par.1 (Kopplung), par.3 |
| ~~g2-b19~~ | Dosis Policy: Sockel plus 600 Schwarm-Dateien als Policy-Traeger, 2 Epochen | Policy-Kurve, untere Stufe | Traeger-Manifest `pdose600` | `PREREG_entity_g2_dose_curve.md` par.7b |
| ~~g2-b20~~ | Dosis Policy: alle 2.000 Schwarm-Dateien Policy-Traeger (= keine Maske, Rezept wie g1), 2 Epochen | Policy-Kurve, obere Stufe; Leseregel "Maske faellt" | Traeger-Manifest `pdose2000` | `PREREG_entity_g2_dose_curve.md` par.7b |
| ~~g2-b21~~ | Dosis Wert: Sockel plus 500 Schwarm-Dateien, 2 Epochen | Wert-Kurve, untere Stufe | Fensterliste `vdose500` | `PREREG_entity_g2_dose_curve.md` par.7b |
| ~~g2-b22~~ | Dosis Wert: Sockel plus 1.000 Schwarm-Dateien, 2 Epochen | Wert-Kurve, mittlere Stufe (volle Stufe = g2-b01) | Fensterliste `vdose1000` | `PREREG_entity_g2_dose_curve.md` par.7b |

Durchgestrichen = ERLEDIGT, Stand 2026-12-04 (Nutzer: *"streiche in der tabelle ... jene durch die wir bereits erledigt haben"*): der Arm ist trainiert und sein Ergebnis registriert. g2-b01 (Basis; Tor und Fortschrittsmarke par.9), g2-b10 (kein Arena-Signal), g2-b25 (schadet gegen g2-b01, Maske bleibt), g2-b26 (offline wirkungslos), die Ergebnisse von g2-b25 in `PREREG_entity_g2_carrier_mask_arena.md`, von g2-b10 und g2-b26 in `PREREG_entity_g2_value_head_retrain.md`, von g2-b01 in par.9; g2-b19 bis g2-b22 (Dosis-Messpunkte, `PREREG_entity_g2_dose_curve.md` par.7b). g2-b15 ist durchgestrichen, weil ENTFALLEN. Offen bleiben alle uebrigen Zeilen; g2-b27 hat erst Seed 1 trainiert (NACHTRAG 2026-12-08: auch Seed 2 liegt, `models/alphazero_g2-b27s2_p_ep1..8.pth`, Manifest `manifest_train_g2-b27s2_p_20261204_031944.json`, `evaluations/artifacts/arena_epoch_g2-b27s2*.json`, `train_val_brier_g2-b27s2_*.json`; per `ls` nachgesehen). Markiert, nicht gestrichen, sind seit 2026-12-08 die Zeilen mit feststehendem Verdikt laut Zieldatei (Vermerk in der Spalte Arm). Stand 2026-12-08 (Uebernahme ins g3-Fenster): jede nicht gestrichene Zeile traegt einen Vermerk (ausgelagert, entschieden oder verschoben); g2-b07 steht in `PREREG_entity_g3_window.md` par.11 A.

Die Dosis-Arme g2-b19 bis g2-b22 (Nutzer 2026-12-03, Rueckfrage zur Namenskonvention; vorher kurz als
`g2-dose-<stufe>s<seed>` angelegt, nie trainiert) sind Messpunkte: Modelle `g2-bXXsN_p`, OHNE A1, verglichen mit
`g2-b01sN_p` Epoche 2.

Die Tiling-Arme g2-b23 und g2-b24 (Nutzer 2026-12-03: *"S2 und S3 noch in g2 als Arme aufnehmen"*; Anlass: Netz-Tiling
soll in g3 komplett sein, `PREREG_entity_g3_window.md` par.3) bauen als Kette auf g2-b16 auf: jede Stufe wird gegen
die vorige gemessen, nicht gegen g2-b01. Abnahmeregeln vor dem Lauf in `PREREG_entity_net_tiling.md`.
Wortlaut der drei Tabellenzeilen vor der Kuerzung am 2026-12-08 (hier belassen, weil die Netz-Tiling-Prereg in
diesem Zug nicht geaendert wurde):

| Arm | Was sich gegen g2-b01 aendert | Frage | Braucht vorher | Quelle |
| --- | --- | --- | --- | --- |
| g2-b16 | S1: Netz legt die Steine (rund 467 Aktionen), eigener Strang parallel | kann das Netz das Tiling uebernehmen? | Tiling-Felder der g2-Records, neue Caches | Netz-Tiling par.4i, Stammdatei par.9b R3 |
| g2-b23 | S2: Minisuche im Tiling (Gumbel ueber alle Kinder, Arme 8/16/32 Sims), Policy-Ziel completed-Q; aendert gegen g2-b16, nicht gegen g2-b01 | traegt eine Suche ueber den Tiling-Zuegen gegenueber der reinen Netz-Imitation? | g2-b16 bestanden | Netz-Tiling par.4i |
| g2-b24 | S3: Chips zerlegt (Reihe, 15 Chip-Arten, Abschluss, Aufhoeren bei offener Chip-Option), Eingangsblock fuer offene Stufe und Restvorrat an Chips; aendert gegen g2-b23 | kann das Netz auch die Chips uebernehmen? | g2-b23 bestanden, neue Caches (Eingang und Aktionsraum) | Netz-Tiling par.4i |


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
- M4: GEPARKT am 2026-12-08 in `PREREG_entity_search_knobs.md`, Abschnitt "Offener Punkt M4" (Suchknopf am Blattwert,
  kein Training).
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

**Zu g2-b07: VERSCHOBEN am 2026-12-08** (woertlich, samt Tabellenzeile) nach `PREREG_entity_g3_window.md` par.11 A.

**lambda-Sweep ohne Maske (g2-b08, g2-b17, g2-b18, g2-b27): AUSGELAGERT nach `PREREG_entity_g2_lambda_sweep.md`**
(Absaetze "Zu g2-b08, g2-b17, g2-b18", "Umstellung des Sweeps und Punkt 1,0", "Rundentabelle des Sweeps", "ERGEBNIS
lambda-Sweep ohne Maske", "ERGEBNIS Arenen der Sweep-Punkte gegen g2-b28sN", "Dieselben drei Arenen JE RUNDE
gelesen", "Train/Val-Brier-Test nach dem Sweep"). Verdikt: der Wertverfall waechst mit lambda (Kopplungs-Hypothese
widerlegt), die Beimischung des Suchwerts ist noetig, kein Sweep-Punkt unterscheidet sich in der Arena von g2-b28
(lambda 0,15 gepoolt z -1,71), und der Wertkopf lernt die Trainingspartien auswendig (alle 10 Laeufe).

**g2-b30: Akteur und Kritiker aus zwei fertigen Netzen: AUSGELAGERT nach `PREREG_entity_g2_actor_critic.md`**
(2026-12-08) (Nutzer 2026-12-08: *"ja, lagere die grossbloecke auch aus"*). Dort par.1: der Absatz "g2-b30: Akteur und Kritiker aus zwei fertigen Netzen" mit Anlass,
Netz, Inferenzpfad, Paritaet, nativer Inferenz, Lesegrenze, Bauform, Entscheidungsmetrik, Leseregel, Kennzahlen,
Voraussetzung, "ERGEBNIS Seed 1" und "ERGEBNIS Seed 2 und VERDIKT gepoolt". Verdikt: GEWINN (gegen g2-b28 z +2,25,
gegen g2-b25 z +9,27). Verweise in Code und Ketten auf diesen Absatz gelten dort.

**Auslastungssonde des Entity-Netzes: AUSGELAGERT nach `PREREG_entity_capacity_probe.md`.** Frage: ist das
Entity-Netz passend gross, oder traegt es ungenutzte Kapazitaet? Verdikt: Rumpf und Fusion zeigen keinen Hinweis auf
ueberschuessige Breite; tot ist nur ein Teil der versteckten Wertkopf-Schicht.

**Nutzer-Entscheide 2026-12-04 nach Sweep, Arenen und Train/Val-Brier-Test: AUSGELAGERT** (2026-12-08) (Nutzer 2026-12-08: *"ja, lagere die grossbloecke auch aus"*):
die erledigten Punkte 1, 3, 4, 6, 10 und 11 nach `PREREG_entity_g2_lambda_sweep.md` par.6; die offenen Punkte 2 und 5
woertlich in par.8 unten ("Offene Nachrechnungen aus den Nutzer-Entscheiden 2026-12-04"; seit 2026-12-08 woertlich in
`PREREG_entity_g3_window.md` par.11 B).

**g2-b31: Wert-Unterstichprobe auf Partie-Ebene: AUSGELAGERT nach `PREREG_entity_g2_lambda_sweep.md` par.7**
(2026-12-08) (Nutzer 2026-12-08: *"ja, lagere die grossbloecke auch aus"*), samt "ERGEBNIS g2-b31". Verdikt: keine der Lesungen erfuellt, der Hebel liegt nicht in der
Wiederholung; keine Arena. Verweise in Code und Ketten auf "par.5b, Absatz g2-b31" gelten dort.

**g2-b81 bis g2-b86: AUSGELAGERT nach `evaluations/PREREG_entity_brier_minimum_teacher.md`** (2026-12-08; Zeile der
Armtabelle dort par.2). Frage: bremst ein Lehrer-Ziel am Wert-Hauptkopf ab dem Brier-Minimum den Verfall des Werts,
waehrend die Policy weiterlernt? Dort: Registrierung "g2-b81 bis g2-b85" (Anlass, Frage par.1; Stufen 1-3,
Entscheidungsmetrik, Kombinierter Ast, Stauchung, Kosten, Kennungen par.3), "Standwahl" und "STANDWAHL ERSETZT"
(par.4), "Bau" (a) `--epoch-snapshots`, (b) `--lr-schedule-start-epoch`, (c) Lehrer-Ziel am Hauptkopf (par.5),
Standwahl g2-b81 Seed 1 und Seed 2 und dieselbe Kennzahl auf eigenen Partien (par.6), "g2-b86" samt Nachtrag
g2-b54 und Seed 1 (par.7), "STUFE 2 ANGEHALTEN, BEFUND" und "ENTSCHEID" (`--margin-form-teacher-scope full`, par.8).
Verweise in Code und Ketten auf "PREREG_entity_g2_window.md par.5b" zu diesen Armen gelten dort.

**Zwei Tuerme auf geteilter Basis (g2-b35) und die gestrichenen Arme g2-b32 bis g2-b34: AUSGELAGERT nach
`evaluations/PREREG_entity_shared_base_towers.md`** (Nutzer 2026-12-04: *"mach eine eigene prereg daraus. die
stammdatei ist viel zu gross"*). Hier bleiben g2-b30 (zusammengesetztes Netz, untere Schranke), g2-b31 (Partie-Maske)
und die rollenbezogene Auslastungssonde; die neue Datei verweist auf sie. (Stand 2026-12-08: alle drei sind
ausgelagert, siehe die Zeiger in diesem Abschnitt; die Tuerme-Prereg ist seit 2026-12-08 ENTSCHIEDEN, dort par.14.)

**Rollenbezogene Auslastungssonde und Nutzungskarte der Breite: AUSGELAGERT nach `PREREG_entity_capacity_probe.md`**
(2026-12-08) (Nutzer 2026-12-08: *"ja, lagere die grossbloecke auch aus"*): "Rollenbezogene Auslastungssonde" samt Festlegungen, ERGEBNIS und Laufzeit in par.2,
"Nutzungskarte der Breite" in par.3. Verdikt: keine Regel trifft zu (keine Rolle kommt mit halber Breite aus, die
Rollen teilen sich den Rumpf); die Karte ist als Zuordnung nicht belastbar. Verweise in Code auf "par.5b, Absatz
Rollenbezogene Auslastungssonde" gelten dort.

**Abhaengigkeiten, die die Reihenfolge festlegen (HERLEITUNG):** g2-b14 aendert den Cache, g2-b13 nur das Netz (Weg B); faellt einer
positiv aus, laufen spaetere Arme auf dem neuen Cache, also zuerst. g2-b10 braucht den Checkpoint von
g2-b01. Die Fenster-Arme g2-b02 bis g2-b07 sind voneinander unabhaengig.

**Paket fuer die zweite Maschine, "g2-b14 auf dem Teilfenster" und "ERGEBNIS Paket der zweiten Maschine: g2-b13, g2-b14
mit Zwilling g2-b29": AUSGELAGERT nach `PREREG_entity_g2_input_package.md`** (2026-12-08) (Nutzer 2026-12-08: *"ja, lagere die grossbloecke auch aus"*). Dort par.1:
"Paket fuer die zweite Maschine" (mit "Bau- und Pruefdurchgang", "Warmstart-Fund", "Anweisung fuer die zweite
Maschine", "g2-b13 und die Auswahlregel") und "g2-b14 auf dem Teilfenster" (mit "Stand g2-b13", Bauform Weg B);
par.2: "ERGEBNIS Paket der zweiten Maschine". Verdikt: g2-b13 offline neutral, Standard ab g3; g2-b14 verliert gegen
g2-b29 (-2,07, z -2,63) und wird in g3 wiederholt. Verweise in Werkzeugen und Ketten auf diese Absatznamen unter
"PREREG_entity_g2_window.md par.5b" gelten dort.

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
datenhungrig, die Leseregel "Maske faellt" ist erfuellt; der offene Wert-Teil ist seit 2026-12-08 im g3-Fenster
gefuehrt (`PREREG_entity_g3_window.md` par.11 C).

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

**VERSCHOBEN am 2026-12-08** (Text woertlich, samt "Abgrenzung zu Weg C und Ausfluegen") nach
`PREREG_entity_g3_window.md` par.11 D, dort mit dem Befund der Suche. Kurzfassung (geprueft 2026-12-08): die Punkte 1
und 2 sind fuer den TESSA-Schwarm gelaufen und registriert (`PREREG_entity_g2_generation_sims.md` par.4c
Staerkearena @100 gegen @400, par.4d Zugvergleich; Schwarm bleibt @400); fuer den Schwarm des Erzeugers g1-b58 und
fuer die Punkte 3 und 4 wurde kein Lauf gefunden. Verweise anderer Dateien auf "g2-Fenster par.7d Punkt N" gelten dort.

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
   2.000 Wuerfel (ENTSCHIEDEN, Nutzer 2026-12-02: *"ja, 2000/2000 passt"*); der Effekt wird im g2-Training gemessen (Wiedervorlage Stammdatei par.6c; seit 2026-12-08 mit Arm g2-b06 in
   `PREREG_entity_dice_opening_class.md`).
6. **Weg C im Sockel, value-deviate und value-excursion: tragen sie?** AUSGELAGERT am 2026-12-03 (Nutzer: *"splitte
   die weg c und excursion frage evtl. in eine eigene prereg"*) nach
   `PREREG_entity_deviation_excursion_benefit.md`: dort Lage, die Messung der Nebenwirkung (abweichende Seite -3,84
   Punkte je Partie, n 774), der Entscheid zu den Vergleichsklassen ohne Weg C (2 x 2.000 Partien, Rezept
   `models/entity_g2_generation_no_deviate.recipe.json`) und die geplanten Fenstervergleiche. Nichts davon ist fuer
   das Fenster entschieden; die Erzeugung laeuft mit dem Bestand aus par.4.

**Offene Nachrechnungen aus den Nutzer-Entscheiden 2026-12-04 (Nr. 2 Leseregel "lambda je Runde", Nr. 5 "Beimischung
noetig" an Epoche 1): VERSCHOBEN am 2026-12-08** (woertlich, samt Begruendung des frueheren Verbleibs) nach
`PREREG_entity_g3_window.md` par.11 B. Die erledigten Punkte stehen weiter in `PREREG_entity_g2_lambda_sweep.md` par.6.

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
- **Erzeugerwahl fuer g3:** VERSCHOBEN am 2026-12-08 (Regel woertlich) nach `PREREG_entity_g3_window.md` par.11 E.
- **Folge fuer die schon registrierten Tore (gelesen im Abschnitt "Stand beider Seeds" unten und par.5b):** g2-b01
  gepoolt +2,16 [+0,39; +3,91] stammt aus zwei FRUEHGESTOPPTEN Laeufen (H0 nach 105 und nach 35 Paaren, 28 Bloecke).
  Der Stopp fiel zugunsten des Kandidaten, die Margin ist in diese Richtung verzerrt: nach der neuen Regel ein
  HINWEIS auf Fortschritt, kein Beleg. g2-b25: s1 Stopp nach 80 Paaren, s2 am Deckel von 200; gepoolt -0,02, kein
  Fortschritt nachgewiesen. Fortschritts-Laeufe fester Laenge gegen g1-b58: gespielt fuer g2-b28 und g2-b41 (Absaetze
  "ERGEBNIS (a)" und "ERGEBNIS (b)" unten); der Satz zum Nachholen fuer den Arm, der Erzeuger von g3 werden soll, steht
  seit 2026-12-08 woertlich in `PREREG_entity_g3_window.md` par.11 E.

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
-2,00 Punkten (`PREREG_entity_shared_base_towers.md` par.5). Zur Erzeugerwahl fuer g3: `PREREG_entity_g3_window.md` par.11 E
(Satz woertlich verschoben am 2026-12-08).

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

**ERGEBNIS (c) g2-b87 gegen g1-b58: FORTSCHRITT (2026-12-11).** Gelaufen auf der zweiten Maschine (Auftrag
`tools/chains/entity_g2_b87_tessa_remote.md` Abschnitt 2b, Bericht `tools/chains/entity_g2_b87_tessa_report.md`),
selbst nachgerechnet aus `per_pair_scores` von `progress_g1-b58_vs_g2-b87s{1,2}_s20263101_fixed200.json`;
Grundmenge je Seed 200 Paare = 400 Partien = 40 Bloecke zu 5 Paaren, Einheit Punkte je Partie, Kandidat minus g1-b58.

| | Margin | SE (Block) | z | 95-%-KI | Siege Kandidat : g1-b58 (Siegquote) | Block-z Siegquote |
| --- | --- | --- | --- | --- | --- | --- |
| Seed 1 (40 Bloecke) | +4,68 | 1,09 | +4,29 | +2,54 bis +6,82 | 244 : 156 (0,610) | +4,31 |
| Seed 2 (40 Bloecke) | +6,10 | 0,97 | +6,27 | +4,19 bis +8,00 | 261 : 139 (0,653) | +5,91 |
| **gepoolt (80 Bloecke)** | **+5,39** | 0,73 | +7,37 | **+3,95 bis +6,82** | 505 : 295 (0,631 [0,596; 0,667]) | +7,21 |

Die untere KI-Grenze liegt ueber 0: g2-b87 ist ein Fortschritt gegen den Erzeuger, groesser als g2-b28 (+4,33) und
g2-b41 (+2,72) (getrennte Laeufe, gleiche Block-Seeds, nicht als eigener Test gelesen). Rundensaldo (aus
`progress_g2-b87sN_rounds.json`, Kandidat minus g1-b58, Punkte je Brett, 400 Bretter je Seite): R1 -0,26 / -0,29, R2
+1,02 / +1,12, R3 +1,02 / +0,35, R4 +1,32 / +1,78, R5 +0,11 / +1,27; Strafleisten-Steine +1,13 / +0,61. Spalten,
Platten und uebrige Standard-Kennzahlen: Bericht Abschnitt 4 (dort aus den Artefakten, hier NICHT nachgerechnet).
Laufzeit 5,77 / 5,64 s je Partie (`laufzeit`-Bloecke).

**ENTSCHIEDEN (Nutzer 2026-12-03): das Entity-Netz spielt die Fortschrittsmarke mit SEINER Spec**, nicht mit der
Tessa-Spec wie g1 (par.10.9 der Stammdatei): *"unsere seite hat nun eine andere aufteilung. auch das gehoert zum
entity netz"*. Fuer g2-b01s1 heisst das `models/g2-b01s1.spec.json` (= `g1-b58.spec.json`): Drafting R1-4 je
Knotenart main 565 / rotation 64 / moon_order 96 / stack_sub 200 / slot_only 400, Startsetzung 565, Runde 5 400
(`net_mcts.rs:8712-8722`, `:8767-8771`); Tessa sucht mit ihrer Spec ueberall mit `--sims` 400. Die Zahl ist damit
nicht direkt mit der g1-Marke (9:31, Margin -11,7) vergleichbar.

**Abnahme-Regel Zelle R5 x Ego 10+: AUSGELAGERT nach `PREREG_entity_g2_net_audit.md` par.9a.** Ergebnis
*verbessert* in beiden Seeds (D s1 -0,0113, s2 -0,0254, KI ganz unter 0).

**Stand beider Seeds (2026-12-03; `g2-b01sN` nach A1, eigene Spec; Befund des Basisarms, die Erzeugerwahl fuer g3 faellt am Ende der Generation ueber alle Arme; Regel dazu seit 2026-12-08 in `PREREG_entity_g3_window.md` par.11 E):**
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

## Schluss (2026-12-14)

Vom Nutzer am 2026-12-14 geschlossen ("kannst schliessen"). Reste der g2-Fensterfrage stehen in PREREG_entity_g3_window.md par.11. Kein weiterer Bau unter dieser Prereg.
