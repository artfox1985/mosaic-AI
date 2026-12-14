<!-- STATUS: OFFEN | Frage: Tragen die Hilfskoepfe `points` und `opp_points` im Training, oder sind sie Beiwerk? | Beleg: nie gemessen; am gemeinsamen Netz nur Kendall (nicht getragen), ein Lauf ohne die Koepfe nie gebaut (par.1). Tuerme-Arme g2-b59 bis g2-b61 zurueckgestellt (par.6). Kein Arm registriert; Vorschlag ohne Nutzer-Entscheid in par.7. -->
<!-- OFFEN: Arm fuer die Hilfskoepfe am gemeinsamen Netz: Nutzer-Entscheid (par.7) -->
# Entity-Linie: Hilfskoepfe `points` und `opp_points` (allgemeine Frage; Tuerme-Arme zurueckgestellt)

## par.0 Herkunft und Abgrenzung

Ausgelagert am 2026-12-06 aus `PREREG_entity_shared_base_towers.md` par.11 (Nutzer: *"ja die points und opp heads
kannst ebenfalls in eine prereg auslagern. bei denen kann ich ueberhaupt nicht abschaetzen wieviel sie bringen oder
ob sie einfach nutzloses beiwerk sind"*). Der Text von par.2 bis par.5 ist der dort registrierte, unveraendert;
Absatzverweise ohne Dateinamen (par.5b, par.5c, par.9, par.10) meinen darin die Tuerme-Prereg. Die Vorgeschichte
(erste Fassung von g2-b12 und g2-b39 auf Breite 512, Bau der Koepfe und Rezeptklassen, Kendall, Arm g2-b40) bleibt
in der Tuerme-Prereg par.5b, Absatzblock "Hilfskoepfe an der geteilten Basis". Die vier Rundenbloecke (A1) sind
kein Thema dieser Datei, sie stehen in `PREREG_entity_round_result_heads.md`.

**Umwidmung 2026-12-08.** Nutzer: *"die prereg PREREG_entity_tower_aux_heads ist obsolet in der form, aber nicht als
generelle frage"*, dann zum Vorschlag "Frage verallgemeinern ... Datei umbenennen auf PREREG_entity_aux_heads.md, die
Tuerme-Arme bleiben darin als zurueckgestellte Historie, Verweise per Grep nachziehen": *"mach das"*. Die Datei hiess
bis dahin `PREREG_entity_tower_aux_heads.md` und fragte nur nach dem Tuerme-Netz; die Frage gilt jetzt fuer jede
Bauform ("tragen die Koepfe im Training, oder sind sie Beiwerk?"). par.2 bis par.5 sind die Tuerme-Arme, unveraendert
und zurueckgestellt (par.6); ein moeglicher Weg am gemeinsamen Netz steht als nicht registrierter Vorschlag in par.7.

## par.1 Was ueber den Nutzen der Koepfe gemessen ist (nachgelesen 2026-12-06)

- **Am Tuerme-Netz: nichts.** Kein Arm mit oder ohne Hilfskoepfe ist gelaufen; in `models/` und
  `evaluations/artifacts/` liegt nichts zu g2-b12, g2-b39, g2-b40, g2-b58 bis g2-b61 (per `ls` nachgesehen). Jeder
  bisherige Tuerme-Stand hat `points` an der Basis mit festem Gewicht 0,5 und kein `opp_points`; ob das hilft,
  schadet oder nichts tut, ist offen.
- **Am gemeinsamen Netz: nur die Gewichtung, nicht der Kopf.** Die Unsicherheits-Gewichtung (Kendall) hat dort
  nicht getragen (`PREREG_entity_value_target.md` par.10.32, zitiert nach Tuerme-Prereg par.5b: Punkte-Gewicht lief
  von 0,5 auf 7,03 in 4 Epochen, Wert-Brier R4/R5 und Policy schlechter). Ein Lauf des gemeinsamen Netzes OHNE die
  Koepfe (der urspruengliche g2-b12, "Abbau der Punkte-Koepfe M6") ist nie gebaut oder gelaufen (Tuerme-Prereg
  par.5b, "g2-b12, Herkunft").
- **Im Spiel wirken die Koepfe nicht:** die Suche liest sie in den g2-Arenen nicht (Tuerme-Prereg par.5b,
  "Ausgangslage": `MOSAIC_POINTS_UTILITY_W` 0, `score_utility_c` 0,0 in `models/g2-b28s1.spec.json`). Sie koennen
  nur ueber den Gradienten im Training wirken. Die Frage "nuetzlich oder Beiwerk" ist damit eine reine
  Trainingsfrage, und die drei Arme in par.2 sind ihre erste Messung.

## par.2 Die drei Arme, ausgehend von g2-b53 (registriert 2026-12-06, VOR Bau und Lauf; ZURUECKGESTELLT, Tuerme-Form)

- **Anlass (Nutzer 2026-12-06, nach der Frage, wo `points` und `opp_points` bei den Tuermen haengen):** *"dann
  formulieren wir b39 etwas um bzw. machen eine prereg daraus wenn nicht schon vorhanden. wir gehen von b53 aus:
  einmal point und opp head direkt an der basis, dann einmal beide am wert turm und als vergleich halt ohne alle
  diese hilfskoepfe. waere gute beschaeftigung fuer die zweitmaschine"*.
- **Ausgangslage (gelesen):** `points` sitzt an der geteilten Basis S1 vor beiden Fusionen
  (`engine/py/entity_towers_net.py:7-8`, `:242-250`), lernt in Phase 1 mit und ist in Phase 2 eingefroren (`:27`);
  `opp_points` gibt es im Bestand nicht (`:13`). Der Wert-Turm hat damit, anders als der Wert-Rumpf des gemeinsamen
  Netzes g2-b28, kein eigenes Punkte-Signal. Die Suche liest beide Koepfe in den g2-Arenen nicht (par.5b,
  "Ausgangslage"); sie wirken nur ueber den Gradienten.
- **Bezug: g2-b53** = g2-b35-Basis (`points` an der Basis, kein `opp_points`), Wert-Turm 128 kalt, 5e-05, bester
  Stand, nach A1 (par.10).
- **Drei Arme, je 2 Seeds, jeder mit eigener Phase 1, Phase 2 wie die Grundform (128 kalt, 5e-05), bester Stand,
  danach A1:**

  | Turm-Stand | nach A1 | Hilfskoepfe | Phase 1 | Bau |
  | --- | --- | --- | --- | --- |
  | g2-b39 (neu gefasst) | g2-b59 | `points` UND `opp_points` an der Basis | mit beiden Koepfen | gebaut (par.5b, Klasse `phase1_b39` / `phase1_b39_fixed`); Phase 2 auf 128 kalt umzustellen |
  | g2-b58 (neu) | g2-b60 | `points` UND `opp_points` am WERT-TURM (auf der Wert-Fusion), Basis ohne Hilfskoepfe | wie g2-b12 (dieselbe Phase 1 wird geteilt) | NICHT gebaut: Koepfe am Turm, Verlust in Phase 2, Export ohne die Ausgaenge |
  | g2-b12 (neu gefasst) | g2-b61 | KEINE (Basis lernt nur an der Policy) | `points_weight` 0 | gebaut (par.5b, Klasse `phase1_b12`); Phase 2 auf 128 kalt umzustellen |

  Kennungen g2-b58 bis g2-b61 vor der Vergabe gegriffen, ohne Treffer. Die fruehere Fassung von g2-b39 und g2-b12
  (Phase 2 `_p2row` auf Breite 512, Lesung gegen g2-b35, keine Arena; par.5b) ist damit ERSETZT; g2-b40 (Kendall
  allein) bleibt, wie es ist.
- **Paarungen und was sie trennen:** g2-b59 gegen g2-b61 = Hilfskoepfe an der Basis gegen keine; g2-b60 gegen
  g2-b61 = Hilfskoepfe am Wert-Turm gegen keine (gleiche Phase 1, also gleiche Basis und gleicher Policy-Turm);
  g2-b59 gegen g2-b53 = der `opp_points`-Kopf allein; g2-b61 gegen g2-b53 = der `points`-Kopf allein.

## par.3 Entscheidungsmetrik (ZURUECKGESTELLT, Tuerme-Form)

- **Entscheidungsmetrik (vor dem Lauf):** (1) Arena nach par.9 und par.10 gegen g2-b28sN, gepoolte Margin ueber
  80 Bloecke, z >= 2 traegt, z <= -2 verliert, je Runde und mit den sechs Standard-Kennzahlen; (2) offline
  gepaart auf dem Tessa-Val-Satz: Brier R3-R5 des Wert-Turms am besten Stand und Brier je Runde des Blattwerts nach
  A1; (3) `policy_val_loss` am Policy-besten Stand der Phase 1 gegen g2-b35, weil sich bei g2-b59 und g2-b61 die
  Basis und damit der Policy-Turm mitbewegt. Ein Arm, dessen Policy "schlechter" wird, traegt nicht, auch wenn der
  Wert gewinnt (wie par.5c).

## par.4 Vor dem Lauf zu entscheiden (OFFEN; ZURUECKGESTELLT, Tuerme-Form)

- **OFFEN, vor dem Lauf zu entscheiden:**
  - Verlustgewichte der Hilfskoepfe. Der Bezug g2-b53 sitzt auf g2-b35 mit FESTEM Punktegewicht 0,5; `phase1_b39`
    ist mit Kendall gebaut. Mit Kendall aenderten sich gegen g2-b53 zwei Dinge. Vorschlag des Koordinators: festes
    Gewicht 0,5 fuer beide Koepfe (Klasse `phase1_b39_fixed`), am Wert-Turm ebenso; das ist ein Handwert ohne
    eigene Messung fuer `opp_points` und braucht den Nutzer-Entscheid (par.5b, "Verlustgewichte").
  - Ob die Rundenbloecke von g2-b60 die Hilfskoepfe am Turm mitlesen (Vorschlag: nein, A1 unveraendert).
- **ENTSCHIEDEN (Nutzer 2026-12-08, auf "Dein Entscheid zu den Verlustgewichten ist offen"): *"ich wuerd hier
  autotunen."*** Die Hilfskoepfe bekommen gelernte Gewichte nach Kendall (im Training gebaut, `train.py:5180`,
  Rezeptklasse `phase1_b39`), kein festes 0,5; die Klasse `phase1_b39_fixed` entfaellt. Folge fuer die Lesung: gegen
  g2-b53 (festes Punktegewicht 0,5) aendern sich bei g2-b59 und g2-b60 zwei Dinge, Ort der Koepfe und
  Gewichtung; der saubere Vergleich laeuft deshalb zwischen den drei Armen (g2-b59, g2-b60, g2-b61), die gelernten
  Gewichte (`loss_log_vars` im Trainings-Log) werden mitberichtet. Offen bleibt der zweite Punkt (Rundenbloecke
  von g2-b60).

