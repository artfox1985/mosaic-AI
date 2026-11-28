<!-- STATUS: UEBERHOLT | Frage: Spielt das PPO-Entity-Netz mit mittrainiertem Gewinn-Kopf IN der Suche (@400) gegen Tessa @400 mindestens gleichauf, und tragen angepasste Potential-Gewichte? | Beleg: Projekt am 2026-11-28 beendet (Nutzer); nur die Gewichtsfrage registriert (par.6.1, Rest-Margin-MSE -19,5 % mit Rundenprojektion), Stufe A nie gelaufen (par.7). -->
# Entity-Netz in der Suche: das Beste aus beiden Welten

## par.1 Auftrag

Nutzer 2026-11-28, Seitenast neben dem Abschluss der suchfreien Linie
(`PREREG_entity_closeout_arms.md`): *"Alternativer ast: suche ist wieder freigegeben, wie ist das
entity netz zu modifizieren damit wir uns das beste aus beiden Welten holen"*. Dazu: *"Die frage
ist ob du einen zweiten kritikerkopf implementiert fuer die gewinnwahrscheinlichkeit. Die
herumrechnerei mit der logitkurve haengt sonst wieder an einem umrechenfaktor. Rewards bleiben
weiter an einem Kritiker. Vielleicht sollten wir auch andenken, dass die rewards (Potential, nicht
die echten punkte) selbst gewichte sind und sich ueber die Suche anpassen."* Auftrag: *"Vorregistrieren
und die gewichtsfrage klaeren"*.

## par.2 Ausgangslage (geprueft 2026-11-28)

- **Die Suche kann das Entity-Netz laden:** gleiche Koepfe in gleicher Reihenfolge, per Name
  erkannt (`PREREG_entity_attention_architecture.md` par.3.3). Ueberwacht trainiert schlug es
  @400 das 2D-Netz (par.11) und lag kalt gegen Tessa 22:58 (par.12). Der PPO-Stand lief noch NIE
  in der Suche.
- **Der Gewinn-Kopf existiert, PPO trainiert ihn nicht.** Im Punkte-/Margin-Modus ist der Kritiker
  der Punkte-Kopf (Ausgang 3) plus der opp_points-Kopf (`tools/ppo/ppo_train.py:317-321`, Verlust
  `:849-854`). Der Wert-Kopf (Ausgang 1, WDL), den die Suche als Blattwert liest, bekommt keinen
  Verlust; der Rumpf hat sich seit dem ueberwachten Start ueber rund 4.000 Updates ohne ihn bewegt.
  Wie verstimmt er ist: `[UNGEPRUEFT]`, wird in A1 gemessen.
- Damit braucht der Vorschlag des Nutzers **keinen neuen Kopf** (Regel "keine neuen Koepfe" bleibt
  gewahrt): der WDL-Kopf wird zweiter Kritiker auf das Partie-Ergebnis, die Belohnungen bleiben am
  Punkte-Kritiker, und die Suche liest eine gelernte Gewinnwahrscheinlichkeit ohne Umrechenfaktor.
- **Potential heute:** feste Gewichte (Plattenfortschritt alpha 1, faellige Strafe, Huelle 0,25;
  `engine/src/batch_env.rs` `potential`, Rezept `models/ppo_entity.recipe.json`).
- Gemessene Rauschlage, die den Hebel begruendet: Ergebnis-SD 12,7 Punkte ueber 8 Welten derselben
  Stellung gegen einen Abstand bester/zweiter Kandidat von Median 4,5 Punkten (n 6.073 Stellungen,
  `PREREG_play_time_rollouts.md` par.8, M2 Seed 1).

## par.3 Gewichtsfrage (Offline, zuerst)

