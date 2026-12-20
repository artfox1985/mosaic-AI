<!-- STATUS: ENTSCHIEDEN | Frage: Bremst ein Lehrer-Ziel am Wert-Hauptkopf ab dem Brier-Minimum (Stufe 1 g2-b81, Stufe 2 g2-b82/g2-b83, Stufe 3 A1 g2-b84/g2-b85, Arenen t15/t16 gegen g2-b28) den Verfall des Werts, waehrend die Policy weiterlernt? | Beleg: Kein Arm traegt gegen g2-b28: Arena t15 (g2-b84, mu 0,0) -0,10 Punkte (z -0,16), t16 (g2-b85, mu 0,5) +0,08 (z 0,10), je 80 Bloecke (par.11). Die Offline-Schranke der Standwahl hob der Nutzer auf (par.10). Linie GESCHLOSSEN (Nutzer 2026-12-10); Stauchung an diesen Netzen entfaellt. -->
# Vorregistrierung: Lehrer-Ziel am Wert-Hauptkopf ab dem Brier-Minimum (Entity-Linie, Arme g2-b81 bis g2-b86)

Ausgelagert am 2026-12-08 aus `PREREG_entity_g2_window.md` par.5b (Absatz "g2-b81 bis g2-b85" samt g2-b86, Bau,
Standwahl, Befund und Entscheid, dazu die Zeile der Armtabelle); Praezedenz `PREREG_entity_shared_base_towers.md`
(Nutzer 2026-12-04: *"mach eine eigene prereg daraus. die stammdatei ist viel zu gross"*). Der Text ist woertlich
verschoben und nur in Absaetze gegliedert; neu sind dieser Vorspann, die Ueberschriften, der Nachtrag "GEBAUT" in
par.8 und par.9. Bezeichnungen wie im Herkunftstext: Absatzverweise ohne Datei ("Absatz "g2-b30"", "unten") meinen
`PREREG_entity_g2_window.md` par.5b bzw. diese Datei; "Tuerme-Prereg" ist `PREREG_entity_shared_base_towers.md`,
"Stammdatei" ist `PREREG_entity_search_generations.md`. Verweise in Code und Ketten auf "PREREG_entity_g2_window.md
par.5b" zu diesen Armen (z.B. "Bau (b)", "STANDWAHL ERSETZT", "g2-b86", "ENTSCHEID 2026-12-08") loesen sich ueber den
Zeiger dort hierher auf.

Nebenfrage (g2-b86, par.7): liegt das Brier-Minimum tiefer, wenn Stufe 1 mit kleiner Lernrate laeuft?

## par.1 Frage und Anlass

**g2-b81 bis g2-b85: Policy lernt weiter, der Wert haelt sich am Lehrer (registriert 2026-12-08, VOR Bau und Lauf).**
Nutzer 2026-12-08: *"die allgemeine frage ist wie wir nun den value head und die policy gemeinsam trainieren"*; auf
den Vorschlag des Koordinators (Lehrer-Ziel ab dem Brier-Minimum): *"dann waere es aber wirklich sinnvoll auch
zwischenstaende zu haben damit wir wirklich brierbest erwischen. das dann gepaart mit dem rundenbloecken und der
stauchung."*, dann *"Ja, registrieren"*.
- **Anlass (gemessen):** die Policy faellt bis Epoche 7, der Wert hat sein Brier-Minimum in Epoche 1 oder 2 und
  verfaellt danach (`PREREG_entity_g2_lambda_sweep.md` par.5: Auswendiglernen auf Partie-Ebene gestuetzt). g2-b28
  haelt deshalb BEIDE Koepfe auf Epoche 2. g2-b30 (Policy Epoche 7 auf Wert Epoche 2, zwei Netze, doppelte Inferenz)
  schlaegt g2-b28 gepoolt mit z +2,25 (Absatz "g2-b30", seit 2026-12-08 `PREREG_entity_g2_actor_critic.md`). Ausgeschieden sind: jede Partie seltener zeigen (g2-b31),
  mehr Suchwert im Ziel (lambda-Sweep), neuer Wertkopf auf spaetem Rumpf (g2-b10, g2-b26), getrennte Tuerme
  (zurueckgestellt 2026-12-08).
- **Frage:** laesst sich der Gewinn von g2-b30 in EIN Netz mit einfacher Inferenz holen, wenn der Wert-Hauptkopf ab
  seinem Brier-Minimum gegen einen festen Lehrer lernt statt gegen das harte Partie-Ende? HYPOTHESE, nicht
  gemessen: der Verfall haengt am FORM-Teil des Ziels (je Partie konstant und hart, Tuerme-Prereg par.5d); der
  Lehrer ersetzt nur diesen Teil, der Seiten-Teil (0,3 Ende plus 0,7 Suchwert) bleibt. Der Wert wird damit nicht
  besser als sein Lehrer; geprueft wird, ob er seinen Stand haelt, waehrend die Policy weiterlernt.

## par.2 Zeile der Armtabelle (aus `PREREG_entity_g2_window.md` par.5b)

| Arm | Was sich gegen g2-b01 aendert | Frage | Braucht vorher | Quelle |
| --- | --- | --- | --- | --- |
| g2-b81 bis g2-b85 | EIN gemeinsames Netz in drei Stufen: (1) g2-b81 = Rezept von g2-b25 ueber die ersten 3 Epochen mit Zwischenstaenden je Viertel-Epoche, (2) g2-b82 / g2-b83 = vom Brier-besten Zwischenstand weiter bis Epoche 8, Policy normal, Form-Ziel des Wert-Hauptkopfs vom Lehrer (derselbe Zwischenstand), mu 0,0 / 0,5, (3) g2-b84 / g2-b85 = A1 darauf | kann die Policy weiterlernen, ohne dass der Wert verfaellt, in EINEM Netz mit einfacher Inferenz (g2-b30 destilliert)? | beide Schalter gebaut (`--epoch-snapshots`, `--lr-schedule-start-epoch`), echter Lauf ungeprueft, 2 Seeds | par.5b, Absatz "g2-b81 bis g2-b85" |

## par.3 Registrierung der Stufen, Entscheidungsmetrik, Kosten

