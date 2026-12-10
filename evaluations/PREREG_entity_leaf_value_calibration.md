<!-- STATUS: OFFEN | Frage: Liest die Suche den Blattwert des Netzes je Runde auf der richtigen Skala, und wie wird eine Korrektur je Runde gefittet? | Beleg: Methodentest an g2-b28 fertig (2 Seeds, je 1.500 Partien in Arena-Form): Fit-Basis sind gespielte Partien in Arena-Form, Blaetter nicht noetig (par.6.6); Steigung R4/R5 bei 1, R2 0,74 bis 0,84; Versatz in jeder Runde, haengt am fehlenden Rauschen (par.6.5); Stufe-1-Bloecke treffen das Rundenergebnis in R1 mit Steigung 1 (par.6.7). Offen: Fit und Stauchungs-Arena an g2-b84/g2-b85 (par.7). -->
# Entity-Linie: Kalibrierung des Blattwerts je Runde

## par.0 Herkunft und Abgrenzung

- Abgespalten am 2026-12-08 aus `PREREG_entity_value_metric_validation.md` (Nutzer: *"ja, leg die eigene prereg an"*).
  Die Frage dort lautet, welche Offline-Kennzahl die Spielstaerke voraussagt; die Kalibrierung ist daraus entstanden,
  ist aber eine eigene Frage geworden.
- **Bestand bleibt dort und wird hier nur zitiert, nicht kopiert:** par.7b (Kalibrierung je Runde an den
  Urform-Staenden), par.7c (Kalibrierungs-Arena g2-b66 / w7, Klarstellung des Nutzers zur Stauchung), par.7e
  (Stauchung am gemeinsamen Netz g2-b28, Faktoren g2-b78, w9 abgebrochen), par.7f (Fit-Basis, Bauform und Umfang
  der Blatt-Stichprobe), par.8.6 (Ergebnis w7), par.8.7 (Ergebnis w8).
- Alles NEUE zur Kalibrierung steht ab jetzt hier.

## par.1 Die Korrektur

- Spec-Feld `leaf_value_round_scale`, fuenf Faktoren s_r je Runde: `v' = 0,5 + s_r * (v - 0,5)`, angewandt auf den
  Netzwert am Blatt, bevor die Suche ihn verbraucht (Spec-Feld `engine/src/net_mcts.rs:1535-1562`; die
  Anwendungsstelle in `node_from_net_outputs` ist in dieser Sitzung nicht neu gelesen).
- Die Faktoren sind GEMESSEN, nicht gesetzt: OLS-Steigung von u(M*) auf den Netzwert minus 0,5 je Runde, auf einer
  Fit-Haelfte, geprueft auf der anderen. Nutzer 2026-12-08: *"ich hab nicht gesagt dass ich nicht stauchen moechte.
  das sind ja gemessene werte und keine handgesetzten."*

## par.2 Rolle im Rezept (Nutzer 2026-12-08)

- **Drei Stufen:** *"somit haben wir (annahme, wenn es traegt) drei trainings: einmal das hauptnetz, dann die
  rundenkoepfe und dann bei bedarf die stauchung"*.
- **Der Fit ist zuerst ein Sanity-Check:** *"sanity check, schauen ob die rundebloecke was gebracht haben und evtl.
  eine kleine korrektur durch den fit."* und *"wenn die stauchung auf unserem rundenkoepfen 1 ergibt sind wir auf
  einem richtigen weg"*.
- **Lesart (Vorschlag der Sitzung, vom Nutzer nicht in Zahlen bestaetigt):** ein Faktor, der sich innerhalb der
  Streuung zwischen den Fit-Haelften nicht von 1 unterscheidet, gilt als 1 und bekommt keine Korrektur. Liegen die
  Faktoren deutlich unter 1, fehlt den Bloecken Zurueckhaltung; das zeigt auf das Trainingsziel der Bloecke
  (`PREREG_entity_round_result_heads.md`), nicht auf die Stauchung. Zahlenschwellen OFFEN.

## par.3 Fit-Basen und ihre Maengel

| Basis | Spieler | Spielform | Stellungen | Stand |
| --- | --- | --- | --- | --- |
| Tessa-Val (par.7e dort) | fremd (v35-b16) | verrauscht | gespielte Linie | Faktoren g2-b78 gefittet |
| Stufe 1, eigene Partien | g2-b28 | Arena-Form | gespielte Linie | Erzeugung laeuft |
| Stufe 2, Suchblaetter | g2-b28 | Arena-Form | Blaetter unterhalb der Wurzel | Erzeugung laeuft |

- **Maengel der Tessa-Basis, jetzt drei:** (1) fremder Spieler; (2) nur die gespielte Linie; (3) verrauschtes
  Spiel (Nutzer 2026-12-08: *"nur tessas self play war auch verrauscht"*). Zu (3) geprueft:
  `models/entity_gen1_tessa.recipe.json`, Klasse `policy-s400`, traegt kein `no_root_noise`, dazu
  `start_slot_random_p` 0,15, `return_order_random_p` 0,81, `tie_mirror_p` 0,5, `deviate_prob` 1,0 und
  `MOSAIC_SINGLE_PASS_OTHER_VAL` 1. UNGEPRUEFT: ob die k12-Variante der Val-Dateien dieselben Knoepfe trug (kein
  eigenes Manifest im Baum).
- **Folge:** weichen die Stufe-1-Faktoren von den Tessa-Faktoren ab, laesst sich nicht sagen, ob Mangel (1) oder
  (3) der Grund war; beide fallen in Stufe 1 gemeinsam weg.
- **Faktoren aus der Tessa-Basis (g2-b78, par.7e dort):** s1 0,8419 / 0,7297 / 0,8425 / 0,9128 / 1,0135, s2 0,8924 /
  0,7539 / 0,8312 / 0,9067 / 1,0152 (R1 bis R5). Auf der Pruefhaelfte zu stark gestaucht: Steigung nachher
  1,05-1,19, der quadratische Fehler faellt nicht.

## par.4 Laufender Lauf: Stufe 1 und Stufe 2 an g2-b28

- Bauform, Grundmenge, Leseregel und Umfang: `PREREG_entity_value_metric_validation.md` par.7f (vor Bau und Lauf
  registriert). Kurzform: 1.500 Partien je Seed in Arena-Form, je Partie 2 Suchblaetter, jedes bis zum Partieende
  ausgespielt; Rezept `models/entity_g2_b28_calibration.recipe.json`, Kette
  `tools/chains/entity_g2_b28_leaf_sample.ps1`, Seeds 20277000 (s1) und 20277500 (s2).