`tools/probes/potential_weight_fit.py`: u4374 gegen sich selbst ueber BatchEnv, Rezept-Temperaturen
(0,4 ausser Tiling, 1,0 im Tiling), 200 Paare (400 Partien), Seed 20266921, alle Entscheide
beider Sitze (Grundmenge = die Entscheide, an denen PPO Belohnung bekommt). Je Entscheid werden
die Potential-Bestandteile von Ziehendem und Gegner zerlegt (Plattenfortschritt mit alpha 1, 0,5
und 2, faellige Strafe, Huelle je Einheit, Rundenprojektion der Engine statt Strafe).

Ziele, Einheit Punkte ungeklemmt: Rest-Ertrag eigen (Endstand minus Stand jetzt) und Rest-Margin.
Modelle: **Bezug Rezept plus Konstante** (1, 1, 0,25, dazu je Runde eine angepasste Konstante),
daneben Rezept ohne Konstante, gegen lineare Anpassung je Runde (nur die Rezept-Terme; mit
Rundenprojektion statt Strafe; alle Terme). Fehlermass: MSE je Entscheid auf gehaltenen Partien
(5-fach nach Paaren), relative Aenderung gegen den Bezug mit 95-%-Intervall
per Block-Bootstrap (Bloecke zu 5 Paaren, 2.000 Ziehungen).

Was die Frage beantwortet und was nicht (`[HERLEITUNG]`): Potential-Formung aendert den optimalen
Zug nicht, nur die Varianz der Vorteile. Ein Potential, das den Rest-Ertrag besser vorhersagt,
laesst dem Kritiker weniger Rest und den Vorteilen weniger Rauschen. Ein Staerke-Beleg ist das
nicht; der kommt nur aus A3.

Die zweite Haelfte des Nutzer-Vorschlags, **Gewichte ueber die Suche**, folgt in A4: dieselbe
Anpassung mit dem Wurzelwert der Suche als Ziel statt des Endstands (wie Tessa ihren Prior an die
Suche zieht). Erst moeglich, wenn A2 laeuft.

## par.4 Stufe A

- **A1 Gewinn-Kopf mittrainieren:** `ppo_train.py` bekommt einen Schalter, der den WDL-Kopf auf
  das Partie-Ergebnis aus Sicht des Ziehenden trainiert (`pm.wdl_value_loss`, Gewicht als
  Schalter), zusaetzlich zum unveraenderten Punkte-Kritiker. **Ziel des WDL-Kopfs (Nutzer
  2026-11-28, nachgetragen vor jedem A1-Lauf):** nicht das nackte Endergebnis (Monte Carlo, bei
  12,7 Punkten Ergebnis-SD aus derselben Stellung maximal verrauscht), sondern der lambda-Ertrag
  mit dem Ergebnis als einziger Belohnung und dem eigenen WDL-Wert als Bootstrap
  (`pm.terminal_trajectory_gae`, `tools/ppo/ppo_math.py:102`, der fruehere Sieg-Modus), gleiche
  Spur je Sitz wie der Punkte-Kritiker. lambda wie der Punkte-Kritiker (0,95); traegt Arm L des
  Abschlusses (`PREREG_entity_closeout_arms.md`, lambda 0,8), dessen lambda. Einordnung
  `[HERLEITUNG]`: bei 18,8 eigenen Entscheiden je Runde (n 75.127 Entscheide, alle Phasen beider
  Sitze, par.6.1) zaehlt der echte Verlauf eine Runde weiter mit 0,95^18,8 = 0,38, zwei Runden
  weiter mit 0,15; das ist ein weicher Bootstrap-Horizont von gut einer Runde, wo Tessas Korpus
  hart nach zwei Runden abschneidet (`PREREG_bootstrap_horizon.md`, in dieser Sitzung nicht am
  Code nachgelesen). Vorher die Messung, wie verstimmt der
  Kopf auf u4374 ist (Brier und Kalibrierung auf den Partien aus par.3; Beifang der Sonde, falls
  der Kopf mitgeloggt wird, sonst ein eigener Durchlauf). Start ab dem besten Stand aus Phase 1
  des Abschlusses (C-Endstand oder ein tragender Arm), Budget wie dort (21.545 s Wanduhr);
  Potential-Gewichte nach par.5.