- **Stufe 1, g2-b81sN_p:** Rezept `models/entity_g2_b25.recipe.json` Klasse `base` (Warmstart g1-b58, lambda 0,3,
  q 0,25, ohne Traeger-Maske, Lernrate 5e-05, Cosine `lr_t_max` 12), aber nur 3 Epochen und mit Zwischenstaenden
  bei 1/4, 1/2 und 3/4 JEDER Epoche; mit den drei Epochenstaenden 12 Staende je Seed. Der Lauf ist ein neues
  Training, kein Nachlesen von g2-b25sN (ob das Training bei gleichem Seed bitgleich wiederholt, ist UNGEPRUEFT).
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
- **Kosten (HERLEITUNG aus Epochenzahlen, keine Laufzeit):** je Seed 3 Epochen Stufe 1 plus je mu-Stufe rund 5 bis
  7 Epochen Stufe 2, dazu je Stand ein A1 (g2-b75s1: 3.292 s, GEBREMST) und je Tag zwei Arenen.
- **Kennungen:** g2-b81 bis g2-b85, t15, t16 am 2026-12-08 frei (grep ueber `evaluations/`, `docs/`, `tools/`,
  `models/`; vergeben waren g2-b79, g2-b80, w10, w11).

## par.4 Standwahl-Regel der Stufe 1

- **Standwahl (Regel VOR dem Lauf):** je Seed der Stand mit dem kleinsten zeilengewichteten Brier ueber R3 bis R5
  auf dem Tessa-Val-Satz (`data/window_entity_g1_k12_val.txt`, n = 302.995 Wert-Zeilen ueber alle Runden,
  Grundmenge der Regel die Zeilen R3 bis R5, Einheit Brier des Hauptkopfs gegen den reinen Ausgang), dieselbe Regel
  wie bei g2-b67 / g2-b68 / g2-b45 (`tools/chains/entity_g2_b65_remote_pick.py`, `weighted_late_brier`). Liegt das
  Minimum am letzten Stand (Epoche 3), wird Stufe 1 um eine Epoche verlaengert, bevor gewaehlt wird.