## par.5 Ort und Umfang des Laufs (ZURUECKGESTELLT, Tuerme-Form)

- **Ort des Laufs:** zweite Maschine, ab dem 2026-12-07 (Nutzer). Je Arm zwei Phasen-1-Trainings (g2-b58 teilt die
  von g2-b12), zwei Phasen-2-Trainings, zwei A1, eine Arena mit zwei Seeds.

- **REIHENFOLGE (Nutzer 2026-12-06, nach der Liste der offenen Nummern):** *"bevor wir die points und opps machen
  sollten wir b44 und b45 naeher anschauen. sonst bekommen wir evtl. andere ergebnisse"*. Die drei Arme laufen
  also NACH g2-b44 (der Wert darf gedaempft an die Basis) und g2-b45 (eigener oberster Rumpf-Block fuer den Wert,
  beide Tuerme-Prereg par.5c). Lesung des Koordinators: beide Arme aendern, was die Basis bzw. der Wert-Turm vom
  Wert-Verlust sieht; traegt einer davon, waere er die neue Grundform, und die Frage nach den Hilfskoepfen
  wuerde auf ihr gestellt statt auf g2-b53. Der Bezug in par.2 (g2-b53) ist damit VORLAEUFIG und wird nach den
  Ergebnissen von g2-b44 und g2-b45 bestaetigt oder ersetzt.

## par.6 Ergebnisse

Keine.

**ZURUECKGESTELLT (Nutzer 2026-12-08: *"stell alle zwei tuerme aeste zurueck"*).** Die Arme g2-b59 bis g2-b61
laufen nicht; Begruendung und Umfang in `PREREG_entity_shared_base_towers.md` par.13. Nichts gestrichen, nichts
geloescht.

## par.7 Offen: Messung am gemeinsamen Netz (NICHT registriert)

VORSCHLAG des Koordinators (2026-12-08), ausdruecklich OHNE Nutzer-Entscheid, ohne Kennung, nichts registriert,
nichts gebaut: Rezept von g2-b25 ohne die beiden Hilfskoepfe `points` und `opp_points` (Verlust beider Koepfe aus),
je 2 Seeds; offline gepaart gegen g2-b25 (Tessa-Val-Satz, Brier je Runde und `policy_val_loss`), Arena gegen g2-b28
(Bauform der festen Arm-Arenen gegen g2-b28sN). Kennung, Leseregel und Entscheidungsmetrik werden erst vergeben bzw.
registriert, wenn der Nutzer den Arm will.