- **A2 Export und Ladeprobe:** ONNX-Export des A1-Endstands (`export_onnx.py`,
  TokensPlusFlat-Pfad), Laden mit `Net::load_auto`, Ausgaenge Wert fuer Wert gegen PyTorch auf
  festen Zustaenden. Ob der Export PPO-Checkpoints ohne Aenderung nimmt: `[UNGEPRUEFT]`.
- **A3 Arena:** A1-Endstand @400 gegen Tessa @400, gleiche Spec wie Tessa bis auf das Modell
  (Spec-Abweichungen werden vor dem Lauf hier eingetragen), 100 Paare = 200 Partien, fester
  Umfang, Seed 20266920, Blockgroesse 5, `--log-games`, sechs Standard-Kennzahlen. Einheit Punkte:
  eigene minus fremde je Partie, Block-SE ueber 20 Bloecke; dazu Siegquote.
  **Kontrolle:** derselbe Stand OHNE A1 (C-Endstand) ebenfalls @400 gegen Tessa, gleicher Seed:
  sonst ist nicht trennbar, ob der Gewinn-Kopf oder die Suche traegt.
- **A4 Gewichte ueber die Suche (beschreibend):** auf den A3-Partien die Potential-Bestandteile
  gegen den Wurzelwert der Suche regressieren; Vergleich mit den Endstand-Gewichten aus par.3.
- Alles exklusiv nach Phase 1 des Abschlusses; einzig die Sonde aus par.3 laeuft vorher als EIN
  CPU-Auftrag neben dem Training von Arm C (`docs/working_rules.md`, Auslastung), dessen
  Wanduhr dadurch als gebremst markiert wird.

## par.5 Leseregeln (vor den Laeufen festgelegt)

- **Gewichte (par.3):** angepasste Gewichte uebernimmt A1 nur, wenn ein angepasstes Modell auf dem
  Ziel Rest-Margin die MSE gegen den Bezug (Rezept plus Konstante je Runde) um mehr als 5 % senkt UND das obere Ende des
  95-%-Intervalls unter 0 liegt. Unter mehreren gilt das einfachste (wenigste Terme), das die
  Schwelle schafft. Sonst bleiben die Rezept-Gewichte. Warum der Bezug eine Konstante hat: sie
  aendert nur Belohnungen an Rundengrenzen und lernt der Kritiker sofort; ohne sie gewinnt jede
  Anpassung trivial (Rauchlauf 2026-11-28, 5 Paare: Rest-Ertrag eigen RMSE 44,2 ohne gegen 15,9
  mit Konstante). Nachgetragen nach dem Rauchlauf, vor dem Hauptlauf.
- **A3:** A1 @400 gegen Tessa @400 mit Margin >= 0 innerhalb 2 SE (gleichauf) oder darueber:
  Stufe B (Lernen von einer billigen gebuendelten Suche) wird die neue Linie. Klar darunter
  (< -2 SE): der Blattwert ist der Engpass; dann keine Stufe B, sondern Abschluss mit Befund.
- **A1 gegen Kontrolle:** A1 minus Kontrolle je Paar > +2 SE heisst, der Gewinn-Kopf traegt in
  der Suche; innerhalb 2 SE: die Suche traegt allein oder gar nicht.

## par.6 Ergebnisse

### par.6.1 Gewichtsfrage (2026-11-28)

