<!-- STATUS: OFFEN | Frage: Liest die Suche den Blattwert des Netzes je Runde auf der richtigen Skala, und wird eine gemessene Korrektur je Runde (Spec-Feld leaf_value_round_scale) Teil des Rezepts? | Beleg: Ueberkonfidenz kostet im Spiel (w7 +3,42, w8 +2,43 Punkte je Partie, PREREG_entity_value_metric_validation.md par.8.6 / par.8.7). Fit-Basis eigene Partien und Suchblaetter von g2-b28: Seed 1 fertig, Seed 2 LAEUFT (par.4). Zwischenstaende: Blatt-Steigung in R3 bis R5 mit 1 vertraeglich, R1 nicht aufloesbar (par.6.1); beide Sichten am Blatt gleich optimistisch, Summe 1,09 bis 1,19 (par.6.4). Offen: Endstand Seed 2, Verdikt. -->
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
- **Stattdessen (Vorschlag der Sitzung):** der Faktor fuer Runde 1 kommt aus den eigenen Partien (Stufe 1, rund
  60.000 Stellungen in Runde 1 je Seed, Herleitung), sofern Runde 2 bis 5 zeigen, dass Blatt- und Partie-Faktoren
  zusammenpassen; sonst bleibt Runde 1 auf 1.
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