- **STANDWAHL ERSETZT am 2026-12-08, bevor ein Stand von g2-b81 ausgewertet war** (Nutzer: *"kannst die briers
  ja auch gewichten nach der unsicherheit der runden"*, dann *"ja ersetze sie und verwende r3 bis r5 in der
  nebenspalte"*). Neue Regel fuer g2-b81 und g2-b86: je Seed der Stand mit der kleinsten Kennzahl
  Summe ueber R1 bis R5 von w_r mal Brier_r, mit w_r = 1 minus unerklaerter Varianzanteil der Runde r
  = 1 minus Brier_r(Referenz) / Brier_const_r. Brier_const_r ist der Brier der konstanten Prognose "mittlerer
  Ausgang der Runde" (`brier_const` aus `tools/checkpoint_val_eval.py`, `round_brier`). Die Gewichte sind FEST
  (nicht je Stand), Referenz ist der Hauptkopf von `g2-b25sN_p_ep2` je Seed auf dem Tessa-Val-Satz. Gelesen aus
  `evaluations/artifacts/b31_vs_b25_tessa_val_eval.json` (n je Runde 57.147 / 67.540 / 65.846 / 63.659 / 48.803
  Val-Zeilen, Einheit Brier, `brier_const` in jeder Runde 0,25): Brier s1 0,2424 / 0,2268 / 0,2046 / 0,1645 /
  0,0967, s2 0,2412 / 0,2265 / 0,2056 / 0,1661 / 0,0971; daraus w s1 0,030 / 0,093 / 0,182 / 0,342 / 0,613, w s2
  0,035 / 0,094 / 0,178 / 0,336 / 0,611 (Gewichte ohne Zeilenzahl, wie vom Nutzer angegeben). Die alte Regel
  (zeilengewichteter Brier R3 bis R5) wird als NEBENSPALTE berichtet, dazu der Brier je Runde und der Stand, den
  "alle Runden" und "nur R5" waehlen wuerden. Grenzen: die Regel gewichtet nach Vorhersagbarkeit, nicht nach
  Bedeutung im Spiel; als Auswahlregel ist sie nicht gegen die Arena geprueft, und bei Abstaenden von 0,001 bis
  0,002 sagt keine Kennzahl die Margin voraus (`PREREG_entity_value_metric_validation.md` par.7). Der Lesepunkt
  von g2-b86 gegen g2-b81 (unten) nutzt dieselbe Kennzahl, gepaart je Zustand mit denselben Gewichten. Rechnung
  im Auswahl-Werkzeug: GEBAUT, `tools/chains/entity_g2_stage1_pick.py` (druckt Gewichte, Brier je Runde, Regel und
  Nebenspalten). Probe an den acht Epochenstaenden von g2-b25s1
  (`evaluations/artifacts/lambda_sweep_g2-b25s1_epochs_val_eval.json`, Tessa-Val-Satz): Regel, R3 bis R5 und
  "alle Runden" waehlen Epoche 2 (gewichtet 0,18107), "nur R5" waehlt Epoche 4. Dabei gelesen: der Brier in R5
  bleibt ueber alle acht Epochen bei 0,0960 bis 0,0998 (kein Verfall), der Verfall sitzt in R2 bis R4 (R3 von
  0,2046 auf 0,2168, R4 von 0,1645 auf 0,1739, Epoche 2 gegen 8; ein Seed, Punktwerte ohne Intervall).

## par.5 Bau der Schalter (a) bis (c)

- **Bau, Stand 2026-12-08 (VOR dem Lauf):**
  - **(a) Zwischenstaende je Epoche: GEBAUT.** Neuer Schalter `--epoch-snapshots` in `train.py` (Anteile in (0, 1);
    Dateien `alphazero_<name>_e<E>p<NN>.pth`, fuer Epoche 1 dieselben Namen wie `--first-epoch-snapshots`, beide
    Schalter schliessen sich aus; zusaetzliches Feld `snapshot_epoch`; ueber Rezept setzbar, steht in Manifest und
    Fingerabdruck). Ohne den Schalter ist der Bestandspfad unveraendert (Diff vom Koordinator gelesen). Tests
    `test_epoch_snapshots` und `test_epoch_snapshots_parser_and_train_signature` (jetzt Faelle von `TrainChecks.test_snapshots`) in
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

## par.6 Ergebnisse Stufe 1: Standwahl g2-b81

- **Standwahl g2-b81 Seed 1 (2026-12-08):** gewaehlt Epoche 2 (K = 2), gewichtete Kennzahl 0,18112; Nachbarn
  e2p25 0,18231, e2p75 0,18239, ep3 0,18186, ep1 0,18374. Die Nebenspalten R3 bis R5 (0,16087) und alle Runden
  (0,19079) waehlen denselben Stand, nur R5 allein waehlt ep3 (0,09614). Grundmenge: 12 Staende von g2-b81s1_p auf
  dem Tessa-Val-Satz, Einheit Brier; Artefakt `evaluations/artifacts/stage1_val_eval_g2-b81s1.json`, Rechnung
  `tools/chains/entity_g2_stage1_pick.py`.
- **Standwahl g2-b81 Seed 2 (2026-12-08): NICHT EINDEUTIG; ENTSCHIEDEN vom Nutzer am selben Tag: *"Epoche 3"* (K = 3, Stufe 2 mit 5 Epochen).** Die Regel waehlt e3p75
  (Epoche 3 bei 0,75; 0,18068), dicht gefolgt von ep3 0,18077, e3p25 0,18082, ep2 0,18141, ep1 0,18214. Nebenspalten:
  R3 bis R5 waehlt e3p25 (0,16123), alle Runden ep3 (0,19099), nur R5 e3p75 (0,09562). Gleiche Grundmenge und
  Einheit wie Seed 1, Artefakt `evaluations/artifacts/stage1_val_eval_g2-b81s2.json`. Drei Punkte, die die
  Registrierung nicht deckt: (1) das Minimum liegt am vorletzten Stand, 0,00009 vor dem letzten, also praktisch am
  Ende, ohne dass die Verlaengerungsregel woertlich greift; (2) ein Bruchteil-Stand passt nicht zu
  `--lr-schedule-start-epoch K` (ganzzahlig); (3) die Seeds waehlen verschiedene Staende (Seed 1 Epoche 2). Die
  Unterschiede zwischen den Staenden ab Epoche 1 liegen unter 0,0015; ein Konfidenzintervall dazu ist NICHT
  gerechnet. Die registrierte Verlaengerung um eine Epoche ist so, wie gebaut, NICHT ausfuehrbar: `train.py`
  entfernt den Resume-Stand am Laufende (`--resume --epochs 4` brach am 2026-12-08 mit "kein Zwischenstand" ab,
  nichts geschrieben). Das trifft auch die Verlaengerungsregel von g2-b86.
- **Dieselbe Kennzahl auf EIGENEN Partien (2026-12-08, Kalibrierungs-Sitzung, am Artefakt nachgelesen):**
  g2-b28s1 auf den 1.500 Partien seines Self-Plays in Arena-Form (305.310 Zeilen, n je Runde 58.676 / 66.019 /
  66.218 / 64.041 / 50.356, Einheit Zeile): Brier R1 bis R5 0,2480 / 0,2409 / 0,2150 / 0,1758 / 0,1136, Konstante
  0,2500 je Runde, erklaerter Anteil 0,008 / 0,036 / 0,140 / 0,297 / 0,545. Gegen die Tessa-Gewichte von Seed 1
  (0,030 / 0,093 / 0,182 / 0,342 / 0,613) in jeder Runde kleiner, gleiche Reihenfolge. Artefakt
  `evaluations/artifacts/leaf_value_round_scale_dump_eval_g2-b28s1_arenaform.json` (2.251 s GEBREMST, 2 Threads).
  Die Standwahl-Gewichte bleiben die registrierten vom Tessa-Val-Satz; Seed 2 folgt.

## par.7 Nebenarm g2-b86: Stufe 1 mit kleiner Lernrate

- **g2-b86: Stufe 1 mit kleiner Lernrate (registriert 2026-12-08 VOR dem Lauf; Nutzer: *"eigentlich wuerd ich
  die kleinere lernrate bis zum brier minimum verwenden und dann weiter mit der normalen lernrate"*, dann *"ja,
  b86 registrieren und nach b81 starten"*).** Frage: liegt das Brier-Minimum des Wert-Hauptkopfs TIEFER, wenn das
  Netz bis dorthin langsamer lernt, oder kommt es nur spaeter? Aufbau: wie g2-b81sN_p (Rezept
  `models/entity_g2_b25.recipe.json` Klasse `base`, ohne Traeger-Maske, Warmstart g1-b58), aber `--lr 1.5e-05
  --lr-schedule none` (konstant) und 4 Epochen, Zwischenstaende `--epoch-snapshots 0.25,0.5,0.75` (16 Staende je
  Seed), 2 Seeds, Name `g2-b86sN_p`. Die 1,5e-05 sind aus der Tuerme-Bauform uebernommen (g2-b65 / g2-b44), fuer
  das gemeinsame Netz NICHT gemessen; ein Lernraten-Vergleich am gemeinsamen Netz ist in g2-Fenster, lambda-Sweep,
  Wertziel-Prereg und Stammdatei nicht zu finden (Grep nach "Lernrate", 2026-12-08). Lesepunkt (vor dem Lauf
  festgelegt): je Seed der Stand mit dem kleinsten zeilengewichteten Brier R3 bis R5 auf dem Tessa-Val-Satz
  (dieselbe Regel und derselbe Satz wie bei g2-b81, n 302.995 Wert-Zeilen gesamt), gepaart gegen den besten Stand
  von g2-b81sN, Brier je Zustand, KI 95 Prozent aus 1.000 Datei-Ziehungen. BESSER = Differenz in beiden Seeds mit
  KI ohne Null zugunsten g2-b86; dann wird g2-b86 Ausgangsstand und Lehrer der Stufen 2 und 3 (normaler Plan ab
  dort, Lehrer-Ziel, A1, Arena gegen g2-b28; Kennungen bei der Registrierung dieser Stufen). Sonst bleibt g2-b81
  der Ausgangsstand. Liegt das Minimum von g2-b86 am letzten Stand, wird der Lauf um eine Epoche verlaengert (wie
  bei g2-b81). Mitgelesen ohne Verdikt: `policy_val_loss` am gewaehlten Stand gegen g2-b81 (die Policy lernt in
  Stufe 1 langsamer). UNGEPRUEFT: wie der Sprung von 1,5e-05 auf den normalen Plan in Stufe 2 auf den Wert wirkt.
  Kennung g2-b86 am 2026-12-08 gegriffen, ohne Treffer ausser dem Vermerk "naechste freie" in STATUS.
  NACHTRAG 2026-12-08 (nach der Registrierung nachgelesen): in der Tuerme-Bauform war die kleine Lernrate der
  schlechteste Arm der Reihe (g2-b54: Wert-Turm durchgehend 1,5e-05, plus A1, Arena t4 gegen g2-b28 gepoolt -6,95,
  SE 0,73, z -9,47, 80 Bloecke; Bezug g2-b53 -5,67; `PREREG_entity_shared_base_towers.md`, "ERGEBNIS g2-b54").
  Andere Frage (dort nur der Wert-Turm und ueber den ganzen Lauf, hier das ganze Netz bis zum Brier-Minimum),
  aber ein Signal GEGEN die Hypothese. Dem Nutzer am selben Tag gemeldet; der Arm laeuft, weil er am
  Offline-Lesepunkt endet.
- **g2-b86 Seed 1 (2026-12-08): NICHT BESSER, damit ist der Lesepunkt entschieden.** Bester Stand e4p50 mit
  gewichteter Kennzahl 0,18157 gegen 0,18112 am besten Stand von g2-b81s1 (ep2); gleiche Grundmenge (16 bzw. 12
  Staende auf dem Tessa-Val-Satz, dieselben Zeilen, feste Gewichte von Seed 1), Einheit Brier. Die Punktdifferenz
  (+0,00045) zeigt GEGEN g2-b86; ein Intervall ohne Null zugunsten von g2-b86 ist damit in Seed 1 ausgeschlossen,
  und die Regel verlangt es in beiden Seeds. g2-b81 bleibt Ausgangsstand. `policy_val_loss` am gewaehlten Stand
  1,3257 (g2-b86) gegen 1,3166 (g2-b81). Das Minimum von g2-b86 liegt nicht am letzten Stand (ep4 0,18197).
  Artefakt `evaluations/artifacts/stage1_val_eval_g2-b86s1.json`. Seed 2 laeuft zu Ende und wird nur noch
  nachgetragen; das gepaarte Intervall ist NICHT gerechnet.

## par.8 Befund und Entscheid: Verlust ueber die ganze Lehrer-Verteilung

- **STUFE 2 ANGEHALTEN, BEFUND am 2026-12-08 vor dem Start von g2-b82/g2-b83:** das Lehrer-Ziel am Hauptkopf
  traegt nur die FORM innerhalb der eingetretenen Seite, nicht die Seite selbst. Pruefstelle: der Verlust zerlegt
  in einen Seiten-Term gegen s = lam * y + (1 - lam) * p_root (`engine/py/margin_dist.py:263-268`) und einen
  Form-Term, dessen Ziel `teacher_form_target` auf die realisierte Seite beschnitten ist
  (`engine/py/margin_dist.py:273-283`); `train.py:1183-1198` reicht `form_teacher=` in genau diesen Verlust. Die
  Wahrscheinlichkeit, mit der der Lehrer die andere Seite sieht, kommt beim Schueler also nicht an; die Seite
  lernt er weiter gegen das harte Ergebnis mit p_root. Der Brier haengt aber an der Seite. Der Arm wie registriert
  prueft die Hypothese (Lehrer bremst den Brier-Verfall) darum nur ueber die Form. Offen, Nutzer-Entscheid: Stufe 2
  wie registriert laufen lassen, oder vorher einen Verlust ueber die ganze Lehrer-Verteilung bauen (Aenderung in
  `train.py` und `engine/py`, erst nach dem letzten Trainingsstart der Kette g2-b86). Dieselbe Beschneidung war
  der Grund fuer die Korrektur an g2-b87 (`PREREG_entity_round_result_heads.md` par.11).
  **ENTSCHEID (Nutzer 2026-12-08: *"Ja, erst bauen"*), registriert VOR dem Bau:** g2-b82/g2-b83 laufen mit einem
  Verlust ueber die GANZE Lehrer-Verteilung. Bauform (Wahl des Koordinators, nicht des Nutzers): neuer Schalter
  `--margin-form-teacher-scope full` (Default `form` = Bestand, bitgleich); bei `full` ist der Verlust je Zeile
  mu * Bestandsverlust (Seiten-Term plus Form-Term ohne Lehrer) + (1 - mu) * Kreuzentropie ueber alle Bereiche
  gegen die unbeschnittene Lehrer-Verteilung. mu = 1 ist damit der Bestand, mu = 0 reine Lehrer-Verteilung ohne
  Partie-Ergebnis und ohne p_root. Zeilen ohne gueltigen Lehrer-Eintrag bekommen den Bestandsverlust. Sonst
  bleibt alles wie registriert (mu 0,0 fuer g2-b82, 0,5 fuer g2-b83, Lehrer = gewaehlter Stand, Quelle `same`,
  Ausgang `main`, Epochen 8 minus K). Gebaut wird erst, wenn die Kette g2-b86 ihr letztes Training gestartet hat
  (sie importiert den Arbeitsbaum frisch). Pflicht-Tests: `form` bitgleich zum Bestand; `full` mit mu = 1 gleich
  dem Bestand; `full` mit mu = 0 hat Gradient 0, wenn der Schueler die Lehrer-Verteilung ausgibt.
- **GEBAUT: `--margin-form-teacher-scope` (Nachtrag bei der Auslagerung; Fundstellen per grep geprueft am
  2026-12-08):** `engine/py/margin_dist.py` (`FORM_TEACHER_SCOPES = ("form", "full")` Zeile 62,
  `_check_form_teacher_scope` Zeile 65, Zweig `form_teacher_scope == "full"` in `margin_dist_decomposed_ce` Zeile
  296), `train.py` (Flag `--margin-form-teacher-scope` Zeile 5325, in den Verlust gereicht Zeile 1193-1210), Tests in
  `tools/tests/test_towers_value_arms.py` (Abschnitt ab Zeile 410); 83 Tests in beiden Modulen gruen (Angabe des
  Koordinators, bei der Auslagerung nicht selbst gelaufen). Kette `tools/chains/entity_g2_b82_b83_stage2.ps1` (setzt
  `--margin-form-teacher-scope full`).
- **Erster echter Lauf, ZWISCHENSTAND, kein Ergebnis:** g2-b82s1_p gestartet 2026-12-08. Manifest
  `models/manifest_train_g2-b82s1_p_20261208_181353.json` (nachgelesen): `load` und `margin_form_teacher`
  g2-b81s1_p_ep2, `margin_form_teacher_mu` 0,0, `margin_form_teacher_scope` full, `lr_schedule_start_epoch` 2,
  `epochs` 6, `lr_t_max` 12, `lr` 5e-05. Epoche 1 des Laufs (= Epoche 3 des Plans): Start-LR 4,665e-05 (nachgerechnet:
  5e-05 mal 0,5 mal (1 + cos(pi mal 2 / 12)) = 4,665e-05), Wert-Brier auf dem eigenen Val-Satz 0,1849 (Lehrer 0,18475,
  ungebremst nach Epoche 3 0,18591), 36,7 min je Epoche, GEBREMST. Brier und Laufzeit: Angabe des Koordinators, Log
  bei der Auslagerung nicht nachgelesen.

## par.9 Stand

Abgeleitet nur aus dem Text oben (Stand 2026-12-08):

- **Stufe 1 entschieden:** Ausgangsstand und Lehrer je Seed g2-b81s1 Epoche 2 (K = 2) und g2-b81s2 Epoche 3 (K = 3,
  Nutzer-Entscheid), par.6.
- **g2-b86:** Lesepunkt mit Seed 1 entschieden (NICHT BESSER, g2-b81 bleibt Ausgangsstand); das gepaarte Intervall
  ist nicht gerechnet (par.7). Seed 2 ist ABGEBROCHEN (2026-12-08 abends, in Epoche 4): unter `models/` liegen 15
  von 16 Staenden (`_e1p25` bis `_e4p75`, darunter `_ep1` bis `_ep3`) und `alphazero_g2-b86s2_p_resume.pth`, `_ep4`
  fehlt; nicht ausgewertet (kein `stage1_val_eval_g2-b86s2.json`). Seed 2 bleibt ein Nachtrag ohne Einfluss auf
  den Lesepunkt.
- **Stufe 2 GESTOPPT nach Epoche 4 von g2-b82s1_p (2026-12-08 abends, Maschine vom Nutzer gebraucht), kein
  Ergebnis.** Verlust ueber die ganze Lehrer-Verteilung (par.8). Unter `models/` liegen
  `alphazero_g2-b82s1_p_ep1.pth` bis `_ep4.pth` und `alphazero_g2-b82s1_p_resume.pth` (gezaehlt am 2026-12-08);
  von 6 Epochen fehlen 5 und 6. g2-b83s1_p und Stufe 2 von Seed 2 sind nicht gestartet (keine Dateien `g2-b83*`,
  `g2-b82s2*`). Wert-Brier auf dem eigenen Val-Satz je Epoche des Laufs 0,1849 / nicht gelesen / 0,1854 / 0,1850
  gegen Lehrer 0,18475 (Angabe der Vorsitzung aus dem Lauf-Log; das Log liegt nicht im Baum, hier NICHT
  nachgelesen; Einheit Brier, Grundmenge eigener Val-Satz des Laufs, n nicht genannt).
- **RESUME-BEFUND (Baufehler, am Code gelesen 2026-12-08): Stufe 2 ist wie gebaut nicht fortsetzbar.** `--resume`
  zusammen mit `--lr-schedule-start-epoch K` lehnt `lr_schedule_start_epoch_error` ab (`train.py:839-841`); ohne
  das Flag bricht `check_resume_fingerprint` ab (`train.py:3673`), weil der Knopf bei K > 0 im Fingerabdruck steht
  (`train.py:2227-2228`, `3623`). Der Resume-Stand traegt den Plan-Zustand selbst (`lr_scheduler_state`,
  `train.py:4174`; geladen `3684-3685`, nach dem Optimierer-Zustand `3675`). Bau vor der Fortsetzung: Sperre
  aufheben, Test fuer die Reihenfolge Optimierer- und Plan-Zustand (Lernrate der ersten Epoche nach dem Resume
  gleich der eines durchgehenden Laufs). HERLEITUNG, nicht gelaufen: der mit Versatz gebaute Plan wird beim Resume
  von beiden geladenen Zustaenden ueberschrieben, die Aufhebung der Sperre reicht dann aus. UNGEPRUEFT: ob der
  Verlust mit `--margin-form-teacher-scope full` unter Resume bitgleich weiterlaeuft.
  **GEBAUT 2026-12-09:** die Sperre in `lr_schedule_start_epoch_error` ist entfernt (`train.py`, Funktion ab Zeile
  822; der Parameter `resume` bleibt in der Signatur). Test `test_resume_continues_offset_plan`
  (`tools/tests/test_towers_value_arms.py`, Klasse `LrScheduleStartEpoch`): K = 2, T_max 8, nach 3 Epochen
  Optimierer- und Plan-Zustand gespeichert, mit demselben K neu gebaut und in der Reihenfolge von `train()`
  geladen; die restlichen 3 Epochen haben in allen drei Parametergruppen die Lernraten des ununterbrochenen
  Laufs (relativ 1e-12). Gelaufen: `test_towers_value_arms` 71 Tests OK, `test_train_manifest_flags` 13 OK. Ein
  abweichendes K beim Fortsetzen faengt weiter der Fingerabdruck ab (nicht eigens getestet). WEITER UNGEPRUEFT:
  ein echter Lauf mit `--resume` (bitgleiche Fortsetzung des `full`-Verlusts); der abgebrochene g2-b82s1_p der
  Hauptmaschine wird NICHT fortgesetzt, solange der Nutzer das nicht anweist. Die Verlaengerungsregel (unten)
  bleibt davon unberuehrt nicht ausfuehrbar.
- **Offen:** Stufe 3 (A1, g2-b84/g2-b85) und die Arenen t15/t16 gegen g2-b28 (par.3); Stauchung bedingt auf
  `PREREG_entity_value_metric_validation.md` par.7f (par.3); dieselbe Kennzahl auf eigenen Partien fuer Seed 2
  (par.6).
- **VERLAGERUNG AUF DIE ZWEITE MASCHINE, vorbereitet 2026-12-08, NICHTS gelaufen (Nutzer: *"mach stufe 2 und
  g2-b07 bereit fuer die zweitmaschine"*, zu Stufe 3 und den Arenen: *"bereite das auch gleich vor in der
  anweisung"*).** Anweisung `tools/chains/entity_g2_stage2_stage3_remote.md`: Stufe 2 beider Seeds ueber
  `tools/chains/entity_g2_b82_b83_stage2.ps1`, Standwahl, Stufe 3 ueber die neue Kette
  `tools/chains/entity_g2_stage3_a1.ps1` (A1 in der Bauform von `entity_g2_b28_remote.ps1:36` auf einem
  Epochenstand der Stufe 2, Export, Paritaet, Spec; UNGELAUFEN), Arenen t15 / t16. Vorbedingung drueben: der Klon
  enthaelt `01c7e0b5`, das Wheel bleibt `f93cfbe4` (ob Training, A1 und Paritaet des neuen Git-Stands mit diesem
  Wheel laufen, ist UNGEPRUEFT). Festlegungen des Koordinators dazu, VOR dem Lauf, Widerspruch des Nutzers moeglich:
  - **NEUSTART VON g2-b82s1 NICHT FREIGEGEBEN (Nutzer 2026-12-08: *"ich hab den neustart weder hier noch auf der
    zweitmaschine freigegeben"*; zuvor *"machen wir auch nicht"*).** Der folgende Punkt war eine Festlegung des
    Koordinators ohne Nutzer-Bestaetigung. Die zweite Maschine hat sie trotzdem ausgefuehrt: laut
    Verbindungssitzung laeuft g2-b82s1_p dort seit 22:54 von vorn (Epoche 3 um 23:13; aus Dateizeiten, nicht aus
    dem Log). Zur Reihenfolge sagte der Nutzer *"stufe 2/3 und b07 laeuft schon in der kette. danach kommt b87s3"*;
    das ist KEINE Freigabe des Neustarts. NACHTRAEGLICH HINGENOMMEN (Nutzer, uebermittelt von der
    Verbindungssitzung: *"lass ihn durchlaufen."*): der Lauf laeuft weiter, die Kette bleibt wie in den Anweisungen. Zwei Zwischenvermerke des Koordinators ("angehalten" in Commit `be26f1cb`, danach "bestaetigt") waren
    Fehllesungen.
  - **g2-b82s1_p laeuft drueben von vorn** (par.5 (b): "ein abgebrochener Stufe-2-Lauf startet von vorn"); der
    abgebrochene Lauf der Hauptmaschine (4 Epochen) wird damit nicht fortgesetzt und nicht ausgewertet. Seine Dateien
    bleiben liegen, bis der Nutzer sie pfadgenau zum Loeschen freigibt; vor dem Holen der neuen Staende gleichen
    Namens muss das entschieden sein. Der Resume-Bau (oben) bleibt als Korrektur offen, haelt die Kette aber nicht auf.
  - **Standwahl Stufe 3, Auslegung von par.3:** "Brier R3 bis R5" = zeilengewichteter Brier des Hauptkopfs ueber R3
    bis R5 auf dem Tessa-Val-Satz (n = 178.308 Zeilen = 65.846 + 63.659 + 48.803, Grundmenge Val-Zeilen R3 bis R5,
    Einheit Brier; Spalte "R3-R5" von `tools/chains/entity_g2_stage1_pick.py`), fuer Lehrer und Epochenstaende aus
    DERSELBEN Auswertung. Lehrer-Werte: Seed 1 (`g2-b81s1_p_ep2`) 0,16087 (par.6), Seed 2 (`g2-b81s2_p_ep3`) 0,16141
    (nachgerechnet am 2026-12-08 aus `evaluations/artifacts/stage1_val_eval_g2-b81s2.json`). "Kleinste
    `policy_val_loss`" = aus der `epoch_history` des Stufe-2-Laufs (eigener Val-Split, 40 Dateien), wie bei der
    Epochenwahl von g2-b25 (`tools/chains/entity_g2_b28_remote.ps1:23-26`).
- **Verlaengerungsregel NICHT AUSFUEHRBAR:** die in par.4 und par.7 registrierte "Verlaengerung um eine Epoche"
  setzt einen Resume-Stand nach dem regulaeren Laufende voraus; `train.py` loescht ihn dort (`train.py:4787-4793`,
  Schritt "Zwischenstand loeschen"). Beobachtet in par.6, Seed 2. Ob die Regel ersetzt oder gestrichen wird, ist
  nicht entschieden.
- **UNGEPRUEFT laut Text:** Bitgleichheit der Wiederholung von g2-b25 (par.3), ob der frisch startende Optimierer in
  Stufe 2 eine Rolle spielt (par.5), Wirkung des Lernraten-Sprungs nach g2-b86 (par.7).

## par.10 Ergebnis Stufe 2 und Standwahl fuer Stufe 3 (2026-12-09)

Gelaufen auf der zweiten Maschine nach `tools/chains/entity_g2_stage2_stage3_remote.md`; Bericht
`tools/chains/entity_g2_stage2_stage3_report.md` (hashgleich geholt von der Verbindungssitzung). Der Neustart von
g2-b82s1_p war vorher nicht freigegeben und ist nachtraeglich hingenommen (par.9).

- **Stufe 2, vier Laeufe (Angaben des Berichts, nicht nachgeprueft):** g2-b82s1_p und g2-b83s1_p je 6 Epochen ab
  `g2-b81s1_p_ep2` (Cosine ab Epoche 3, Start-LR 4,665e-05), g2-b82s2_p und g2-b83s2_p je 5 Epochen ab
  `g2-b81s2_p_ep3` (ab Epoche 4, 4,268e-05); Cache-Schluessel `ff513b06368d` bestaetigt; Manifest-Pruefung OK.
  Laufzeit 2.254,6 / 2.094,8 / 1.878,3 / 1.820,6 s Wanduhr, 16 Threads, Nebenlast laut Bericht keine. Im eigenen
  Val-Split faellt `policy_val_loss` in allen vier Laeufen weiter (Seed 1 von 1,287 auf 1,273 / 1,274, Seed 2 von
  1,284 / 1,285 auf 1,272 / 1,273 im Minimum), `value_val_brier` steigt leicht (0,1849 auf 0,1858 bei g2-b82s1,
  0,1845 auf 0,1852 bei g2-b83s1).
- **Standwahl, vom Koordinator NACHGERECHNET** an `evaluations/artifacts/stage3_val_eval_g2-b8{2,3}s{1,2}.json`
  (Feld `round_brier.all`, zeilengewichtet ueber R3 bis R5; Grundmenge Tessa-Val-Satz, n = 178.308 Zeilen je Stand,
  Einheit Brier). Lehrer-Kontrolle: 0,160870 (Seed 1) und 0,161406 (Seed 2), Schranke S = Lehrer + 0,0005:

  | Lauf | S | ep1 | ep2 | ep3 | ep4 | ep5 | ep6 |
  |---|---|---|---|---|---|---|---|
  | g2-b82s1_p (mu 0,0) | 0,161370 | 0,161765 | 0,162251 | 0,162086 | 0,161692 | 0,162113 | 0,162426 |
  | g2-b83s1_p (mu 0,5) | 0,161370 | **0,161088** | 0,161530 | 0,161446 | **0,160538** | **0,161124** | 0,161646 |
  | g2-b82s2_p (mu 0,0) | 0,161906 | 0,162464 | 0,162514 | 0,162071 | 0,162911 | 0,162949 | |
  | g2-b83s2_p (mu 0,5) | 0,161906 | 0,162259 | 0,162812 | 0,162459 | 0,163034 | 0,163462 | |

  Fett = unter der Schranke. Die Zahlen stimmen mit dem Bericht in allen Stellen ueberein.
- **Wahl nach der Regel aus par.9:** g2-b83s1_p Epoche 5 (kleinste `policy_val_loss` unter den zulaessigen, 1,27415
  laut Bericht). Fuer g2-b82s1_p, g2-b82s2_p und g2-b83s2_p ist KEINE Epoche zulaessig: kein A1, keine Arena.
- **Lesung (Koordinator):** die Frage der Prereg ("bremst das Lehrer-Ziel den Verfall des Werts, waehrend die
  Policy weiterlernt") ist offline fuer mu 0,0 in beiden Seeds mit NEIN beantwortet: schon die erste Epoche liegt
  ueber der Schranke. Fuer mu 0,5 haelt es Seed 1 in drei von sechs Epochen, Seed 2 in keiner. Der beste Abstand
  zur Schranke ausserhalb von g2-b83s1 ist +0,00017 (g2-b82s2 Epoche 3). Wie viel davon Seed-Streuung ist, ist
  nicht gemessen (kein gepaartes Intervall gerechnet).
- **Folgen:** g2-b84 und Arena t15 entfallen ganz. g2-b85 und Arena t16 gibt es nur fuer Seed 1; die gepoolte
  Lesung ueber 80 Bloecke (par.3) ist damit fuer t16 nicht ausfuehrbar, ein einzelner Seed entscheidet den Arm
  nicht. Nutzer laut Bericht: A1 g2-b85s1 und t16 Seed 1 bleiben OFFEN, nicht gestrichen, g2-b07 wird vorgezogen.
- **A1 g2-b85s1 zuerst ABGEBROCHEN** ("epochs: Rezept 8, Manifest 6"): `round_block_probe.py` pruefte die
  Epochenzahl der Basis gegen das Rezept. Behoben von der Verbindungssitzung mit dem Schalter `--base-epochs`
  (Commit `68a7bac3`; laut ihr `test_round_block_probe` 23 Tests OK und an drei echten Manifesten gegengeprueft,
  vom Koordinator nur der Diff gelesen). Der Fehler lag in der ungelaufenen Kette `entity_g2_stage3_a1.ps1`.
- **NUTZER-ENTSCHEID 2026-12-09, hebt die Brier-Schranke der Standwahl auf: *"offline ist es nichts wert.
  insbesondere wenn die policy steigt. t15 und t16 laufen"*.** Beide Arenen laufen mit beiden Seeds; die Punkte
  "Folgen" und "Wahl" oben (Fall 5: kein A1, keine Arena) gelten damit nicht mehr, die Tabelle bleibt als Messung
  stehen. Entschieden wird wie in par.3 registriert in der Arena, gepoolt ueber 80 Bloecke.
- **BASIS-EPOCHEN, VOR dem A1 festgelegt (Vorschlag des Koordinators, Nutzer 2026-12-09: *"ja mach das"*):** die
  Epoche mit der kleinsten `policy_val_loss` des Laufs, also dieselbe Regel ohne Schranke: g2-b82s1_p ep6 (1,27341), g2-b82s2_p ep4 (1,27213), g2-b83s2_p ep4 (1,27279);
  g2-b83s1_p bleibt ep5 (1,27415). Werte aus der `epoch_history` laut Bericht. Daraus: g2-b84s1 auf
  `g2-b82s1_p_ep6`, g2-b84s2 auf `g2-b82s2_p_ep4`, g2-b85s1 auf `g2-b83s1_p_ep5`, g2-b85s2 auf `g2-b83s2_p_ep4`;
  Arena t15 = g2-b84sN, t16 = g2-b85sN gegen g2-b28sN.

## par.11 Ergebnis Stufe 3: Arenen t15 und t16 (2026-12-10)

Gelaufen auf der zweiten Maschine; vom Koordinator nachgerechnet mit
`python -X utf8 tools/probes/towers_arena_block_summary.py t15 g2-b84` und `... t16 g2-b85` auf den geholten
Artefakten `evaluations/artifacts/towers_a1_t1{5,6}_s{1,2}_*`. Bauform wie par.3: je Seed 200 Paare fester Laenge
@400 (400 Partien, 40 Bloecke zu 5 Paaren), Seite A = g2-b28sN, Einheit Punkte Margin B minus A je Partie.

| Arena | Arm | Seed 1 | Seed 2 | gepoolt, 80 Bloecke | Urteil |
|---|---|---|---|---|---|
| t15 | g2-b84 (mu 0,0) | -0,89 (SE 0,90, z -0,99) | +0,69 (SE 0,91, z 0,76) | **-0,10 (SE 0,64, z -0,16)** | kein Unterschied |
| t16 | g2-b85 (mu 0,5) | -0,07 (SE 1,02, z -0,07) | +0,22 (SE 1,17, z 0,19) | **+0,08 (SE 0,77, z 0,10)** | kein Unterschied |

- **Verdikt nach par.3:** in beiden Armen kein Unterschied zu g2-b28 nachgewiesen (weder z >= 2 noch z <= -2).
  Die Frage der Prereg ist damit im Spiel so beantwortet: das Lehrer-Ziel ab dem Brier-Minimum bringt bei
  weiterlaufender Policy keinen messbaren Gewinn gegen g2-b28, und es kostet auch nichts.
- **Je Runde (Netto, s1 / s2):** t15: R1 +0,68 (z 4,14) / +0,47 (z 3,32), R2 +0,10 / +0,62 (z 1,99), R3 -0,45 /
  -0,13, R4 +0,29 / -0,25, R5 -0,65 (z -1,48) / +0,18. t16: R1 +0,48 (z 3,55) / +0,39 (z 2,77), R2 -0,19 / +0,42,
  R3 -0,98 (z -2,33) / -0,15, R4 -0,62 / -0,24, R5 +1,28 (z 2,59) / +0,09. **Runde 1 ist in allen vier Laeufen
  signifikant positiv**, der Gewinn geht danach wieder verloren.
- **Posten:** Spezialpunkte in allen vier Laeufen negativ (t15 -0,48 z -2,67 / -0,24 z -1,23; t16 -0,45 z -2,06 /
  -0,53 z -2,72); t15 vertikal -0,55 / -0,95 (z -1,93).
- **Standard-Kennzahlen A / B, t15 s1 und s2:** eigene Punkte 57,51 / 56,62 und 56,12 / 56,81; volle Spalten 1,03 /
  0,90 und 1,06 / 1,01; Spalten >= 4 2,33 / 2,34 und 2,37 / 2,27; Spalten >= 3 3,32 / 3,39 und 3,30 / 3,29;
  Zeilenfuellung (Summe) 18,15 / 18,00 und 18,19 / 17,90; Spezialfelder 1,48 / 1,30 und 1,44 / 1,39; Strafleiste
  gesamt 8,94 / 8,95 und 9,29 / 9,20; Plattenpunkte A minus B +0,85 [0,11; 1,60] und +0,21 [-0,49; 0,91].
  **t16 s1 und s2:** eigene Punkte 57,41 / 57,34 und 55,86 / 56,08; volle Spalten 1,00 / 1,00 und 1,00 / 0,99;
  Spalten >= 4 2,37 / 2,33 und 2,40 / 2,30; Spalten >= 3 3,39 / 3,30 und 3,31 / 3,23; Zeilenfuellung 18,25 / 17,99
  und 18,32 / 17,89; Spezialfelder 1,46 / 1,36 und 1,48 / 1,28; Strafleiste gesamt 8,98 / 9,00 und 8,57 / 9,10;
  Plattenpunkte A minus B +0,04 [-0,61; 0,69] und +0,30 [-0,45; 1,05]. In allen vier Laeufen belegt der Kandidat
  weniger Spezialfelder und fuellt die Zeilen etwas weniger. Plattenpunkte je Kriterium nicht gelesen.
- **Laufzeit:** t15 2.308,9 / 2.409,0 s (5,77 / 6,02 s je Partie), t16 2.288,1 / 2.313,9 s (5,72 / 5,78 s je
  Partie), 14 Threads, Nebenlast laut Kommunikations-Sitzung keine (aus den Berichten, nicht nachgeprueft).
- **A1 der vier Netze (Bericht `tools/chains/entity_g2_stage2_stage3_report.md` Abschnitt 5.2, ergaenzte Fassung,
  gelesen, nicht nachgerechnet):** Paritaet in allen vier BESTANDEN, eingefrorene Parameter unveraendert; beste
  Epoche je Block R1 / R2 / R3 / R4: 4 / 2 / 1 / 1 (g2-b84s1, g2-b85s1, g2-b84s2) und 4 / 1 / 1 / 1 (g2-b85s2);
  A1-Laufzeit 480 bis 577 s, 16 Threads. Brier Block minus Hauptausgang (Pruefhaelfte, negativ = Block besser):
  in R1 bei allen vier negativ (-0,0027 / -0,0009 / -0,0007 / -0,0005), R2 bis R4 gemischt. Die Bloecke R3 und R4
  haben ihr bestes Ergebnis schon nach der ersten Epoche.
- **Verhaeltnis zur Offline-Schranke (par.10):** die drei Laeufe, die die Brier-Schranke rissen, spielen nicht
  schlechter als g2-b28; der eine zulaessige (g2-b83s1, hier g2-b85s1) spielt nicht besser. Die Schranke hat in
  dieser Messung nichts vorhergesagt (vier Laeufe, kein Test).
- **LINIE GESCHLOSSEN (Nutzer 2026-12-10, auf die Frage des Koordinators: *"Ja, schließen"*).** g2-b81 bis g2-b86
  werden nicht weiterverfolgt: kein Arm traegt gegen g2-b28. Damit entfallen der bedingte Stauchungs-Schritt aus
  par.3 an diesen Netzen und die Kalibrierung auf g2-b84 / g2-b85 (der Kalibrierungs-Sitzung gemeldet). Nicht
  entschieden und davon unberuehrt: was mit den Modell-Dateien g2-b81 bis g2-b86 geschieht (Loeschen nur mit
  pfadgenauer Freigabe); der Resume-Bau (par.9) und der Schalter `--base-epochs` bleiben im Code. Offen gebliebene
  Einzelpunkte (Verlaengerungsregel nicht ausfuehrbar, par.9; die als UNGEPRUEFT markierten Stellen) werden mit der
  Linie nicht mehr geklaert.