Lauf `tools/probes/potential_weight_fit.py`, u4374 Selbstspiel, 200 Paare = 400 Partien, Seed
20266921, Rezept-Temperaturen; n = 75.127 Entscheide (Grundmenge alle Entscheide beider Sitze,
keine abgeschnittene Partie), Einheit Punkte ungeklemmt, Fehler auf gehaltenen Partien (5-fach),
Intervall per Block-Bootstrap (40 Bloecke zu 5 Paaren). Wanduhr 94,2 s, 2 Threads, neben dem
Training von Abschluss-Arm C (dessen Wanduhr um Update 4510 gebremst). Artefakt
`evaluations/artifacts/entity_search_hybrid/potential_weight_fit.json`.

Rest-Margin (Var 555,0 Punkte^2), relative MSE-Aenderung gegen den Bezug (Rezept plus Konstante je
Runde, RMSE 24,22):

| Modell | Terme | RMSE | MSE gegen Bezug, 95-%-Intervall |
| --- | --- | --- | --- |
| Rezept ohne Konstante | 3 fest | 24,31 | +0,7 % [+0,5, +0,8] |
| Rezept-Terme angepasst | 3 | 23,41 | **-6,6 %** [-9,1, -4,2] |
| Rundenprojektion statt Strafe | 3 | 21,73 | **-19,5 %** [-21,7, -17,4] |
| alle Terme | 6 | 21,67 | -20,0 % [-22,5, -17,6] |

RMSE je Runde (Bezug / Rundenprojektion): R1 25,8 / 25,8, R2 25,9 / 24,8, R3 24,6 / 22,5,
R4 22,9 / 18,6, R5 20,9 / 12,8. Der Gewinn liegt in den spaeten Runden; den Rest-Margin der
fruehen Runden sagt keiner der Terme vorher.

Angepasste Gewichte (Rezept-Terme, Rest-Margin, ganze Stichprobe), Runden 1-5: Platten -0,49 /
-0,48 / -0,11 / -0,20 / -0,37 (Rezept +1), Strafe 0,63 / 0,96 / 1,08 / 0,91 / 0,64 (Rezept 1),
Huelle -0,32 / 0,14 / -0,02 / 0,22 / 0,16 (Rezept 0,25).

**Lesung nach par.5:** beide 3-Term-Anpassungen erfuellen die Schwelle (mehr als 5 %, Intervall
unter 0). Die Regel waehlt das Modell mit den wenigsten Termen; fuer den Gleichstand bei gleicher
Termzahl legt sie nichts fest. Das ist eine Luecke der Vorregistrierung und wird NICHT nachtraeglich
entschieden, sondern dem Nutzer vorgelegt.

**Rueckwaerts-Pruefung, Konflikt:** die Rundenprojektion als Potential lief schon im Training und
verlor dort (`PREREG_ppo_entity_training.md` par.9.8: 40 Updates, -4,46 Punkte, SE 1,01, hoechste
Strafleiste). Bessere Vorhersage des Rest-Ertrags hat sich damit einmal NICHT in bessere
Spielstaerke uebersetzt. Ebenso widerspricht die Anpassung dem Plattenterm: als Vorhersager des
Rest-Margins bekommt er durchgehend ein NEGATIVES Gewicht, im Training aber gehoert er zum Arm, der
gewann (par.9.8, Huellen-Arm +1,48 Punkte). `[HERLEITUNG]`: das Potential wirkt in diesem Rezept
als Lenkung (welche Zuege frueh belohnt werden), nicht als Varianzsenkung; die MSE-Frage aus par.3
misst nur die zweite Rolle. Die Vorhersage-Guete ist deshalb kein Ersatz fuer einen Trainingsarm.

## par.7 Projektende (2026-11-28)

Nutzer 2026-11-28: *"Wir beenden das projekt nun."* Die Linie wird nicht weiter verfolgt; die Datei bleibt als Protokoll liegen. Registriert ist nur die Gewichtsfrage (par.6.1). Stufe A ist nie gelaufen; der Schalter `--potential-round-weights` in `tools/ppo/ppo_train.py` (Arm W, Gewichte je Runde mit Rundenprojektion) ist geschrieben, aber nie ausgefuehrt worden.