- **Ist die gespielte Linie als Basis gut genug?** Das ist die Frage der Stufe 2 und soll EINMAL beantwortet
  werden (Nutzer 2026-12-08: *"in zukunft brauchen wir fuer den fit aber nicht immer stufe 2 (blaetter)?"*). Liegen
  die Blatt-Faktoren innerhalb der Streuung der Stufe-1-Faktoren, laufen kuenftige Fits nur noch auf eigenen
  Partien. Der Befund gilt zunaechst fuer g2-b28; ob er auf ein Netz mit anderem Wert-Kopf oder Blockziel
  uebertraegt, ist nicht gemessen.
- **Abbruchregel:** die Dateien entstehen Chunk fuer Chunk; stehen die Faktoren je Runde frueh stabil, darf der
  Lauf vorzeitig enden. "Stabil" ist nicht in Zahlen festgelegt.

## par.5 Runde 1

- **Befund am Zwischenstand (par.6.1):** die Blatt-Stichprobe loest Runde 1 nicht auf. Die Netzwerte liegen dort
  eng um 0,5, und das Ziel traegt die ganze Restpartie. Mit dem vollen Lauf schrumpft das Intervall auf rund zwei
  Drittel (Herleitung aus der Wurzel der Blattzahl), das reicht nicht.
- **Nicht verfolgt:** gezielt mehr Runde-1-Blaetter ziehen. Jedes Runde-1-Blatt muss bis zum Partieende
  ausgespielt werden und ist damit das teuerste; fuer ein Intervall von rund +-0,1 waeren grob 10.000 Blaetter je
  Seed noetig (Herleitung, nicht gemessen).
- **KORRIGIERT 2026-12-08:** der fruehere Vorschlag, den Faktor fuer Runde 1 aus rund 60.000 Stellungen der
  eigenen Partien zu nehmen, rechnete mit der Zeilenzahl statt mit Partien (Block = Partie). Gemessen auf allen
  1.500 Partien von Seed 1 gegen das Partieende: Steigung 0,80 [0,60; 0,99] (par.6.5, Intervall ueber Partien);
  enger als die Blaetter (1,04 [0,59; 1,46]), aber kein enges Intervall.
- **Runde 1 wird anders angesehen (Nutzer 2026-12-08: *"r1 koennen wir uns ja anders ansehen"*, *"wollten wir
  dafuer nicht einen ast der rundenergebnisse ausgibt?"*).** Geplant nach dem Ende von Seed 2, NICHT gelaufen:
  (1) fertige Bloecke von g2-b87 (Zielquelle `d`, `PREREG_entity_round_result_heads.md` par.11) und g2-b28 als
  Referenz, beide Seeds, auf den Partien in Arena-Form, gegen fernes und nahes Ziel (Sonde wie par.6.2, alle
  1.500 Partien je Seed statt 400); (2) die Stufe-1-Bloecke von g2-b87
  (`models/round_margin_blocks_g2-b87sN_r.pth`, geben das Ergebnis ihrer Runde als Verteilung aus) gegen das
  echte Rundenergebnis, ohne Lehrer an der Naht; (3) g2-b74 im selben Durchgang. UNGEPRUEFT: ob die Sonde die
  Stufe-1-Bloecke laden kann (laut par.11 dort nicht exportierbar). Die Offline-Zahlen zu g2-b87 dort stammen vom
  Tessa-Val-Satz (verrauscht): R1-Steigung 0,78 / 0,82, nicht besser als g2-b28 (0,84 / 0,90).
- **Runde-1-Blick an g2-b73 (Nutzer 2026-12-08: *"wir sollten uns hier nach dem kalibrierungsrun b73 oder b74 im
  detail runde 1 ansehen"*, dann *"mach den ersten blick auf den b28 partien. bei bedarf koennen wir mit b87
  fortfahren"*):** ein Block, der das Rundenergebnis plus die Naht zur Folgerunde lernt, hat in Runde 1 ein viel
  naeheres Ziel. Geprueft in `tools/round_block_forms.py:27-33`: g2-b73 (mu 0,5) lernt mu * Form(echtes Ende) +
  (1 - mu) * Form(Lehrer am ersten Zustand der Folgerunde, um das Rundenergebnis verschoben), der Block gibt weiter
  die ganze Rest-Margin aus. g2-b73 ist also eine Mischung, kein reines Rundenergebnis-Netz; g2-b74 (mu 0,8) liegt
  naeher am harten Ziel und ist fuer diese Frage der schlechtere Kandidat.
  - **Aufbau des ersten Blicks:** Sonde `tools/probes/round_block_near_target_probe.py`, nur
    Vorwaertspaesse, auf den Partien von g2-b28s1 aus par.4. Je Netz (g2-b28s1, g2-b73s1) und Runde 1 bis 4:
    Blockwert gegen das ferne Ziel (echtes Partieende) und gegen das nahe Ziel (Rundenergebnis plus Lehrer am
    Start der Folgerunde), je Paar Steigung mit Intervall ueber Partien, Fehler, konstante Prognose, erklaerter
    Anteil.
  - **Benannte Grenze:** die Stellungen stammen aus Partien von g2-b28, nicht von g2-b73. Die Pruefung gegen das
    nahe Ziel uebernimmt ausserdem den Fehler des Lehrers an der Naht: sie zeigt, ob der Block sein Ziel trifft,
    nicht ob das Ziel den Partieausgang trifft.
  - Die vierte Zielquelle `d` (Rundenverteilung des Blocks) fuehrt der Koordinator in
    `PREREG_entity_round_result_heads.md` par.4; naechste freie Kennung dort g2-b87.

## par.6 Ergebnisse

### par.6.1 ZWISCHENSTAND Stufe 2, g2-b28s1 (2026-12-08 13:14, Lauf nicht fertig, KEIN Verdikt)

- n = 1.320 Blaetter aus 660 Quellpartien (22 Dateien), Grundmenge ausgespielte Suchblaetter, Einheit Blatt, Block
  = Quellpartie; alle ausgespielt, kein `skip_reason`. Artefakt
  `evaluations/artifacts/leaf_sample_scale_fit_g2-b28s1_interim22.json`.

| Runde | Blaetter | Steigung, alle Blaetter | 95-Prozent-Intervall | Achsenabschnitt |
| --- | --- | --- | --- | --- |
| 1 | 286 | 0,81 | 0,17 bis 1,44 | -0,01 |
| 2 | 297 | 0,81 | 0,52 bis 1,08 | -0,03 |
| 3 | 315 | 1,09 | 0,93 bis 1,24 | -0,10 |
| 4 | 253 | 0,93 | 0,81 bis 1,04 | -0,11 |
| 5 | 169 | 0,99 | 0,90 bis 1,07 | -0,04 |

- Die registrierten Faktoren (nur Haelfte A) sind bei dieser Blattzahl unbrauchbar: R1 0,51 und R2 0,48 auf A,
  Steigung auf B 1,04 und 1,09.
- Tiefenklassen ueber alle Runden: Tiefe 1 n = 29 (Steigung 0,57), Tiefe 2 n = 139 (0,97), Tiefe 3-4 n = 453
  (1,01), Tiefe 5 und mehr n = 699 (0,94).
- **Beobachtung, UNGEPRUEFT:** der Achsenabschnitt in R3 und R4 liegt bei rund -0,10, das Netz ueberschaetzt an
  den Blaettern also die Seite am Zug; das waere eine Verschiebung, keine Stauchung. Kein Intervall gerechnet, und
  nicht geprueft, ob es an der Bauform liegt (neu gemischter verdeckter Bestand beim Ausspielen).
- **Nebenrechnung fuer den Koordinator (13:5x, 26 Dateien, n = 1.560 Blaetter, ad hoc, nicht im Artefakt):**
  erklaerter Anteil auf der Nutzen-Skala (1 - mittlerer quadratischer Fehler / Varianz von u) R1 bis R5 = 0,01 /
  0,06 / 0,26 / 0,31 / 0,59.

### par.6.2 Erster Runde-1-Blick: Bloecke von g2-b28s1 und g2-b73s1 gegen fernes und nahes Ziel (2026-12-08)

- Sonde `tools/probes/round_block_near_target_probe.py`, Artefakt
  `evaluations/artifacts/round_block_near_target_g2-b28s1_games.json`. Grundmenge: Stellungen der Runde r aus 400
  Partien von g2-b28s1 in Arena-Form (die ersten 40 von 106 Dateien beim Start), Einheit Stellung, Block = Partie;
  nur Vorwaertspaesse. Laufzeit 560,2 s, GEBREMST neben dem Self-Play.
- Vorhersage = Blockwert der Runde minus 0,5 (der Wert, den die Suche liest). Ziel A = echtes Partieende; Ziel B =
  Lehrer g2-b28s1 am ersten Zustand der Folgerunde, um das Rundenergebnis verschoben; B_side = der Lehrer-Anteil,
  wie er im Verlust von g2-b73 ankommt (siehe unten).

| Runde | n | Netz | Steigung gegen A (Intervall) | Steigung gegen B (Intervall) | erklaert A | erklaert B |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | 15.651 | g2-b28s1 | 1,08 (0,74 bis 1,44) | 0,96 (0,84 bis 1,08) | 0,030 | 0,160 |
| 1 | 15.651 | g2-b73s1 | 1,00 (0,67 bis 1,33) | 0,90 (0,80 bis 1,01) | 0,031 | 0,163 |
| 2 | 17.731 | g2-b28s1 | 0,86 (0,69 bis 1,03) | 0,86 (0,79 bis 0,93) | 0,071 | 0,253 |
| 2 | 17.731 | g2-b73s1 | 0,86 (0,69 bis 1,03) | 0,87 (0,81 bis 0,94) | 0,066 | 0,246 |

  R3 und R4 stehen im Artefakt (`results.<netz>.R<r>.pairs`), vom Koordinator dieser Sitzung nicht einzeln
  nachgelesen.
- **Runde 1 ist mit 1 vertraeglich, in beiden Netzen und gegen beide Ziele.** Gegen das nahe Ziel ist das
  Intervall rund dreimal so eng wie gegen das Partieende, und der erklaerte Anteil steigt von 0,03 auf 0,16.
- **Runde 2 liegt gegen das nahe Ziel unter 1** (Intervall 0,79 bis 0,93 bzw. 0,81 bis 0,94), gegen das Partieende
  ist dieselbe Steigung nicht von 1 zu trennen.
- **g2-b73 und g2-b28 sind hier nicht zu unterscheiden.** Geprueft in `engine/py/margin_dist.py:274-278`: das
  Lehrer-Ziel formt nur die Verteilung INNERHALB der eingetretenen Seite ("beschnitten auf die realisierte
  Seite"). Der so beschnittene Lehrer-Anteil korreliert in Runde 1 mit dem echten Ende zu 0,95 (Artefakt
  `corr_A_B_side`), der unbeschnittene nur zu 0,29. Das nahe Ziel kommt im Training von g2-b73 also kaum an;
  dass g2-b73 deshalb nichts gewinnt, ist eine Lesung, kein Beleg.
- **Achsenabschnitt negativ auch auf der gespielten Linie:** g2-b28s1 gegen A in R1 -0,039 (Intervall -0,052 bis
  -0,025), in R2 -0,069 (-0,083 bis -0,054). Die Ueberschaetzung der Seite am Zug aus par.6.1 ist damit keine
  Eigenheit der Blatt-Stichprobe.
- **Grenzen:** ein Seed, 400 Partien, Stellungen von g2-b28 auch fuer g2-b73.

**Nachtrag 2026-12-08 zur Grundmenge von par.6.2:** die 400 Partien enthalten 100 Partien des gestoppten ersten
Starts (Dateien `selfplay_g2-b28s1-arenaform_20261208_1008_*` und `_1014_*`, Seed-Basis 20276000), weil die Sonde
die ersten 40 Dateien nach Name nahm (`files_used` im Artefakt: je 5 Dateien 1008 und 1014, 30 Dateien ab 1116).
Das sind Partien desselben Netzes in derselben Arena-Form, aber nicht aus dem registrierten Lauf (par.4). Die
Zahlen gelten damit fuer "400 Partien von g2-b28s1 in Arena-Form, davon 100 ausserhalb der registrierten Basis".
Der volle Runde-1-Blick (par.5) schliesst diese Dateien per `--exclude` aus. Die 10 Dateien sind am 2026-12-08 mit
Nutzer-Freigabe geloescht (samt den Kurzlauf-Dateien `*-leafcost_*`); par.6.2 ist damit nicht mehr nachrechenbar und
durch par.6.7 abgeloest.

### par.6.3 Verschiebung statt Stauchung: Herkunft und Code-Pruefung (2026-12-08)

- **Befund:** auf den eigenen Partien von g2-b28s1 sagt der Block im Mittel +0,038 / +0,078 / +0,096 / +0,089 fuer
  die Seite am Zug (R1 bis R4, Nutzen-Skala, Feld `mean.x` im Artefakt von par.6.2; n und Grundmenge wie dort),
  der mittlere Ausgang liegt bei 0 (`mean.A` zwischen -0,005 und +0,003). Achsenabschnitt gegen das Partieende
  -0,039 / -0,069 / -0,096 / -0,083, alle Intervalle schliessen 0 aus. g2-b73s1 gleich.
- **Auf Tessas Stellungen gibt es sie nicht:** `evaluations/artifacts/leaf_value_round_scale_fit_g2-b78.json`,
  Achsenabschnitte R1 bis R4 fuer dasselbe Netz zwischen -0,003 und +0,014 (beide Seeds, Fit- und Pruefhaelfte).
  Das Netz ist also auf seiner Trainingsverteilung im Mittel richtig und auf den selbst in Arena-Form erspielten
  Stellungen zu optimistisch. UNGEPRUEFT: die Ursache (Vermutung: Verteilungsunterschied verrauschtes gegen
  sauberes Spiel) und ob die Auswertung selbst beitraegt (Record-Felder in Arena-Form).
- **Code-Pruefung, wie die Suche die zwei Sichten verrechnet (Nutzer 2026-12-08: *"ja, mach die code-pruefung"*):**
  - Das Blatt traegt je Spieler einen EIGENEN Wert: `[mover_val, other_val]`, nach Spieler sortiert
    (`engine/src/net_mcts.rs:4723`, `:5106-5107`). `mover_val` kommt aus dem Pass der Seite am Zug, `other_val` aus
    einem zweiten Pass mit kuenstlich gedrehtem `current_player` (`:5089-5098`). Es gibt KEINE Verrechnung der
    beiden (keine halbe Differenz, keine Normierung auf Summe 1). Ein Optimismus, der in beiden Sichten steckt, wird
    also nicht aufgehoben.
  - Der zweite Pass bewertet einen Zustand, den das Netz im Training nie sieht (Kommentar `:2937-2945`); die
    Trainingsdaten zeichnen nur die Sicht des tatsaechlichen Zugspielers auf.
  - Gemessen wird bisher nur der BETRAG `|mover_val + other_val - 1|` je Runde (`:3551-3557`), und `self_play.py`
    wirft den Diagnose-Record weg (`self_play.py:1539`). Eine Messung mit Vorzeichen gibt es nicht.
- **Was daraus folgt (Herleitung):** ob die Verschiebung Zuege kostet, haengt am Vorzeichen des zweiten Passes. Ist
  er genauso optimistisch fuer den anderen Spieler, bekommt jeder Spieler ueberall denselben Aufschlag, die Zugwahl
  bleibt gleich bis auf Vergleiche ueber Runden hinweg (der Aufschlag waechst von R1 bis R3). Ist er dagegen
  nullsummen-treu (`other_val` nahe `1 - mover_val`), dann ist der Wurzelspieler an Blaettern mit eigenem Zugrecht
  zu hoch und an Blaettern mit gegnerischem Zugrecht zu niedrig bewertet: ein Tempo-Fehler von bis zu rund 0,2
  Nutzen in R3 zwischen zwei Blaettern.
- **Kleinster naechster Schritt (nicht gebaut):** `other_val` mit Vorzeichen messen. Am billigsten als Zusatzfeld
  im Blatt-Record der Stichprobe (Wert des gedrehten Passes am Blatt), dann fallen mittlere Summe und der Fit des
  zweiten Werts gegen den Ausgang aus demselben Lauf. Braucht einen Engine-Bau und Wheel-Tausch, also erst nach
  dem laufenden Lauf.
- **Korrekturwege, alle offen:** (1) an der Quelle, eigene Partien im Trainingsfenster (Nutzer 2026-12-08: *"mit g3
  wandert tessa wieder mehr hinaus"*); (2) gemessener Versatz je Runde neben dem Faktor,
  `v' = 0,5 + a_r + s_r * (v - 0,5)`, zweites Spec-Feld; (3) halbe Differenz der beiden Sichten, braucht keine
  gefittete Zahl, setzt aber voraus, dass der zweite Pass brauchbar ist.
- **Als g3-Ast registriert (Nutzer 2026-12-08: *"schreib das in einen g3 ast"*):** ob der Versatz im Spiel Punkte
  kostet, entscheidet eine Arena mit Korrektur; Aufbau, Vorbedingung und Leseregel in
  `PREREG_entity_g3_window.md` par.10.

### par.6.4 ZWISCHENSTAND zweiter Blattwert, g2-b28s2 (2026-12-08 17:32, Lauf nicht fertig, KEIN Verdikt)

**Bau.** Der Blatt-Record traegt seit Seed 2 den Wert des gedrehten zweiten Passes am Blatt (`other_raw_value`,
`other_value_eu`, `other_value_source`; `engine/src/net_mcts.rs` `leaf_other_value`, `engine/src/self_play.rs`
`leaf_sample_record`). Seed 2 laeuft aus einer eigenen venv mit dem neuen Wheel
(`engine/target/venv_leafsample`), weil die globale Installation von laufenden Laeufen geladen wird. Anker hv4 mit
dem venv-Wheel: Drift GRUEN, 1.763 Schritte (`anchor_drift_venv_wheel_20261208_leafsample_other_value.json`).
Seed 1 traegt das Feld nicht.

**Grundmenge.** n = 720 Blaetter aus 360 Quellpartien (12 von 50 Chunks), ein Seed, alle mit Quelle
`flipped_pass`. Einheit: Nutzenwert minus 0,5. Intervalle 95 Prozent ueber Quellpartien. Artefakt
`evaluations/artifacts/leaf_sample_scale_fit_g2-b28s2_interim.json`, Abschnitt `other_side`.

| Runde | Blaetter | Seite am Zug | andere Seite | Summe - 1 | Korrelation |
| --- | --- | --- | --- | --- | --- |
| R1 | 155 | +0,031 | +0,055 | +0,086 [0,075; 0,095] | -0,62 |
| R2 | 173 | +0,077 | +0,083 | +0,161 [0,146; 0,177] | -0,73 |
| R3 | 165 | +0,085 | +0,055 | +0,140 [0,118; 0,160] | -0,83 |
| R4 | 130 | +0,119 | +0,068 | +0,188 [0,162; 0,214] | -0,84 |
| R5 | 97 | +0,028 | +0,087 | +0,115 [0,091; 0,140] | -0,94 |

Gepoolt: Seite am Zug +0,070, andere Seite +0,068, Korrelation -0,838. Fit des zweiten Werts gegen den Ausgang
der anderen Seite: Steigung 1,32 [0,40; 2,26] / 0,65 [0,25; 1,06] / 0,78 [0,54; 1,00] / 0,86 [0,64; 1,05] /
1,06 [0,95; 1,18]; Achsenabschnitt -0,057 / -0,066 / -0,093 / -0,095 / -0,102, in R3 bis R5 schliesst das
Intervall 0 aus.

**Befund (vorlaeufig).** Beide Sichten sind etwa gleich optimistisch; die Summe liegt in jeder Runde ueber 1 und
kein Intervall schliesst 0 ein. Der reine Tempo-Fehler (nur die Seite am Zug ueberschaetzt, par.6.3) liegt nicht
vor. Die Rangfolge der Stellungen stimmt in beiden Sichten ueberein (Korrelation negativ), verschoben ist das
Niveau.

**Herkunft: NICHT gemessen, nur eingegrenzt.**

- Geprueft: auf Tessas Stellungen fehlt der Versatz (Achsenabschnitte R1 bis R4 -0,003 bis +0,014,
  `leaf_value_round_scale_fit_g2-b78.json`); auf den gespielten Stellungen von g2-b28s1 ist er da (par.6.2); die
  gedrehte Sicht, die das Training nie gesehen hat (Kommentar `net_mcts.rs:2938`), traegt ihn ebenfalls.
- Lesung (UNGEPRUEFT): Verteilungsunterschied. ABER zwei Unterschiede sind konfundiert (Nutzer-Einwand
  2026-12-08): die Kalibrierungspartien haben einen anderen Spieler (g2-b28 statt Tessa) UND kein Rauschen
  (Arena-Form statt Self-Play). Gemessen sind nur zwei von vier Feldern, und sie liegen diagonal:

  | | verrauscht (Self-Play) | sauber (Arena-Form) |
  | --- | --- | --- |
  | Tessas Partien | passt (gemessen) | unbekannt |
  | Partien der eigenen Linie | unbekannt | Versatz da (gemessen) |

  Jedes der beiden fehlenden Felder trennt Spieler von Rauschen. "Eigene Linie verrauscht" liegt als Korpus vor
  (`data/selfplay_g1-b58-*`, Vorbehalt: Vorgaenger-Netz, Fensterzugehoerigkeit zu g2-b28 ungeprueft) und kostet
  nur eine Auswertung wie den Stufe-1-Fit; "Tessa sauber" braucht Tessa-Partien in Arena-Form. NICHT gemessen,
  Wiedervorlage nach dem Ende von Seed 2.
- Folge fuer g3: g3 lernt an eigenen, aber VERRAUSCHTEN Partien. Liegt der Versatz am Spieler, sollte er mit g3
  verschwinden; liegt er am fehlenden Rauschen, bleibt er in der Arena bestehen, und der Versatz-Arm
  (`PREREG_entity_g3_window.md` par.10) wird wichtiger.

**Wirkung in der Suche.**

- Geprueft am Code: jeder Knoten summiert den Blattwert aus Sicht des Spielers, der in ihn hineingezogen hat
  (`backprop_path`, `net_mcts.rs:5949-5967`, `value[player_who_acted]`). Geschwisterzuege werden also in
  derselben Sicht verglichen.
- Herleitung daraus: ein Aufschlag, der fuer alle Blaetter gleich ist, hebt alle Geschwister gleich an und
  aendert keine Zugwahl. Wirksam sind nur die UNTERSCHIEDE zwischen Blaettern: (a) zwischen den Runden (R1 rund
  +0,03 bis +0,055, R2 rund +0,08), was Unterbaeume bevorzugt, die oefter in die naechste Runde reichen; (b)
  zwischen den Seiten innerhalb einer Runde (R4: Seite am Zug um 0,05 hoeher, R5: um 0,06 tiefer), was Linien
  bevorzugt, die auf einem bestimmten Zugrecht enden.
- NICHT gemessen: ob diese Hundertstel Zuege kippen. Dazu fehlt der Abstand zwischen den besten Kandidaten an der
  Wurzel als Vergleichsgroesse.
- Herleitung, ungeprueft: der Wurzelwert der Suche geht in das Lernziel der Seite ein (par.6.2); ein Aufschlag
  dort wuerde in das naechste Netz wandern.

**Folge fuer den g3-Ast** (`PREREG_entity_g3_window.md` par.10, Herleitung): Arm B (Versatz je Runde) trifft den
Rundenunterschied; den Seitenunterschied in R4 und R5 nur, wenn der Versatz je Runde UND Seite getrennt abgezogen
wird. Arm B' (halbe Differenz) setzt voraus, dass die Sichten sich widersprechen, und das tun sie hier kaum.
Entscheid erst mit dem Endstand von Seed 2: die Seitenunterschiede stehen auf 97 bis 173 Blaettern je Runde.

### par.6.5 Spieler oder Rauschen: g2-b28s1 auf verrauschtem Self-Play der eigenen Linie (2026-12-08)

**Frage** (aus par.6.4, Vier-Felder-Tabelle): liegt der Versatz am anderen Spieler oder am fehlenden Rauschen?

**Aufbau.** Netz g2-b28s1, Korpus `data/selfplay_g1-b58-value-plain_*`: 150 von 400 Dateien gleichmaessig
gezogen, 1.500 Partien, 310.533 Stellungen. Erzeugt mit Wurzel-Rauschen an, nicht deterministisch,
`start_slot_random_p` 0,15, `return_order_random_p` 0,81, `tie_mirror_p` 0,5, ohne Weg C und ohne Ausflug
(`data/manifest_g1-b58-value-plain_20261203_043456.json`, `cli_args`). Der Korpus lag nicht im Fenster von g2-b25 /
g2-b28 (`data/window_entity_g2.txt` Zeile 1 nennt ihn unter "Nicht im Fenster"; vom Agenten zusaetzlich je Datei
geprueft). Kontrolle im selben Skript: die 1.500 Arena-Form-Partien von g2-b28s1 (305.310 Stellungen).
Einheit: Stellung aus Sicht der Seite am Zug; x = Blattwert minus 0,5, y = u(M*); OLS je Runde; Intervalle 95
Prozent, Bootstrap ueber PARTIEN (1.000 Ziehungen). Werkzeug `tools/probes/value_offset_game_bootstrap.py`,
Artefakt `evaluations/artifacts/value_offset_g2-b28s1_on_g1-b58_selfplay.json`.

| Runde | Achsenabschnitt verrauscht (g1-b58) | Achsenabschnitt sauber (Arena-Form) | Steigung verrauscht | Steigung sauber |
| --- | --- | --- | --- | --- |
| R1 | -0,001 [-0,004; +0,002] | -0,027 [-0,034; -0,020] | 0,65 [0,47; 0,81] | 0,80 [0,60; 0,99] |
| R2 | +0,001 [-0,002; +0,004] | -0,063 [-0,071; -0,055] | 0,72 [0,63; 0,81] | 0,79 [0,69; 0,87] |
| R3 | -0,001 [-0,004; +0,002] | -0,096 [-0,102; -0,089] | 0,85 [0,78; 0,91] | 0,95 [0,89; 1,01] |
| R4 | -0,001 [-0,004; +0,002] | -0,084 [-0,088; -0,080] | 0,93 [0,89; 0,97] | 0,97 [0,94; 1,01] |
| R5 | -0,010 [-0,013; -0,008] | -0,052 [-0,055; -0,050] | 1,03 [1,02; 1,05] | 1,01 [0,99; 1,02] |

Mittel der Vorhersage minus 0,5: verrauscht +0,001 / -0,005 / +0,001 / +0,003 / +0,012, sauber +0,037 / +0,078 /
+0,096 / +0,090 / +0,053; Mittel des Ziels in beiden Korpora unter 0,004 im Betrag.

**Befund.** Auf verrauschtem Self-Play der eigenen Linie ist der Blattwert in R1 bis R4 NICHT verschoben (jedes
Intervall schliesst 0 ein), in R5 um ein Hundertstel. Auf den sauberen Partien desselben Netzes ist er es in
jeder Runde. Damit sind drei der vier Felder aus par.6.4 gemessen: verrauscht passt (Tessa und eigene Linie),
sauber nicht (eigene Linie). Der Versatz haengt am fehlenden Rauschen, nicht am Spieler.

**Vorbehalte.** (1) Der verrauschte Korpus stammt vom Vorgaenger g1-b58, nicht von g2-b28s1 selbst. (2) "Rauschen"
ist hier ein Buendel: Wurzel-Rauschen, nicht deterministische Zugwahl, Startslot-, Rueckgabe- und
Spiegel-Streuung. Welcher Teil den Unterschied macht, ist nicht gemessen. (3) Das Feld "Tessa sauber" fehlt
weiter. (4) Ein Seed des Netzes.

**Nebenbefund.** Auf verrauschten Stellungen ist die Steigung in R1 bis R3 flacher (0,65 / 0,72 / 0,85) als auf
sauberen: dort ist der Wert zu scharf, nicht verschoben. Stauchung und Versatz sind also zwei Fehlerbilder auf
zwei Verteilungen; die Arena spielt auf der sauberen.

**Folgen (Herleitung).**

- Die Hoffnung aus par.6.3, eigene Partien im Fenster wuerden den Versatz an der Quelle beheben, traegt nicht:
  g3 lernt an eigenen, aber verrauschten Partien, und genau dort ist das Netz schon kalibriert. In der Arena
  bleibt der Versatz voraussichtlich bestehen.
- Das Rauschen im Trainings-Self-Play bleibt (Nutzer 2026-12-08: *"ich dachte es soll verrauscht sein und keine
  argmax spiele damit viele verschiedene spielsituationen abgedeckt sind"*). Es dient der Abdeckung, und auf
  diesen Stellungen ist das Netz kalibriert. Der Versatz ist die Kehrseite: gelernt wird verrauscht, eingesetzt
  wird sauber.
- **Kalibriert wird auf nicht verrauschtem Spiel (Nutzer-Entscheid 2026-12-08: *"also kalibrieren auf nicht
  verrauschtem spiel"*).** Fit-Basis fuer Stauchung und Versatz sind eigene Partien in Arena-Form, nicht das
  Trainings-Self-Play. Faktoren aus verrauschtem Self-Play (Tessa-Basis, par.3) korrigieren ein Fehlerbild, das im
  sauberen Spiel schwaecher ist.
- **Reihenfolge fuer den Versatz (Vorschlag der Sitzung):** (1) erst messen, ob er Punkte kostet: Versatz-Arm in
  `PREREG_entity_g3_window.md` par.10; (2) wenn ja, beim LESEN korrigieren, mit einem gemessenen Versatz je Runde
  in der Spec, ohne Aenderung an Training und Rauschen; (3) nur wenn das nicht reicht, ein kleiner Anteil sauberer
  Partien ZUSAETZLICH im Fenster, nie statt der verrauschten. (2) und (3) sind nicht registriert und nicht gebaut.

Laufzeit (GEBREMST, neben Self-Play Seed 2 und fremden Laeufen): Dump 2.096,1 s Wanduhr (2 Threads), Bootstrap
ueber beide Dumps 574,2 s (1 Thread).

### par.6.6 ENDSTAND beider Seeds und Vergleich der Fit-Basen (2026-12-08)

**Umfang.** Je Seed 1.500 Partien in Arena-Form und 3.000 Suchblaetter. Seed 2 in zwei Laeufen (Chunk-Seeds
20277500 + 0..37 und + 38..49, Manifeste `data/manifest_g2-b28s2-arenaform_20261208_161228.json` und
`_213204.json`; 1.500 eindeutige game_ids, vom Agenten geprueft); angehalten 20:35 bis 21:32 auf Nutzer-Anweisung.
Laufzeit Seed 1 18.809,5 s (12,54 s je Partie samt Blaettern, GEBREMST); Rest von Seed 2 4.857,7 s fuer 360
Partien (13,49 s je Partie, teils GEBREMST durch Auswertungen daneben). Seed 1 traegt den zweiten Blattwert nicht.

**Steigung je Runde, Seite am Zug** (Einheit Nutzen; Intervalle 95 Prozent ueber Partien bzw. Quellpartien;
gespielte Stellungen: `value_offset_g2-b28s1_on_g1-b58_selfplay.json` Seite `g2-b28s1_arenaform` und
`value_offset_g2-b28s2_arenaform.json`; Blaetter: `leaf_sample_scale_fit_g2-b28sN.json`):

| Runde | gespielt s1 | Blaetter s1 | gespielt s2 | Blaetter s2 |
| --- | --- | --- | --- | --- |
| R1 | 0,80 [0,60; 0,99] | 1,04 [0,59; 1,46] | 0,79 [0,60; 0,98] | 1,15 [0,72; 1,55] |
| R2 | 0,79 [0,69; 0,87] | 0,80 [0,59; 0,98] | 0,74 [0,65; 0,84] | 0,84 [0,66; 1,02] |
| R3 | 0,95 [0,89; 1,01] | 1,04 [0,93; 1,15] | 0,88 [0,81; 0,94] | 0,83 [0,71; 0,96] |
| R4 | 0,97 [0,94; 1,01] | 0,94 [0,87; 1,02] | 0,94 [0,90; 0,98] | 1,03 [0,96; 1,11] |
| R5 | 1,01 [0,99; 1,02] | 1,00 [0,95; 1,06] | 1,01 [0,99; 1,03] | 0,99 [0,94; 1,04] |

n: gespielte Stellungen je Runde 50.356 bis 66.218 (s1) und 50.510 bis 66.060 (s2) aus je 1.500 Partien; Blaetter
je Runde 379 bis 695 (s1) und 385 bis 686 (s2).

**Achsenabschnitt je Runde:** gespielt s1 -0,027 / -0,063 / -0,096 / -0,084 / -0,052, s2 -0,026 / -0,064 /
-0,075 / -0,075 / -0,048 (jedes Intervall schliesst 0 aus); Blaetter s1 -0,015 / -0,049 / -0,078 / -0,089 /
-0,058, s2 -0,066 / -0,066 / -0,030 / -0,080 / -0,021.

**Fit-Werkzeug, gespielte Stellungen, Haelften nach Dateien** (`leaf_value_round_scale_fit_g2-b28sN_arenaform.json`):
Faktor Haelfte A s1 0,956 / 0,832 / 1,005 / 1,023 / 1,032, s2 0,922 / 0,791 / 0,915 / 0,935 / 1,010; Steigung
Haelfte B s1 0,638 / 0,733 / 0,897 / 0,909 / 0,976, s2 0,654 / 0,693 / 0,842 / 0,951 / 1,010 (Haelfte B von s2:
Angabe des Agenten, nicht nachgelesen). Brier je Runde s2 0,2478 / 0,2433 / 0,2169 / 0,1764 / 0,1084 (ebenso).

**Zweiter Blattwert, Endstand Seed 2 (3.000 Blaetter):** Summe minus 1 je Runde +0,090 [0,085; 0,096] / +0,155
[0,148; 0,164] / +0,158 [0,148; 0,168] / +0,161 [0,150; 0,172] / +0,097 [0,084; 0,109]; gepoolt Seite am Zug
+0,070, andere +0,065, Korrelation -0,853. Je Runde Seite am Zug / andere: +0,037 / +0,053, +0,077 / +0,078,
+0,100 / +0,058, +0,095 / +0,066, +0,027 / +0,070. Der Befund aus par.6.4 haelt; der Seitenunterschied in R5 ist
kleiner als am Zwischenstand von 19:48 (dort +0,002 / +0,096 auf 239 Blaettern).

**Registrierte Leseregel (par.7f der Metrik-Validierung), woertlich angewendet:** Blatt-Faktor ausserhalb der
Spanne zwischen den Fit-Haelften der gespielten Stellungen in s1 in R1 und R3, in s2 in allen fuenf Runden; also
in mindestens zwei Runden und beiden Seeds. Nach dem Wortlaut hiesse das "die Kalibrierung der Suche sitzt
woanders als die der gespielten Linie".

**ENTSCHIEDEN (Nutzer 2026-12-08, auf die Vorlage beider Lesungen: *"Ja, Partien reichen"*): kuenftige Fits laufen auf gespielten Partien in Arena-Form, ohne Blatt-Stichprobe als Fit-Basis.** Die woertliche Lesung der Regel wird nicht uebernommen. Begruendung der Sitzung: der Massstab der Regel
taugt nicht. Die Spanne zwischen zwei Haelften ist selbst eine Zufallsgroesse und in s2 R5 gleich 0,000; daran
gemessen liegt jeder Wert "ausserhalb". Mit Intervallen ueber Partien ueberlappen gespielte und Blatt-Steigung in
jeder Runde und beiden Seeds (Tabelle oben), und die Abweichung hat ueber die Seeds kein einheitliches Vorzeichen
(R3: Blaetter hoeher in s1, tiefer in s2; R4 umgekehrt). Die Blatt-Intervalle sind bei gleicher Partienzahl 2-
bis 5-mal so breit wie die der gespielten Stellungen. Lesung der Sitzung: kein Hinweis, dass die Suche anders
kalibriert ist als die gespielte Linie; die Blatt-Stichprobe loest bei diesem Umfang nichts auf, was die
gespielten Partien nicht schaerfer zeigen. Fuer kuenftige Fits (g2-b84 / g2-b85, par.7) reichen danach die
gespielten Partien in Arena-Form; der zweite Blattwert braucht die Stichprobe weiter, aber mit kleinem Umfang.

**Befund Stauchung an g2-b28 (Methodentest, par.7):** R4 und R5 mit 1 vertraeglich; R2 in beiden Seeds und beiden
Basen bei 0,74 bis 0,84; R3 0,88 bis 0,95 gespielt; R1 0,8 mit breitem Intervall. Der Versatz ist in jeder Runde
und beiden Seeds da.

### par.6.7 Runde-1-Blick: g2-b28, g2-b74, g2-b87 und die Stufe-1-Bloecke von g2-b87 (2026-12-08)

**Aufbau.** Sonde `tools/probes/round_block_near_target_probe.py`, nur Vorwaertspaesse, je Seed alle 1.500
Partien des registrierten Laufs in Arena-Form (Seed 1 ohne die 10 Dateien `_1008_*` / `_1014_*`), Netze g2-b28sN,
g2-b74sN, g2-b87sN, Lehrer des nahen Ziels g2-b28sN; dazu die Stufe-1-Bloecke
`models/round_margin_blocks_g2-b87sN_r.pth` auf `g2-b25sN_p_ep2` (Pruefsumme von der Sonde gegen den Block
geprueft). n je Runde 58.676 bis 66.218 (s1) und 58.831 bis 66.060 (s2) Stellungen, Intervalle 95 Prozent ueber
Partien. Artefakte `evaluations/artifacts/round_block_near_target_g2-b28s{1,2}_r1view.json`. Laufzeit 808,6 s /
783,9 s (2 Threads, davon Datenaufbau 673,6 s / 659,4 s); das Feld `gebremst` in beiden Artefakten nennt
faelschlich ein laufendes Self-Play (alter Vorgabetext der Sonde, behoben): Seed 1 lief neben einer anderen
Auswertung, Seed 2 ueberwiegend allein.

**(1) Stufe-1-Bloecke gegen das echte Rundenergebnis** (Ziel: Rest der Runde ab der Stellung, Punkte, Sicht der
Zeile; so gebildet wie im Training, Angabe des Agenten mit Pruefstelle `engine/py/margin_form_teacher.py:108-122`,
von der Sitzung nicht nachgelesen):

| Runde | Steigung s1 | Steigung s2 | Vorhersage minus Ziel s1 / s2 (Punkte) | erklaert s1 / s2 |
| --- | --- | --- | --- | --- |
| R1 | 1,03 [0,98; 1,09] | 1,02 [0,97; 1,07] | +0,30 / +0,22 | 0,14 / 0,13 |
| R2 | 1,05 [1,01; 1,10] | 1,02 [0,98; 1,07] | +1,05 / +0,93 | 0,22 / 0,24 |
| R3 | 1,10 [1,06; 1,14] | 1,09 [1,04; 1,13] | +1,88 / +1,93 | 0,33 / 0,31 |
| R4 | 1,04 [1,01; 1,08] | 1,00 [0,96; 1,04] | +1,81 / +2,26 | 0,40 / 0,38 |

Die Intervalle des Fehlers schliessen 0 in jeder Runde aus (z.B. R1 s1 [0,286; 0,315]). Zentraler
50-Prozent-Bereich trifft 0,57 / 0,51 / 0,48 / 0,48 (s1) und 0,54 / 0,53 / 0,46 / 0,47 (s2), 90-Prozent-Bereich
0,94 / 0,91 / 0,87 / 0,88 und 0,93 / 0,92 / 0,87 / 0,87.

**(2) Fertige Bloecke gegen fernes Ziel (Partieende), Steigung s1 / s2:**

| Runde | g2-b28 | g2-b74 | g2-b87 |
| --- | --- | --- | --- |
| R1 | 0,80 [0,60; 1,00] / 0,79 [0,60; 0,98] | 0,73 [0,55; 0,91] / 0,73 [0,55; 0,90] | 0,77 [0,59; 0,95] / 0,71 [0,55; 0,88] |
| R2 | 0,78 [0,69; 0,88] / 0,74 [0,65; 0,83] | 0,78 [0,69; 0,87] / 0,80 [0,70; 0,89] | 0,86 [0,76; 0,96] / 0,81 [0,71; 0,91] |
| R3 | 0,95 [0,89; 1,01] / 0,88 [0,81; 0,94] | 0,94 [0,88; 1,00] / 0,87 [0,81; 0,93] | 1,01 [0,94; 1,08] / 0,96 [0,88; 1,02] |
| R4 | 0,97 [0,93; 1,00] / 0,94 [0,90; 0,98] | 0,95 [0,92; 0,99] / 0,95 [0,90; 0,98] | 1,07 [1,03; 1,11] / 1,05 [1,00; 1,09] |

**(3) Fertige Bloecke gegen nahes Ziel, Steigung und erklaerter Anteil in R1 und R2, s1 / s2:** g2-b28 R1 0,86
[0,80; 0,93] / 0,76 [0,70; 0,83], erklaert 0,117 / 0,064; g2-b87 R1 0,87 [0,81; 0,92] / 0,77 [0,72; 0,82],
erklaert 0,164 / 0,133; g2-b74 R1 0,82 / 0,73, erklaert 0,111 / 0,047. R2: g2-b28 0,82 / 0,84 (erklaert 0,196 /
0,224), g2-b87 0,91 / 0,91 (0,267 / 0,309), g2-b74 0,82 / 0,90 (0,184 / 0,295).

**(4) Versatz:** das Mittel des Blockwerts minus 0,5 liegt bei allen drei Netzen gleich: R1 +0,03 bis +0,04, R2
+0,065 bis +0,083, R3 +0,082 bis +0,103, R4 +0,081 bis +0,090.

**Befund.**

- Die Information fuer Runde 1 ist da: ein Block, der das Ergebnis seiner Runde lernt, trifft es auf sauberem
  Spiel mit Steigung 1 in beiden Seeds, mit engem Intervall. "Runde 1 nicht aufloesbar" galt fuer das ferne Ziel,
  nicht fuer die Runde selbst.
- Der Versatz steckt schon im Rundenergebnis: die Stufe-1-Bloecke sagen der Seite am Zug in jeder Runde mehr
  Punkte voraus, als sie auf sauberem Spiel holt (+0,2 bis +0,3 in R1, rund +1 in R2, rund +2 in R3 / R4). Er ist
  also kein Effekt der Naht oder der Rest-Margin. Ursache UNGEPRUEFT.
- Die Blockform von g2-b87 bringt die Steigung der fertigen Bloecke in R2 bis R4 naeher an 1 (R4 leicht darueber),
  in Runde 1 nicht: dort bleiben alle drei Netze bei 0,7 bis 0,8 gegen das ferne und 0,76 bis 0,87 gegen das nahe
  Ziel. Im erklaerten Anteil gegen das nahe Ziel ist g2-b87 in R1 und R2 in beiden Seeds der beste.
- g2-b74 ist von g2-b28 nicht unterscheidbar (s1) bzw. uneinheitlich (s2).
- Der Versatz ist von der Blockform unabhaengig.
- KORREKTUR zu par.6.2: die Steigung von g2-b28s1 gegen das nahe Ziel in R1 ist auf allen 1.500 Partien 0,86
  [0,80; 0,93], nicht 0,96 [0,84; 1,08] wie auf den 400 Partien des ersten Blicks.

**Grenzen.** Das nahe Ziel traegt den Fehler des Lehrers (g2-b28) an der Naht. Die Stufe-1-Bloecke liegen auf dem
Rumpf g2-b25, nicht auf einem Stufe-2-Stand (par.7). Ein Netz-Seed je Zeile, zwei Seeds.

## par.7 Wohin die Korrektur geht (Nutzer 2026-12-08)

- **Keine Stauchungs-Arena auf g2-b28.** Die in `PREREG_entity_value_metric_validation.md` par.7f vorgemerkten
  Kennungen g2-b79 / g2-b80 und w10 / w11 werden NICHT verfolgt und bleiben unvergeben (Nutzer 2026-12-08: *"die
  haben wir ja schon bei b81+ drinnen"*). Die Stauchung ist bei g2-b81 und folgenden als bedingter eigener Schritt
  registriert: Faktoren je Netz neu gefittet, gestauchte Seite des Gewinners
  (`PREREG_entity_brier_minimum_teacher.md` par.3, Absatz "Stauchung"). Gebaut ist sie dort noch nicht: von den
  vorliegenden Specs traegt nur g2-b78 das Feld `leaf_value_round_scale` (2026-12-08 an `models/g2-b7*`,
  `g2-b87*` nachgelesen; Specs zu g2-b81 bis g2-b86 liegen nicht vor).
- **Was diese Prereg dorthin liefert:** die Fit-Basis. Kalibriert wird auf eigenen Partien in Arena-Form
  (par.6.5); ob die Blatt-Stichprobe noetig ist oder die gespielten Partien reichen, beantwortet der Vergleich
  nach dem Endstand von Seed 2 (par.4).
- **Die Frage "wird eine Korrektur je Runde Teil des Rezepts?"** wird damit nicht hier entschieden, sondern am
  Gewinner von g2-b81 und folgenden. Diese Prereg schliesst mit der Fit-Basis.
- **Einordnung (Nutzer 2026-12-08: *"die rundenbloecke werden wir daraus nehmen. aber schau dir die b81+ reihe an.
  dann weisst du wo die reise hingeht"*, dann *"ich denk b84/b85 lohnt sich dann eher als naechsten schritt
  hier"*).** Kalibriert wird am Ende ein zusammengesetztes Netz: Rumpf, Policy und Hauptkopf aus Stufe 2
  (g2-b82 / g2-b83), Rundenbloecke darauf (Stufe 3, g2-b84 / g2-b85; die Blockform von g2-b87 waere dort ein
  eigener, eigens zu registrierender Schritt), Stauchung zuletzt (`PREREG_entity_brier_minimum_teacher.md` par.3).
  g2-b28 und g2-b87 sind beide nicht dieses Netz: die Faktoren und Versatz-Zahlen aus par.6 sind METHODENTEST,
  keine Rezeptwerte.
- **Naechster Schritt dieser Prereg: g2-b84 / g2-b85, sobald sie vorliegen (NICHT gelaufen, Netze existieren am
  2026-12-08 nicht).** Je Arm und Seed Partien in Arena-Form wie par.4 (Umfang und ob mit Blatt-Stichprobe: nach
  dem Vergleich der Fit-Basen an g2-b28), Fit von Steigung und Achsenabschnitt je Runde mit Intervall ueber
  Partien, zweiter Blattwert. Die Arena gestaucht gegen ungestaucht laeuft an diesem Netz; offen aus par.6: der
  Fit liegt auf sauberem Spiel naeher an 1 als die Faktoren von g2-b78, w8 hat mit diesen staerkeren Faktoren
  aber +2,43 Punkte je Partie gebracht (Zahl aus `PREREG_entity_value_metric_validation.md` par.8.7). Ob die
  Stauchung als Kalibrierung wirkt oder als Gewichtsverschiebung vom Wert zur Policy, ist UNGEPRUEFT; eine Seite
  mit den staerkeren Faktoren neben der gefitteten wuerde das trennen. Arme und Kennungen dafuer sind nicht
  registriert.
