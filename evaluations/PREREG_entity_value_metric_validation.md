<!-- STATUS: ENTSCHIEDEN | Frage: Welche Offline-Kennzahl des Wert-Turms sagt die Spielstaerke voraus, wenn sich zwei Netze nur im Wert-Turm unterscheiden, und ab welcher Groesse ist ein Brier-Unterschied in der Arena sichtbar? | Beleg: Grosser Abstand (0,01 bis 0,02): der Brier gibt die Richtung (par.8.3, par.8.5). Abstand 0,001 bis 0,002: keine Kennzahl sagt das Spiel voraus, auch K8a, K8c, K9 nicht; die gepaarte Arena entscheidet (par.9). Abgeschlossen 2026-12-14, W2 entfaellt. -->
# Entity-Linie: Welche Kennzahl des Wert-Turms traegt? (Wert-Tausch-Arena als Massstab)

Angelegt 2026-12-05, VOR der ersten Wert-Tausch-Arena. Nutzer 2026-12-05: *"Wir brauchen eine Kennzahl/Methode auf
die wir uns zuverlaessig stuetzen koennen. Brier ist schon korrekt (und schnell berechnet), erzaehlt aber nicht die
gesamte Geschichte"*, und: *"Insbesondere wenn wir nun weiter mit einem verteilungskopf rechnen"*.

## par.1 Anlass und Vorgeschichte

- Das Wert-Programm an den Tuermen (`PREREG_entity_shared_base_towers.md` par.5b bis par.5e) entscheidet seine Arme
  mit dem Brier-Wert der Siegwahrscheinlichkeit in R3-R5. Die Arme unterscheiden sich darin am besten Stand um
  hoechstens rund 0,001 (g2-b47, g2-b48 gegen ihren Bezug; Artefakte `towers_val_eval_g2-b4{7,8}*.json`), waehrend
  der Verfall ueber die Epochen 0,01 bis 0,02 betraegt. Ob einer dieser Betraege das Spiel bewegt, ist nicht gemessen.
- Was der Brier-Wert nicht sieht (Herleitung, nicht gemessen): (a) er bewertet den Betrag der Siegwahrscheinlichkeit
  ueber ganze Partien, die Suche braucht die Ordnung von Geschwister-Stellungen; (b) er liest aus der Verteilung des
  Margin-Kopfs (111 Bereiche) eine einzige Zahl, die Suche liest mit Blatt `eu` den Nutzen-Erwartungswert derselben
  Verteilung; (c) er ist in R1 zu rund 97 Prozent Rauschen des Ausgangs (`brier_const` 0,2500 gegen Netz 0,2420).
- Vorgeschichte, die dieser Entwurf beachtet:
  - `PREREG_value_rank_metric.md` (2D-Linie, 2026-08): Kendall-Tau der Wertkopf-Rangfolge gegen das Q einer tiefen
    Suche, NICHT validiert (2 von 6 Richtungen). Eine Rangfolge-Kennzahl gegen ein Such-Orakel ist also kein
    Selbstlaeufer.
  - `PREREG_deep_search_disagreement_precheck.md`: die tiefe Suche ist ueber Determinisierungen selbst instabil; als
    Massstab fuer einzelne Zuege taugt sie nicht ohne Weiteres.
  - `PREREG_entity_g2_lambda_sweep.md` par.4: kein Sweep-Punkt des Wertziels war in der Arena von g2-b28
    unterscheidbar.
  - Ablauf `mosaic-measurement-run`: fuer Wert-Aenderungen gibt es keinen validierten Offline-Praediktor.
- Folge fuer die Bauform: der Massstab ist das Spiel selbst, nicht ein zweites Offline-Mass. Erst wenn feststeht,
  welcher Offline-Unterschied in der Arena ankommt, wird eine Kennzahl zur Entscheidungsmetrik.

## par.1a Bestand: was es neben dem Brier-Wert gibt (Stand 2026-12-05)

Nutzer 2026-12-05: *"Sprich wir haben bis dato keine kennzahl ausser brier? Nichts was uns sonst Auskunft geben
kann? Schwach"*, und: *"Schreib mir eine prereg fuer die Wert kennzahl. Dann haben wir es zumindest sauber
dokumentiert"*. Diese Datei ist diese Vorregistrierung; der Absatz haelt den Bestand fest.

| Kennzahl | misst | Rolle im Wert-Programm bisher | gegen die Arena geprueft (Entity-Linie) |
|---|---|---|---|
| Brier der Siegwahrscheinlichkeit (R3-R5) | Betrag der Siegchance gegen den Ausgang | Entscheidungsmetrik aller Arme (`PREREG_entity_shared_base_towers.md` par.6) | nein |
| Verfall (Brier Epoche 8 minus bester Stand) | Verschlechterung ueber die Epochen | Pflicht-Kennzahl je Arm | nein |
| Train/Val-Luecke | Auswendiglernen der Trainingspartien | Pflicht-Kennzahl je Arm | nein |
| Kalibrierungs-Steigung | zu scharf / zu flach | mitberichtet seit g2-b48 | nein |
| gelernte Streuung je Runde | Breite der Margin-Verteilung | einmal ausgezaehlt (g2-b25, fuer g2-b47) | nein |
| U-Brier, Log-Verlust am Zielbereich | Blattwert `eu`, ganze Verteilung | Werkzeug vorhanden, in den Tuerme-Reihen nicht gelesen | nein |
| CRPS, Trennschaerfe (AUC) | Abstand in Punkten, reine Ordnung | gebaut 2026-12-05 (`tools/probes/value_tower_metrics.py`) | nein |
| Arena | Spielstaerke | einmal an den Tuermen: g2-b41 gegen g2-b28 | ist der Massstab |

- **Gemeinsame Schwaeche aller Offline-Zeilen:** sie vergleichen mit dem Partie-Ausgang derselben Val-Zeilen und sind
  darum Spielarten einer Frage (wie gut sagt das Netz das Endergebnis voraus). An W1 zeigen alle in dieselbe Richtung
  (`evaluations/artifacts/value_tower_metrics_w1.json`: Brier, Log-Verlust, CRPS und beide AUC in R2-R5 in beiden
  Seeds signifikant schlechter an Epoche 8). Keine davon fragt, ob das Netz der Suche bei der Zugwahl hilft.
- **Warnsignal, das bisher nicht als solches gelesen wurde:** der einzige Arena-Befund der Tuerme widerspricht der
  Offline-Lesung. g2-b41 war offline beim Wert "weder besser noch schlechter" und bei der Policy "besser" und hat
  die Arena gegen g2-b28 verloren (`PREREG_entity_shared_base_towers.md` par.5, ERGEBNIS STUFE 2). Der Vergleich
  ist nicht sauber (anderes Netz, A1 auf beiden Seiten), er haette aber gereicht, die Kennzahl vor weiteren Armen zu
  pruefen.
- **2D-Linie (Projektgedaechtnis 2026-07-28, in dieser Sitzung nicht nachgeprueft):** zwei POLICY-Kennzahlen gegen
  ein Such-Orakel sagten die Arena 7 von 7 voraus; fuer den Wertkopf trug nichts. Die Werkzeuge liegen nicht mehr im
  Baum und sind fuer die Entity-Linie nicht nachgebaut (`PREREG_entity_net_tiling.md` par.12, Wiedervorlage).

## par.2 Massstab: die Wert-Tausch-Arena

- Phase 2 der Tuerme trainiert nur den Wert-Turm (S3); Basis (S1) und Policy-Turm (S2) sind eingefroren. Zwei
  Staende derselben Basis unterscheiden sich darum nur im Wert-Turm, und eine Arena zwischen ihnen misst den
  Wert-Turm allein, ohne Kopftausch-Sonderweg.
- **Voraussetzung, geprueft 2026-12-05** mit `tools/probes/towers_value_swap_check.py` (Grundmenge Tensoren aus
  `model_state`): je Seed g2-b35sN_p2row_ep1 gegen _ep8, g2-b35sN_p1_ep8 gegen g2-b35sN_p2row_ep1, g2-b38sN_ep1 gegen
  g2-b35sN_p2row_ep1: 58 Tensoren ausserhalb S3 bitgleich, 13 in S3 verschieden. Die Kette wiederholt die Pruefung
  vor jeder Arena.
- **Aufbau** (Kette `tools/chains/entity_g2_value_swap_arena.ps1`): Export beider Staende mit Blatt `eu` OHNE A1.
  Ohne A1 liest die Suche in allen Runden den Hauptkopf, also genau die Groesse, auf der die Offline-Kennzahlen
  gerechnet werden (g2-b41 lief MIT A1, dort liest die Suche in R1-R4 die Rundenbloecke; die Ergebnisse sind darum
  nicht mit g2-b41 vermengbar). Paritaet je Export (`tools/probes/towers_parity.py --leaf eu`). Arena je Seed: feste
  200 Paare (400 Partien, 40 Bloecke zu 5 Paaren), @400, c_puct 1,5, h1 0,65, Basis-Seed 20263101, tract auf beiden
  Seiten, Spec beider Seiten `models/g2-b28sN.spec.json`, `--board-calls parallel`.
- **Entscheidungsmetrik der Arena:** Margin B minus A in Punkten, Mittel ueber Blockmittel, gepoolt ueber beide Seeds
  (80 Bloecke). z <= -2: B spielt schlechter; z >= 2: B spielt besser; sonst nicht unterscheidbar. Dazu je Seed,
  je Runde (`arena_round_breakdown.py`) und die sechs Standard-Kennzahlen.
- **Kosten** (Planungsgroesse aus g2-b41, `docs/measured_runtimes.md`): rund 9.100 s je Seed, je Paar also rund 5 h;
  neben einem Training GEBREMST.

## par.3 Paare (festgelegt vor der ersten Arena)

A ist jeweils der Stand mit dem besseren Brier. Brier-Abstand B minus A auf dem Tessa-Val-Satz (302.995
Wert-Zeilen, 150 Dateien, Einheit Brier der Siegwahrscheinlichkeit, R1 / R2 / R3 / R4 / R5, ungepaart aus
`towers_val_eval_g2-b35sN_{p1,p2row}.json` und `towers_val_eval_g2-b38sN.json`):

| Paar | A | B | Seed 1 | Seed 2 | Was es prueft |
|---|---|---|---|---|---|
| W1 | g2-b35sN_p2row_ep1 | g2-b35sN_p2row_ep8 | +0,0018 / +0,0137 / +0,0183 / +0,0191 / +0,0129 | +0,0015 / +0,0122 / +0,0182 / +0,0216 / +0,0147 | Verfall ueber die Epochen (Breite 512), groesster Abstand in R2-R4 |
| W2 | g2-b35sN_p2row_ep1 | g2-b35sN_p1_ep8 | +0,0107 / +0,0087 / +0,0099 / +0,0126 / +0,0196 | +0,0093 / +0,0089 / +0,0102 / +0,0125 / +0,0193 | Wert-Turm aus Phase 1, Abstand in allen Runden, am groessten in R5 |
| W3 | g2-b38sN_ep1 | g2-b38sN_ep8 | +0,0022 / +0,0083 / +0,0110 / +0,0106 / +0,0021 | +0,0003 / +0,0080 / +0,0128 / +0,0088 / +0,0014 | Verfall auf Breite 128 (Bezug der Folgearme), mittlerer Abstand |
| W4 | g2-b35sN_p2row_ep1 | g2-b38sN_ep2 | +0,0017 / +0,0032 / +0,0013 / +0,0014 / +0,0008 | nicht gelesen | Abstand in der Groesse der Arm-Unterschiede (Kontrolle der Aufloesung) |

- **Reihenfolge:** W1, dann W2 (Pflicht). W3 und W4 legt der Koordinator nach W1 und W2 fest; W4 ist nur sinnvoll,
  wenn mindestens W1 oder W2 entschieden ist.
- Die Abstaende von W1 und W2 sind das Zehn- bis Zwanzigfache der Unterschiede zwischen den Armen des
  Wert-Programms. Sie sind die Positivkontrolle: zeigt die Arena hier nichts, dann erst recht nicht bei 0,001.

## par.4 Kandidaten-Kennzahlen

Alle Kandidaten werden fuer die Staende der Paare aus par.3 auf dem Tessa-Val-Satz gerechnet, je Runde, gepaart
mit Datei-Bootstrap (1000 Ziehungen), aus den Dumps von `tools/checkpoint_val_eval.py --dump-predictions`.

| Nr. | Kennzahl | liest | Werkzeug |
|---|---|---|---|
| K1 | Brier der Siegwahrscheinlichkeit | V_P | Bestand (`checkpoint_val_eval.py`) |
| K2 | Kalibrierungs-Steigung | V_P und E[u] | Bestand (`tools/probes/win_prob_calibration_slope.py`) |
| K3 | U-Brier: quadratischer Fehler von E[u] gegen u(M*) | den Blattwert der Suche bei Blatt `eu` | Bestand (`tools/eu_offline_metric.py`) |
| K4 | Log-Verlust der Verteilung am Zielbereich (`margin_nll`) | alle 111 Bereiche | Bestand (Dump-Feld) |
| K5 | CRPS der Margin-Verteilung gegen M* (Punkte) | alle 111 Bereiche, mit Abstand zwischen den Bereichen | Neubau |
| K6 | Trennschaerfe (AUC): Anteil der Paare aus gewonnener und verlorener Stellung derselben Runde, in denen die gewonnene den hoeheren Wert hat; fuer V_P und E[u] | nur die Ordnung, nicht den Betrag | Neubau |
| K7 | gelernte Streuung der Verteilung gegen die tatsaechliche Streuung (`net_std`, `sigma`) | die Breite der Verteilung | Bestand (`tools/probes/margin_round_spread.py`) |
| K8 | Geschwister-Kennzahlen auf der Suche (Zugabweichung der Suche mit Turm A gegen Turm B; Rangfolge der Folgestellungen) | was die Suche tatsaechlich verbraucht | NICHT gebaut; Bauform wird erst nach W1 und W2 festgelegt (Vorgeschichte par.1) |

K5 und K6 kommen in ein neues Werkzeug `tools/probes/value_tower_metrics.py`; es liest dieselben Dumps und rechnet
K1 und K4 zur Gegenprobe mit.

## par.5 Leseregeln (vor dem Ergebnis festgelegt)

1. **Sieht die Arena den Wert-Turm ueberhaupt?** W1 und W2, je gepoolt.
   - Beide nicht unterscheidbar (|z| < 2): Brier-Abstaende bis 0,02 im Wert-Turm bewegen das Spiel bei @400 nicht
     messbar (Aufloesung der Arena: das gepoolte Intervall wird berichtet). Dann traegt kein Arm des Wert-Programms
     seine Entscheidung aus einem Brier-Unterschied von 0,001; die Leseregel "besser / schlechter nach Brier" in
     `PREREG_entity_shared_base_towers.md` par.6 verliert ihre Torfunktion fuer Wert-Arme, und der Nutzer entscheidet,
     ob das Wert-Programm an anderer Stelle weitergeht (Suchseite, Policy, Daten).
   - Mindestens eines entschieden in Richtung des Brier (B schlechter): der Brier-Wert ist bei grossem Abstand in der
     Richtung bestaetigt. Aus W1 bis W3 wird die Umrechnung "Margin-Punkte je 0,01 Brier" berichtet (drei Punkte,
     als Groessenordnung, kein Fit mit Fehlerbalken). Daraus folgt die kleinste Brier-Differenz, die eine Arena mit
     400 Partien je Seed sehen kann; Arm-Unterschiede darunter heissen "gleich".
   - Eines entschieden GEGEN den Brier (B besser): der Brier-Wert fuehrt in die Irre; das Wert-Programm haelt an, bis
     ein Kandidat aus par.4 die Richtung erklaert.
2. **Welcher Kandidat traegt?** Je Paar und Kandidat das Vorzeichen des gepaarten Offline-Unterschieds gegen das
   Vorzeichen der Arena. Ein Kandidat, der einer ENTSCHIEDENEN Arena widerspricht, scheidet aus. Mit hoechstens vier
   Paaren ist p < 0,05 nicht erreichbar (ab 6 von 6); das Ergebnis ist eine Sichtung, keine Validierung, und wird
   so benannt. Zusaetzlich berichtet: Rangfolge der Paare nach Kandidat gegen Rangfolge nach Arena-Margin.
3. **Runden:** die Arena-Aufschluesselung je Runde wird neben die Kennzahl je Runde gelegt (W1 hat seinen Abstand in
   R2-R4, W2 in R1 und R5). Das ist beschreibend; eine Zuordnung "Runde X traegt" braucht eine eigene Messung.
4. **Nicht vermengen:** Ergebnisse gelten fuer Blatt `eu` ohne A1 bei @400 und fuer den Vergleich innerhalb
   derselben Basis. Aussagen ueber A1-Netze oder ueber andere Sims-Zahlen folgen daraus nicht.

## par.6 K8: Kennzahlen auf der Suche (Entwurf, nicht gebaut)

Gebaut wird erst nach W1 und W2 (par.4); der Entwurf steht hier, damit er vor den Ergebnissen feststeht.

- **K8a Zugabweichung (Empfindlichkeit, ohne Richtung):** feste Stichprobe von Drafting-Stellungen aus Tessa-Val-
  Partien, gleich viele je Runde. Auf jeder Stellung sucht dasselbe Netz einmal mit Wert-Turm A und einmal mit B,
  @400, gleicher Seed. Kennzahl: Anteil der Stellungen mit verschiedenem gewaehltem Zug, je Runde (Grundmenge
  Stellungen, Einheit Anteil). Sie sagt, wie oft der Wert-Turm die Entscheidung ueberhaupt aendert, nicht welcher
  besser ist; ein Arm, der gegen seinen Bezug fast nie anders zieht, kann in der Arena nicht weit weg liegen.
  Kontrolle: derselbe Turm gegen sich selbst mit zwei Seeds (Rauschboden der Suche).
- **K8b Ausgang an den Abweichungen (Richtung):** nur auf den Stellungen, an denen A und B verschieden ziehen, beide
  Zuege mit einem festen dritten Spieler unter gemeinsamen Zufallszahlen zu Ende spielen, mehrfach; Kennzahl: mittlere
  Endmargin "Zug von A minus Zug von B" mit Stellung als Block. Das ist eine Arena, die nur dort spielt, wo sich die
  Tuerme unterscheiden.
- **Nicht vorgesehen:** Rangfolge gegen das Q einer tiefen Suche (par.1, durchgefallen und als Massstab instabil).
- **UNGEPRUEFT vor dem Bau:** ob ein Such-Einstieg auf gespeicherten Stellungen ein Tuerme-ONNX annimmt
  (`net_search_state_json` laedt ueber `Net::load_auto`), ob die Val-Records den vollen Zustand tragen, und was K8b
  je Stellung kostet. Validiert wird K8 an denselben Paaren W1 bis W4 nach par.5 Punkt 2.
- **Voraussetzungen GELESEN 2026-12-06 (Code und ein Val-Record, nichts gebaut):**
  1. Tuerme-ONNX im Such-Einstieg: ja. `net_search_states_json_batch` (engine/src/lib.rs:1428) laedt wie die Arena
     ueber `Net::load_auto` (lib.rs:1391 im Einzel-Einstieg, self_play.rs `run_net_vs_net_arena`), einmal fuer viele
     Stellungen. Grenze: der Einstieg sucht ueber `net_search_with_tree` mit `SearchConfig::from_env()`
     (net_mcts.rs:10249-10262), nicht mit einer Spec-Datei. Damit K8a die Suche der Arena misst, muss die Spec ueber
     die Umgebung gesetzt oder ein Einstieg mit Spec-Parameter ergaenzt werden (Bauentscheid, offen).
  2. Zustand in den Val-Records: nur der einfache Zustand. Ein Record aus
     `selfplay_v35-b16-policy-s400-k12_20261122_0250_g30.pkl` (n = 1 Record von 2.010 angesehen) traegt `state` ohne
     ein einziges `*_exact`-Feld und keinen Zug-Seed. Folge: der arena-gleiche Einzelentscheid
     `net_arena_choice_state_json` (lib.rs:1643, verlangt die exakten Felder) ist auf Val-Records nicht nutzbar; der
     Stapel-Einstieg mischt die verdeckten Bestaende aus dem Seed neu (`json_to_state`). Fuer K8a reicht das, weil
     beide Tuerme dieselbe Rekonstruktion mit demselben Seed sehen; es ist aber nicht die Stellung der Partie.
     NACHTRAG 2026-12-10: gilt fuer den Bestand. Neue Records tragen `state_exact_fields` (seit 2026-12-06) sowie
     `game_seed` und `search_seed` (seit 2026-12-10), `PREREG_entity_g3_window.md` par.7; die g2-Korpora noch nicht.
  3. Kosten von K8b: nicht gemessen. Ein Ausspiel-Einstieg ab gespeicherter Stellung mit gesetztem ersten Zug ist
     nicht gesucht worden; das ist der eigentliche Bauaufwand von K8b.

- **K8a GEBAUT, erster Lauf an W1 Seed 1 (2026-12-06).** Werkzeug `tools/probes/value_tower_move_divergence.py`,
  Artefakt `evaluations/artifacts/value_move_divergence_w1_s1.json` (Zahlen dort nachgelesen).
  - **Suchweg, abweichend vom Entwurf:** die Spec laesst sich NICHT ganz ueber die Umgebung setzen
    (`node_kind_net_sims`, `stack_chance` und der Bauer-Vorzug haben keinen Umgebungs-Knopf; Befund des
    Bau-Agenten mit Fundstellen im Artefakt, Feld `spec_uebertragung`, vom Koordinator nicht im Code nachgelesen).
    Der Zug wird deshalb ueber `FrozenWorkerEngine(modell, spec).choose(...)` gewaehlt, also ueber die
    Auswahl-Funktion der Arena mit Spec-Datei; der Val-Zustand wird je Stellung EINMAL mit
    `state_json_to_exact_json(state, recon_seed)` determinisiert, A, B und die Kontrolle sehen dieselbe Welt.
  - **Stichprobe:** 500 Drafting-Stellungen (100 je Runde) aus 438 Partien des Tessa-Val-Satzes, mehr als eine
    legale Aktion, hoechstens eine Stellung je Partie und Runde; die Rotationsstufe FEHLT (der einfache Zustand
    traegt die schwebende Kuppelwahl nicht; 24.000 Records ausgeschlossen).
  - **Ergebnis** (A = `g2-b35s1_p2row_ep1`, B = `_ep8`, Spec `g2-b28s1`, @400 Basis, nativ; Grundmenge Stellungen,
    Einheit Anteil mit verschiedenem Zug, SE mit Partie als Block; Rauschboden = A gegen A mit zweitem Such-Seed):

    | Runde | n | A gegen B | Rauschboden | mittl. Abstand Wurzelwert A/B |
    | --- | --- | --- | --- | --- |
    | R1 | 100 | 0,530 (SE 0,050) | 0,240 (0,043) | 0,050 |
    | R2 | 100 | 0,620 (0,049) | 0,220 (0,042) | 0,092 |
    | R3 | 100 | 0,610 (0,049) | 0,140 (0,035) | 0,100 |
    | R4 | 100 | 0,550 (0,050) | 0,170 (0,038) | 0,111 |
    | R5 | 100 | 0,390 (0,049) | 0,120 (0,033) | 0,082 |
    | gesamt | 500 | 0,540 (0,022) | 0,178 (0,017) | 0,087 |

    Von den 270 verschiedenen Zuegen unterscheiden sich 33 nur in der Mond-Reihenfolge (Kontrolle: 9 von 89). Der
    Wurzelwert stammt vom Stapel-Einstieg (ohne `stack_chance` und Vorzug), er ist Nebengroesse.
  - **Lesart (Koordinator):** am Paar W1, das in der Arena mit -16,71 Punkten entschieden ist (par.8.3), zieht die
    Suche an gut der Haelfte der Stellungen anders, dreimal so oft wie der Rauschboden. K8a ist an diesem Paar also
    EMPFINDLICH. Mehr folgt daraus nicht: ein einzelnes, sehr weit auseinanderliegendes Paar zeigt nicht, ob K8a
    feiner aufloest als der Brier, und die Richtung liefert sie nicht (dafuer K8b).
  - **Kosten:** 1.051,3 s Wanduhr fuer 500 Stellungen (2,10 s je Stellung, 6 Prozesse, GEBREMST neben einem
    GPU-Training), davon rund 116 s Lesen der 150 Val-Dateien.
  - **Ungeprueft:** ob die Knotenart aus `valid_actions` der rekonstruierten Stellung entspricht; wie weit die
    Rekonstruktion von der Stellung der Partie abweicht. Angesetzt: W1 Seed 2 und W4 beide Seeds
    (`value_move_divergence_w1_s2.json`, `_w4_s{1,2}.json`); W4 ist die Gegenprobe an einem Paar mit kleinem
    Brier-Abstand.
- **K8a an W1 Seed 2 und an W4 beide Seeds (registriert 2026-12-06).** Gleiche Bauform wie oben: je Lauf n 500
  Stellungen (100 je Runde), Grundmenge Stellungen des Tessa-Val-Satzes, Einheit Anteil der Stellungen mit
  verschiedenem gewaehltem Zug, @400, Spec `models/g2-b28sN.spec.json`. Zahlen aus dem Feld `kennzahlen` der vier
  Artefakte `evaluations/artifacts/value_move_divergence_{w1,w4}_s{1,2}.json` gelesen. Der Rauschboden ist je Seed
  derselbe Lauf A gegen A (A ist in W1 und W4 derselbe Stand g2-b35sN_p2row_ep1).

  | Lauf | A gegen B gesamt (SE) | R1 / R2 / R3 / R4 / R5 | Rauschboden gesamt (SE) | Rauschboden R1 bis R5 | Wurzelwert, mittlere Betragsdifferenz A-B / A-A |
  | --- | --- | --- | --- | --- | --- |
  | W1 Seed 1 | 0,540 (0,022) | 0,53 / 0,62 / 0,61 / 0,55 / 0,39 | 0,178 (0,017) | 0,24 / 0,22 / 0,14 / 0,17 / 0,12 | 0,0867 / 0,0076 |
  | W1 Seed 2 | 0,580 (0,021) | 0,58 / 0,67 / 0,59 / 0,62 / 0,44 | 0,200 (0,018) | 0,24 / 0,20 / 0,26 / 0,18 / 0,12 | 0,0878 / 0,0072 |
  | W4 Seed 1 | 0,434 (0,022) | 0,43 / 0,54 / 0,48 / 0,40 / 0,32 | 0,178 (0,017) | wie W1 Seed 1 | 0,0482 / 0,0076 |
  | W4 Seed 2 | 0,440 (0,022) | 0,52 / 0,52 / 0,48 / 0,37 / 0,31 | 0,200 (0,018) | wie W1 Seed 2 | 0,0493 / 0,0072 |

  - **Befund:** die Seeds stimmen an beiden Paaren ueberein (W1 0,540 / 0,580, W4 0,434 / 0,440). W4 liegt unter W1,
    aber weit ueber dem Rauschboden: Ueberschuss ueber den Rauschboden 0,36 / 0,38 an W1 gegen 0,26 / 0,24 an W4.
  - **Lesart (Koordinator, HERLEITUNG):** der Brier-Abstand von W4 ist in R2 bis R5 rund ein Zehntel dessen von W1
    (par.3, Seed 1: 0,0008 bis 0,0032 gegen 0,0129 bis 0,0191), der Ueberschuss von K8a faellt aber nur um rund ein
    Drittel. K8a laeuft also NICHT proportional zum Brier-Abstand. Zwei Erklaerungen sind moeglich und hier nicht
    trennbar: (a) K8a loest feiner auf als der Brier; (b) K8a misst vor allem, dass zwei verschieden trainierte
    Tuerme (W4: Breite 512 warm gegen 128 kalt) verschieden ziehen, unabhaengig davon, ob einer besser ist. Fuer (b)
    spricht, dass K8a keine Richtung hat. Entscheiden kann das nur die Arena an W4 (par.2) oder K8b.
  - **Folge:** K8a bleibt Zusatzgroesse (Nutzer 2026-12-06: *"Zusatzgroesse bis wir sie verifiziert haben"*,
    Leseregel in `PREREG_entity_shared_base_towers.md` par.5c). Als naechstes die W4-Arena, dann K8b.
  - **Kosten:** 1.055,5 s (W1 Seed 2), 967,2 s und 952,3 s (W4) je 500 Stellungen, alle GEBREMST neben einem
    GPU-Training (Feld `laufzeit`).

- **K8a als Vorstufe an den Urform-Staenden (Nutzer 2026-12-07, PLAN):** bis K8b auf Records mit vollem Zustand
  steht (g3), wuerde K8a vor den Arenen t6 und t7 mitlaufen, Kandidat gegen den Arena-Gegner g2-b28sN.
  Festlegung und offene Pruefpunkte: `PREREG_entity_shared_base_towers.md` par.10, "URFORM-STAENDE NACH A1".

- **K8b Festlegung VOR Bau und Lauf (Nutzer 2026-12-13, alle fuenf Vorschlaege angenommen).**
  1. **Fester dritter Spieler:** Netz `alphazero_g2-b87sN_leafeu.onnx` mit Spec `models/g2-b90sN.spec.json`, @400,
     zwei Paesse (= Seite A der Plan-T-Arenen, `PREREG_entity_g3_experiment_plan.md` par.12b); N = Seed des
     K8a-Artefakts. Er zieht ab dem gesetzten ersten Zug BEIDE Seiten. Grund: derselbe Bezug fuer beide Zuege und
     keinem der verglichenen Tuerme naeher; weniger Sims wuerden die Margin verrauschen.
  2. **Wiederholungen:** 4 Ausspiele je Stellung und Arm, gemeinsame Zufallszahlen (Arm A und Arm B bekommen
     dieselben 4 Partie-Seeds; die Partie haengt nur am Seed, die Arme trennen sich erst durch den ersten Zug).
     **Kontrolle (Rauschboden):** auf den Stellungen, an denen A mit Such-Seed 1 und A mit Such-Seed 2 verschieden
     ziehen (Feld `decision.a2` des K8a-Artefakts), dieselbe Rechnung "Zug a minus Zug a2"; Erwartung 0, ihre
     Streuung ist der Rauschboden. Die Unsicherheit haengt vor allem an der Zahl der Stellungen.
  3. **Endmargin:** die geklemmten `scores` entscheiden (wie Partie und Arena-Kennzahlen), `scores_unclamped`
     wird mitberichtet. Perspektive: der Spieler, der den ersten Zug macht.
  - **Kennzahl:** je Stellung d = Mittel(Margin, Zug A) - Mittel(Margin, Zug B) ueber die 4 Seeds; berichtet
    Mittel von d mit SE, Block = Stellung (Grundmenge Stellungen mit verschiedenem Zug A/B, Einheit Punkte je
    Partie aus Sicht des Ziehenden), je Runde und gesamt; dazu die sechs Standard-Kennzahlen je Arm.
  - **Eingang:** ein K8a-Artefakt (`value_move_divergence_*.json`); der Zustand wird aus `file`/`idx` des
    Val-Satzes neu gelesen und mit `state_json_to_exact_json(state, recon_seed)` genau wie in K8a determinisiert.
  - **GEBAUT 2026-12-13** (Bau: Commit `e3e75113`): Engine-Einstieg `net_playouts_from_state_json`
    (`self_play::run_net_playouts_from_state`, Arena-Schleife ueber `play_net_vs_net_game` mit `start_state`), Sonde
    `tools/probes/value_tower_move_outcome.py`, Tests `net_mcts.rs::playout_from_state_completes_is_deterministic_
    and_rejects_illegal_first_move` und `tools/tests/test_value_tower_move_outcome.py`. Die Geometrie der
    Standard-Kennzahlen ist der Endstand der ganzen Partie, nicht nur der Fortsetzung. Annahme (nicht gemessen):
    der erste Zug wird wie in K8a auf dem Zustand ohne Zusatzknoten gesetzt (`extended_action_nodes`,
    `stack_stop_node` aus, wie `json_to_state`), erst ab dem zweiten Zug setzt die Schleife sie je Netz.
  - **Rauchtest 2026-12-13** (Nutzer-Wort, `--limit 5`, W1 Seed 1, `--procs 7`; Laufzeit GEBREMST, der Nutzer hat die Maschine parallel genutzt, vor allem die GPU): erster
    Versuch brach mit einer Engine-Panik ab ("kann in dieser Runde keine Kuppelplatte mehr legen"). Ursache:
    `json_to_state` setzt `dome_tiles_placed_this_round` aus dem Bool `can_place_dome` auf 0, waehrend
    `player_tokens_used` 1 ist; `generate_dome_moves` bietet dann einen Kuppelzug an, den `check_dome_commit` an
    den Plaettchen scheitern laesst. Fuer die Wurzel in K8a unschaedlich, beim Weiterspielen derselben Runde
    nicht. Behoben: `self_play::restore_round_dome_count` (Plattenzahl mindestens gleich den verbrauchten
    Plaettchen, im echten Spiel steigen beide paarweise), Test `restore_round_dome_count_repairs_reconstruction_
    and_keeps_real_states`; die Sonde zaehlt einen Engine-Fehler je Arm, statt den Pool anzuhalten.
    Zweiter Versuch sauber: 10 Stellungen (5 ab, 5 aa, alle R1) x 2 Arme x 4 Ausspiele = 80 Ausspiele, 0
    Fehler, Wanduhr 2.145 s, CPU 7.059 s (Artefakt `value_move_outcome_w1_s1_smoke.json`, Block `laufzeit`).
    Je Stellung (8 Ausspiele, ein Prozess, `engine_threads` 1) rund 1.050 s Wanduhr, gebremst. Kosten des Volllaufs
    (HERLEITUNG, nicht gemessen): 359 Stellungen / 7 Prozesse x 1.050 s = rund 15 h; die Stichprobe ist nur R1,
    spaetere Runden haben kuerzere Restpartien. Die Zahlen d sind bei n = 5 ohne Aussage. UEBERHOLT durch die
    ungebremste Einzelmessung 2026-12-13 (Nutzer: *"miss es trotzdem einmal ungebremst"*, *"nur eine partie"*;
    Maschine frei, keine python-, cargo-, restic-Prozesse, GPU 0 %): EIN Ausspiel ab der ersten R1-Stellung des
    Rauchtests, Arm a, ein Prozess, `engine_threads` 1, nativ: **19,36 s Wanduhr, 19,06 s CPU** (n = 1). Die rund
    130 s je Ausspiel im Rauchtest waren also Bremsung (Training daneben) und/oder 7 Prozesse auf 12 logischen
    Kernen; beides ist nicht getrennt gemessen. Der Volllauf waere bei rund 19 CPU-s je Ausspiel rund 55.000 CPU-s
    (2.872 Ausspiele, HERLEITUNG, Skalierung ueber Prozesse nicht gemessen).
  - **Lauf** nur auf Wort des Nutzers.

## par.6b K9 Entscheidungs-Schieflage (registriert 2026-12-13, VOR Bau und Lauf)

Nutzer 2026-12-13 zu K8b: *"wie genau kannst du eine kennzahl entwickeln die laenger braucht als die echte
ueberpruefung. themenverfehlung pur"*, dann *"dann ueberleg dir eine kennzahl"* und *"ja, registrier K9"*.

- **K8b ist damit erledigt, ohne Lauf:** eine Arena-Partie kostet rund 17 s (W4, par.8.4) und traegt die Wirkung aller
  Entscheide einer Partie; ein K8b-Ausspiel kostet ungebremst rund 19 CPU-s fuer EINEN Entscheid (par.6, n = 1;
  der gebremste Rauchtest hatte rund 130 s gezeigt, die erste Fassung dieses Absatzes stuetzte sich darauf). Der
  K8b-Volllauf (rund 55.000 CPU-s) kostet damit etwa so viel wie eine Wert-Tausch-Arena mit zwei Seeds (W4:
  30.983 CPU-s je Seed, par.8.4), ist also kein billiger Vorabtest. Eine Kennzahl, die je Entscheid einen neuen
  Ausgang erzeugt, landet in der Groessenordnung der Arena. K9 erzeugt
  keine Ausgaenge, sie liest die vorhandenen des Val-Satzes.
- **Idee (HERLEITUNG):** der Brier misst den mittleren Fehler ueber alle Stellungen; die Suche vergleicht Geschwister,
  und dort kuerzt sich jeder Fehler heraus, der beiden Geschwistern gemeinsam ist. Was die Zugwahl verbiegt, ist ein
  Fehler, der mit einem MERKMAL waechst, in dem sich Geschwister unterscheiden. Anlass ist W4 Seed 1: B verlor ueber
  die Strafleiste (+2,11 Steine, z +4,6) und vertikales Legen, nicht ueber die Platten (par.8.4), bei gleichem Brier-
  und K8a-Abstand wie Seed 2, der in der Arena null war.
- **Definition (festgelegt vor dem Bau):** je Wert-Zeile r = V_P - y (y = Sieg 1, Niederlage 0, Remis 0,5; Grundmenge
  Wert-Zeilen des Tessa-Val-Satzes, Einheit Siegwahrscheinlichkeit). Je Runde R1-R5 lineare Regression von r auf die
  Merkmale, jeweils eigene Seite minus Gegner, aus der Stellung vor dem Zug:
  (1) Steine auf der Strafleiste, (2) belegte Plaetze in den Musterreihen 1-3, (3) dito 4-6, (4) volle Spalten,
  (5) Spalten mit mindestens 4 Steinen, (6) Spalten mit mindestens 3 Steinen, (7) Punktestand. Koeffizient beta_f in
  Siegwahrscheinlichkeit je Einheit des Merkmals; beta_f > 0 heisst: der Turm ueberschaetzt Stellungen mit mehr f.
  Kennzahl je Stand und Runde: S = Summe_f (beta_f * sd_f)^2, sd_f = Standardabweichung des Merkmals in den Zeilen
  der Runde (Ersatz fuer die Streuung zwischen Geschwistern, die ohne Suche nicht vorliegt). Paarvergleich gepaart
  ueber dieselben Zeilen, Datei-Bootstrap (1000 Ziehungen, Datei als Block). Berichtet: S je Runde und gesamt
  (R2-R5 gemittelt), alle beta_f je Runde.
- **Pruefregel (vor jedem Lauf festgelegt), an vorhandenen Arena-Verdikten:**
  1. **W4 (Kern):** S(B) - S(A) ist in Seed 1 groesser als in Seed 2, Differenz der beiden Paarunterschiede mit
     Bootstrap-Intervall ohne die 0; und beta_Strafleiste(B) - beta_Strafleiste(A) > 0 in Seed 1 (Intervall ohne 0).
  2. **Richtung:** an W1 Seed 1 und 2 und W3 Seed 1 und 2 (alle mit B schlechter entschieden, par.8.3, par.8.5)
     gilt S(B) > S(A).
  K9 gilt als BESTANDEN nur, wenn 1 und 2 vollstaendig gelten; sonst scheidet K9 aus, und es bleibt bei der
  Aufgabenteilung "grosser Brier-Abstand: Brier; kleiner: Arena; K8a nur als Vorfilter ohne Richtung".
  Fuenf Paar-Seeds sind eine Sichtung, keine Validierung (par.5 Punkt 2), und werden so benannt.
  Nicht dabei: w7/w8 (gleicher Turm, Stauchung erst in der Suche, kein Turm-Unterschied) und W2 (nicht gespielt).
- **Datenlage, GEPRUEFT 2026-12-13:**
  - Die Wert-Dumps der Sichtung (par.7, `checkpoint_val_eval.py --dump-predictions`) liegen nicht mehr im Projekt;
    die Kette schrieb in ein vom Aufrufer gegebenes Verzeichnis (`git show 0a730e77:tools/chains/
    entity_g2_value_metric_sweep.ps1`), und `value_sweep_dump` existiert nicht. Im Projekt gibt es nur
    `evaluations/artifacts/round_block_probe_dumps` (8 Dateien anderer Netze).
  - Auch die Staende selbst fehlen: von g2-b35sN_p2row_ep1/_ep8, g2-b35sN_p1_ep8, g2-b38sN_ep1/_ep2/_ep8 liegen
    weder `.pth` noch `.onnx` in `models/`, nur die Trainings-Manifeste. Annahme (nicht nachgesehen): sie liegen im
    restic-Repo. Gebraucht werden 10 Staende (je Seed p2row_ep1, p2row_ep8, b38_ep1, b38_ep2, b38_ep8).
  - Vorhanden: Val-Liste `data/window_entity_g1_k12_val.txt` und `tools/chains/entity_g2_tessa_val_eval_env.json`.
  - Zeilenzuordnung: ein Dump traegt `file_index` und `file_names`, keinen Zeilenindex. `checkpoint_val_eval.py`
    zaehlt je Datei n Zeilen als `len(load_records_fh)` (pkl) bzw. Laenge des Blocks und haengt die Dateien in
    Reihenfolge an (Zeilen 276-300); die Zeile j einer Datei ist damit der Record j. UNGEPRUEFT: dass ein Block
    1:1 zu den Records gebaut ist, und welche Record-Felder die Merkmale (1)-(7) tragen.
- **Kosten (HERLEITUNG):** Val-Auswertung 122 s je Stand exklusiv (`docs/measured_runtimes.md`, g2-b35), also rund
  20 min GPU fuer 10 Staende; Merkmale aus 150 Val-Dateien rund 2 min Lesen (K8a: 116 s); Regression vernachlaessigbar.
  Je kuenftiges Paar also rund 5 min statt rund 4 h Arena (2 Seeds).
- **ZURUECKGEHOLT 2026-12-13 (Nutzer: *"Ja, zurueckholen"*):** die 10 `.pth` aus restic-Snapshot `85c73559`
  (2026-12-11 04:52) nach `models/` (117 MiB, keine Datei ueberschrieben). Pruefung wie par.2 mit
  `tools/probes/towers_value_swap_check.py` je Seed an vier Paaren (p2row ep1/ep8, p2row ep1/b38 ep2, b38 ep1/ep8,
  b38 ep1/p2row ep1): jeweils 58 Tensoren ausserhalb S3 gleich, 13 in S3 verschieden, OK. Die Dumps werden mit
  `checkpoint_val_eval.py --dump-predictions` neu erzeugt (Lauf nur auf Wort des Nutzers).
- **GEBAUT 2026-12-13** (Nutzer: *"bau K9 und erzeug die Dumps"*): Werkzeug `tools/probes/value_decision_skew.py`,
  Tests `tools/tests/test_value_decision_skew.py` (9, gruen; darunter: Summen-Weg gleich direkter Regression auf den
  gezogenen Zeilen). Festlegungen beim Bau, die die Definition oben nicht ausdrueckt:
  - Merkmale aus dem Record: Strafleiste `len(floor)`, Musterreihen `len(tiles)` der Reihen 1-3 bzw. 4-6
    (`phantom_count` nicht mitgezaehlt), Spalten aus `score_geo.col_fill` (voll = 6, Zaehlweise wie
    `arena_column_probe.py:121`), Punktestand `score`; Sicht ist `record["player"]`.
  - Die Regel-1-Groesse "beta_Strafleiste in Seed 1" ist wie S das Mittel ueber R2-R5.
  - Bootstrap: X'X, X'r und Merkmalsmomente je Datei summiert; alle Staende und Paare teilen dieselben 1000
    Ziehungen (gepaart, auch zwischen den Seeds, die denselben Val-Satz lesen).
- **Zeilenzuordnung GEPRUEFT:** an `alphazero_g2-b35s1_p2row_ep1.npz` (302.995 Zeilen, 150 Dateien) stimmen an drei
  Dateien (Index 0, 77, 149) Zeilenzahl, Runde und Ausgang je Zeile mit den Records ueberein (0 Abweichungen); das
  Werkzeug prueft alle 150 Dateien und bricht bei einer Abweichung ab. `mask_vw` ist in allen Zeilen 1, `outcome`
  nur 0 oder 1 (keine Remis-Zeilen in diesem Satz).
- **Dumps:** `checkpoint_val_eval.py --dump-predictions data/value_skew_dumps`, je Familie und Seed ein Aufruf
  (Artefakte `evaluations/artifacts/value_skew_eval_g2-b35sN_p2row.json`, `_g2-b38sN.json`).
  Erzeugt 2026-12-13, 10 Dumps in 843 s Wanduhr fuer die vier Aufrufe (cuda; Maschine bei Start frei, Nebenlast
  danach nicht beobachtet, als exklusiv nicht belegt). Gegenprobe gegen par.3 (Brier-Abstand B minus A je Runde aus
  den Dumps, Grundmenge 302.995 Wert-Zeilen): W1 und W3 beide Seeds auf vier Stellen gleich; W4 Seed 1
  +0,0017 / +0,0031 / +0,0013 / +0,0014 / +0,0009 gegen par.3 +0,0017 / +0,0032 / +0,0013 / +0,0014 / +0,0008
  (Abweichung 0,0001 in zwei Runden, Rundung vermutet, nicht geprueft); W4 Seed 2 (in par.3 nicht gelesen)
  +0,0009 / +0,0029 / +0,0014 / +0,0022 / +0,0015. Die zurueckgeholten Staende sind damit die gemessenen.
- **ERGEBNIS 2026-12-13 (Nutzer: *"Auswertung starten"*): K9 DURCHGEFALLEN, beide Regeln verfehlt.** Artefakt
  `evaluations/artifacts/value_decision_skew.json`; Grundmenge 302.995 Wert-Zeilen des Tessa-Val-Satzes je Stand,
  Zuordnung an allen 150 Dateien ohne Abweichung; Einheit von S Siegwahrscheinlichkeit^2, "gesamt" = Mittel R2-R5;
  1000 gepaarte Datei-Ziehungen. Laufzeit 182,3 s (169 s Lesen).

  | Paar | Arena (B minus A) | dS = S(B) - S(A) [95 %] | d beta_Strafleiste [95 %] |
  | --- | --- | --- | --- |
  | W1 Seed 1 | B schlechter | -0,000047 [-0,000334; +0,000256] | +0,00366 [+0,00196; +0,00520] |
  | W1 Seed 2 | B schlechter | -0,000144 [-0,000355; +0,000125] | -0,00091 [-0,00246; +0,00079] |
  | W3 Seed 1 | B schlechter | -0,000236 [-0,000549; +0,000064] | +0,00134 [+0,00004; +0,00274] |
  | W3 Seed 2 | B schlechter | -0,000154 [-0,000428; +0,000100] | +0,00419 [+0,00281; +0,00547] |
  | W4 Seed 1 | -5,40, z -5,0 | +0,000023 [-0,000199; +0,000249] | +0,00067 [-0,00014; +0,00141] |
  | W4 Seed 2 | +0,47, z +0,5 | +0,000037 [-0,000110; +0,000216] | +0,00025 [-0,00042; +0,00088] |

  - **Regel 1 (W4):** dS Seed 1 minus Seed 2 = -0,000014 [-0,00038; +0,00033], also keine Trennung der Seeds, die in
    der Arena 5,9 Punkte auseinanderliegen; d beta_Strafleiste in Seed 1 +0,00067, Intervall schliesst die 0 ein.
  - **Regel 2 (Richtung):** in allen vier Paaren W1 und W3 ist S(B) KLEINER als S(A), gegen die Vorhersage (keines
    der Intervalle schliesst die 0 aus). Die Epoche-8-Staende, die in der Arena klar verlieren, haben die geringere
    Schieflage (z.B. g2-b38s1 ep1 0,000780 gegen ep8 0,000544).
  - **Nebenbefund (beschreibend, nicht Teil der Regel):** die Strafleiste wird von B in drei von vier W1/W3-Paaren
    gesichert hoeher bewertet als von A (d beta > 0, Intervall ohne 0); W1 Seed 2 zeigt das nicht. Das passt zur
    Richtung der Arena, traegt aber die Kennzahl S nicht, weil andere Merkmale (volle Spalten) es ueberdecken.
  - **Folge nach der Pruefregel:** K9 scheidet aus. Es bleibt bei der Aufgabenteilung: grosser Brier-Abstand:
    Brier; kleiner: Arena; K8a nur als Vorfilter ohne Richtung. Lesart (HERLEITUNG, nicht geprueft): was die
    lineare Schieflage misst, ist mit dem Verfall ueber die Epochen gegenlaeufig; eine gegen den Ausgang
    regressierte Merkmalsschieflage sieht den Fehler, der die Zugwahl verbiegt, offenbar nicht.

## par.6c K8c Tessa-Regret der Suchentscheidung (registriert 2026-12-13, VOR dem ersten Wert)

Nutzer 2026-12-13 (zweite Sitzung): *"k8b ist vermutlich ein reinfall, entwickle eine alternative kennzahl"*. K8c ist
unabhaengig von K9 (par.6b) entworfen und braucht weder die fehlenden Staende noch Dumps noch Ausspiele.

- **Warum K8b nicht traegt, am Rauchtest gezaehlt** (`value_move_outcome_w1_s1_smoke.json`, alles R1): SD der
  Endmargin 20,4 Punkte (n 40 Ausspiele, Vergleich ab), SD der gepaarten Differenz 14,9 (n 20 Paare, ab) und 24,6
  (n 20, aa), SD von d je Stellung 8,4 (n 5 Stellungen, ab) und 11,2 (n 5, aa). Bei den 270 Stellungen des Vergleichs ab waere der SE von d rund 0,5
  bis 0,7 Punkte je Entscheid (HERLEITUNG aus n 5, grob). Der Volllauf braucht 2.872 Ausspiele (270 + 89
  Stellungen x 8), die Arena desselben Paar-Seeds 400 Partien.
- **Idee:** K8a hat die Entscheide schon (je Artefakt 500 Stellungen x Zug von A, B und A mit zweitem Such-Seed),
  ihr fehlt nur die Richtung. Die Richtung liegt im Val-Satz: jeder Record traegt Tessas eigene Suche an dieser
  Stellung, `policy` und `root_child_q` (completed-Q je Wurzelkind, Skala 0 bis 1 aus Sicht des Ziehenden, gleiche
  Reihenfolge wie `policy`; besuchtes Kind eigener Wert, unbesuchtes `v_mix`, net_mcts.rs:11372-11401). Tessa ist ein
  fremder, staerkerer Richter (2D-Netz, andere Daten); kein Ausgang wird neu erzeugt.
- **Definition:** je Stellung i und Spieler X: g_X(i) = max_a Q_T(i, a) - Q_T(i, a_X(i)), a_X = Zug der Arena-Suche
  mit Netz X (Feld `decision` des K8a-Artefakts). K8c(X) = Mittel von g_X. Paar: D = K8c(B) - K8c(A), SE und z mit
  Partie als Block; D > 0 heisst, B entscheidet nach Tessas Urteil schlechter. Kontrolle: C = K8c(A, Such-Seed 2) -
  K8c(A, Such-Seed 1), Erwartung 0. Mitberichtet: Anteil der Entscheide auf Tessas bestem Zug, Anteil auf einem
  `v_mix`-Wert (Q mit mindestens einem zweiten Kind bitgleich, also von Tessa nicht besucht), Zugziel-Profil je Arm
  (Strafleiste, Reihe 1-3, 4-6, Kuppel, Chip).
- **n, Grundmenge, Einheit:** 388 der 500 K8a-Stellungen (dieselbe Stichprobe in allen 15 Artefakten, geprueft):
  Drafting-Stellungen des Tessa-Val-Satzes in der HAUPTSTUFE mit `root_child_q`. Ausgeschlossen: 19 ohne
  `root_child_q`, 93 in einer Unterstufe (83 Mond, 10 Stapel; die K8a-Engine entscheidet dort die Hauptstufe
  neu, der Zug steht nicht in Tessas Liste). Einheit: Tessa-Suchwert, Siegwahrscheinlichkeits-Punkte je Entscheid.
  Zuordnung Entscheid zu Tessas Liste auf den 388 Stellungen: 1.164 von 1.164 je Artefakt (geprueft, ohne die
  Regret-Werte anzusehen). Verbraucher: nur Vorzeichen und Rang gegen die Arena-Margin (Punkte je Partie).
- **Pruefregel (festgelegt, bevor ein einziger Wert von D gerechnet ist), 13 Paar-Seeds mit K8a-Artefakt und
  Arena, Margin B minus A:** W1 s1 -17,29 (z -21,7), s2 -16,12 (z -19,8) (par.8.1, par.8.3); W4 s1 -5,40 (z -5,03),
  s2 +0,47 (z +0,49) (par.8.4); t5 s1 +1,88 (z +2,38), s2 +1,17 (z +1,08)
  (`PREREG_entity_round_result_heads.md` par.9.1); t6 s1 -2,03 (z -2,26), s2 -1,00 (z -1,16), t7 s1 +0,66
  (z +0,75), s2 +1,09 (z +0,94) (`PREREG_entity_shared_base_towers.md` par.10); t17 s1 +0,13 (z +0,16), s2 +2,55
  (z +3,58), t18 s3 +2,17 (z +2,34) (`PREREG_entity_round_result_heads.md`, ERGEBNIS t17 / t18).
  1. **Kontrolle:** |z| von C unter 2 in mindestens 14 der 15 Artefakte.
  2. **Richtung:** an den 7 entschiedenen Paar-Seeds (|z| der Arena mindestens 2: W1 s1, W1 s2, W4 s1, t5 s1,
     t6 s1, t17 s2, t18 s3) hat D das Gegenvorzeichen der Margin. 7 von 7 bestanden, 6 von 7 offen, sonst
     durchgefallen.
  3. **W4 (Kern, daran sind Brier und K8a gescheitert):** D(Seed 1) - D(Seed 2) > 0 mit z mindestens 2, gepaart
     ueber dieselben Stellungen, Partie als Block.
  4. **Aufloesung (berichtet, nicht Teil des Urteils):** Spearman zwischen D und Margin ueber alle 13 und ueber
     die 11 ohne W1, mit Permutations-p.
  K8c gilt als BESTANDEN nur mit 1, 2 (7 von 7) und 3. Das ist eine Sichtung: die Arena-Ergebnisse waren beim
  Entwurf bekannt, nur die K8c-Werte nicht.
- **Grenzen (vor dem Lauf benannt):** (a) K8c misst Naehe zu Tessas Urteil; sie traegt nur, solange die Kandidaten
  schwaecher sind als Tessa, und bestraft einen Zug, der aus gutem Grund abweicht. (b) Unbesuchte Zuege tragen
  `v_mix`, keine eigene Bewertung. (c) Die Stellungen liegen auf Tessas Spielverlauf. (d) K8a entscheidet auf einer
  neu gemischten verdeckten Welt (`recon_seed`), Tessa suchte auf der echten. (e) Vorgeschichte par.1: eine
  Rangfolge des Wertkopfs gegen das Q einer tiefen Suche DESSELBEN Netzes ist durchgefallen; K8c bewertet die
  Entscheidung der Suche, und der Richter ist ein fremdes Netz. Ob das den Unterschied macht, entscheidet Punkt 2.
  (f) t5, t17, t18 unterscheiden sich in den Rundenbloecken, t6 und t7 auch in Basis und Policy; K8c ist eine
  Kennzahl des ganzen Spielers, bei einem Wert-Tausch-Paar gehoert der Unterschied dem Wert-Turm.
- **Kosten:** an den 15 vorhandenen Artefakten keine Suche, nur 145 Val-Dateien lesen (144 s gemessen). Je
  kuenftigem NETZ ein Entscheid-Lauf ueber 500 Stellungen (K8a: 563 bis 1.056 s, par.6 und
  `PREREG_entity_round_result_heads.md` t18); K8c ist eine Zahl je Netz auf fester Stichprobe, nicht je Paar.
- **Werkzeug:** `tools/probes/search_decision_regret.py`, Artefakt `evaluations/artifacts/search_decision_regret.json`.
- **ERGEBNIS 2026-12-13: K8c ist DURCHGEFALLEN.** Sie sieht nur den grossen Abstand von W1, bei kleinen Abstaenden
  stimmt nicht einmal das Vorzeichen. Zahlen aus dem Artefakt (Felder `pruefregel` und `artefakte`); n je Artefakt
  388 Stellungen aus 354 Partien (R1 bis R5: 70 / 76 / 78 / 87 / 77), Einheit Tessa-Suchwert je Entscheid, SE mit
  Partie als Block. Ausgeschlossen je Artefakt 19 ohne `root_child_q`, 83 Mond-Unterstufe, 10 Stapel-Unterstufe.
  - **Punkt 1 Kontrolle: erfuellt**, |z| von C unter 2 in 15 von 15 (groesster Betrag 1,04).
  - **Punkt 2 Richtung: durchgefallen, 3 von 7.** Richtig: W1 s1 D +0,0060 (SE 0,0017, z +3,60), W1 s2 +0,0068
    (z +3,66), t18 s3 -0,0021 (z -2,21). Falsch: W4 s1 -0,0007 (z -0,59, Arena -5,40), t5 s1 +0,0001 (z +0,20,
    Arena +1,88), t6 s1 -0,0013 (z -0,80, Arena -2,03), t17 s2 +0,0002 (z +0,20, Arena +2,55).
  - **Punkt 3 W4: nicht erfuellt.** D(Seed 1) - D(Seed 2) = +0,0007 (SE 0,0019, z +0,35); D ist in beiden Seeds
    negativ (-0,0007 und -0,0014), B laege nach Tessas Urteil also eher vorn.
  - **Punkt 4 Aufloesung:** Spearman D gegen Margin ueber 13 Paar-Seeds -0,24 (p einseitig 0,21), ueber die 11
    ohne W1 +0,25 (p 0,77), also in der falschen Richtung.
  - **Niveau:** K8c je Netz 0,019 bis 0,022, nur die beiden Epoche-8-Staende von W1 liegen bei 0,0265 und 0,0275;
    der Anteil der Entscheide auf Tessas bestem Zug liegt an den nachgelesenen Paaren (W1, W4, t18) bei 0,37 bis
    0,43, auf einem `v_mix`-Wert bei 0,02 bis 0,03. g2-b87 gegen g2-b16 (gleiches Netz im Drafting): D genau 0.
  - **Zugziel-Profil W4 Seed 1** (Anteil der 388 Entscheide, A / B): Strafleiste 0,018 / 0,031, Reihe 4-6
    0,327 / 0,302, Kuppel 0,152 / 0,165. Die Strafleisten-Neigung von B aus der Arena (par.8.4) zeigt sich auf
    Tessas Stellungen hoechstens angedeutet (7 gegen 12 Entscheide, nicht getestet).
  - **Lesart (HERLEITUNG):** bei W1 (17 Punkte Margin) erreicht K8c mit 388 Stellungen z 3,6. Waere D proportional
    zur Margin, braeuchte ein Abstand von 2 Punkten fuer z 2 rund 8.500 Stellungen je Netz, bei 1,1 bis 2,1 s je
    Stellung also 2,6 bis 5 h, in der Groessenordnung der Arena selbst. Die falschen Vorzeichen zeigen, dass nicht einmal die
    Proportionalitaet gilt. Zusammen mit K8a (keine Richtung) und K8b (etwa so teuer wie die Arena): eine Kennzahl, die
    einzelne Entscheide auf Tessas Stellungen bewertet, loest Abstaende bis rund 5 Punkte nicht auf. K8c bleibt
    hoechstens ein Grobfilter fuer Abstaende der Groesse W1, und dort urteilt der Brier schon.
  - **Laufzeit:** 148,6 s Wanduhr, 133,0 s CPU, 1 Thread, davon 140 s Lesen der 145 Val-Dateien; GEBREMST moeglich
    (Parallelsitzung an K9, Last nicht geprueft).

## par.6d Nachrechnung: Arena mit sequentiellem Abbruch statt Kennzahl (2026-12-13, Nutzer: *"Ja, nachrechnen"*)

Frage nach dem Durchfallen von K8c: spart der vorhandene Abbruch aus `tools/paired_gating.py` (Bernoulli-SPRT auf
den Paaren mit 2:0 oder 0:2, p0 0,50 gegen p1 0,65, alpha = beta = 0,05, Blick nach jedem Block zu 5 Paaren) genug,
um die Arena als Feinmass billiger zu machen? Nachgespielt an den 13 Arenen fester Laenge aus par.6c, in beide
Richtungen, ohne eine Partie (`tools/probes/arena_sequential_stop_replay.py`, Artefakt
`evaluations/artifacts/arena_sequential_stop_replay.json`). n 13 Arenen zu 200 Paaren, Grundmenge Paare, Einheit
Partien; Bezug ist das registrierte Urteil fester Laenge (Margin B minus A, z ueber 40 Blockmittel; die Margins
des Skripts stimmen mit par.6c ueberein).

- **Grosse Abstaende: frueh und richtig.** W1 s1 und s2 Abbruch nach 20 Paaren (40 von 400 Partien), W4 s1 nach
  35 Paaren (70 von 400), jeweils "A besser".
- **Kleine Abstaende: kein Gewinn.** Von den drei Arenen, die mit fester Laenge fuer B entschieden sind (t5 s1
  z +2,38, t17 s2 z +3,58, t18 s3 z +2,34), und den zwei offen positiven (t7 s2, t17 s1) bricht keine ab; alle
  fuenf laufen bis zum Deckel. Die Regel zaehlt Doppelsiege, das Urteil der Arenen ist die Margin: t17 s2 hat 48 : 67
  Doppelsiege bei 85 geteilten Paaren, End-LLR fuer B +0,46 gegen die Schranke 2,94.
- **Zwei Abbrueche, die das volle Ergebnis nicht traegt:** W4 s2 "A besser" nach 90 Paaren, am Ende Margin +0,48
  (z +0,49) und LLR -2,05; t5 s2 "B besser" nach 85 Paaren, am Ende LLR -0,36 (Margin +1,17, z +1,08). t6 s1 und
  s2 brechen fuer A ab (30 und 160 Paare), in der Richtung der Margin (-2,03 und -1,00), End-LLR -0,91 und +0,67.
  t7 s1 "keiner besser" nach 185 Paaren.
- **Summe:** 3.250 von 5.200 Partien gespielt (62,5 %). Ohne die zwei nicht getragenen Abbrueche und ohne t6 waeren
  es die drei grossen Faelle mit zusammen 1.050 gesparten Partien (20 %), genau die, die auch der Brier entscheidet.
- **Lesart:** der vorhandene Abbruch ist kein Ersatz fuer eine Feinkennzahl. Er spart dort, wo der Brier schon
  urteilt, und bei Abstaenden von 1 bis 3 Punkten laeuft er entweder durch oder haelt an einer Zwischenfuehrung
  an. Ein Abbruch auf der Margin statt auf Doppelsiegen ist NICHT nachgespielt; er waere eine neue Regel, die vor
  dem Nachrechnen festzulegen waere.

## par.7 Sichtung: viele Kennzahlen ueber alle vorhandenen Staende (registriert 2026-12-05)

Nutzer 2026-12-05: *"Dann kannst einen sweep mit diversen passenden Kennzahlen ueber die bisherigen Kandidaten
fahren. Vielleicht finden wir was"*.

- **Grundmenge:** alle Tuerme-Staende mit Epochen-Checkpoints, je 8 Epochen und 2 Seeds: g2-b35 Phase 1 und Phase 2,
  g2-b36 / b37 / b38, g2-b47 a bis d, g2-b48 a und b (11 Familien, 176 Staende), auf dem Tessa-Val-Satz (150 Dateien,
  302.995 Wert-Zeilen). Kette `tools/chains/entity_g2_value_metric_sweep.ps1`, Werkzeug
  `tools/probes/value_tower_metric_sweep.py`.
- **Kennzahlen je Stand und Runde** (Punktwerte, ohne Bootstrap): Brier, U-Brier, Log-Verlust, CRPS, mittlerer und
  quadratischer Fehler des Verteilungsmittels, Trennschaerfe (AUC) fuer V_P und E[u], Kalibrierungs-Steigung fuer
  beide, Breite der Verteilung gegen ihren Fehler (`spread_ratio`, Soll 1), Abdeckung des mittleren 50- und
  90-Prozent-Bands (`cov50`, `cov90`, Soll 0,50 / 0,90), dazu beschreibend die gelernte Streuung und die Streuung von
  V_P. Definitionen im Kopf des Werkzeugs.
- **Was gesucht wird:** Kennzahlen, die die Staende ANDERS ordnen als der Brier-Wert. Eine Kennzahl, die ueberall
  wie der Brier ordnet, traegt keine eigene Auskunft. Berichtet je Seed und Runde: Rangkorrelation jeder Kennzahl mit
  dem Brier ueber die Staende; die Epoche, die jede Kennzahl je Familie als beste waehlt; die Zahl der Paare von
  Staenden, die der Brier um mindestens 0,002 trennt und die die Kennzahl andersherum ordnet.
- **Was daraus folgt und was nicht:** die Sichtung ist ERKUNDEND. Sie zeigt, wo Kennzahlen einander widersprechen,
  nicht, welche recht hat. Gegenlaeufige Paare werden (1) gepaart mit Datei-Bootstrap nachgelesen
  (`tools/probes/value_tower_metrics.py --pairs`) und sind (2) die Kandidaten fuer weitere Wert-Tausch-Arenen
  nach par.2, weil nur ein Paar, an dem zwei Kennzahlen verschieden urteilen, zwischen ihnen entscheiden kann (W1
  kann es nicht, par.1a). Welche Paare in die Arena gehen, legt der Koordinator nach der Sichtung fest und traegt es
  hier ein, bevor die Arena laeuft. Aus der Sichtung allein wird kein Arm entschieden.
- **Vortest des Werkzeugs** (18 Dumps aus der g2-b48-Auswertung, Epochen 1 / 2 / 8, kein Ergebnis der Sichtung): in
  R3 und R4 ordnen alle Kennzahlen praktisch wie der Brier; Abweichungen zeigen sich in R1, R2 und R5 bei Log-Verlust,
  Steigung, Breite und Abdeckung.
- **ERGEBNIS der Sichtung (2026-12-06): in R3 und R4 traegt keine Kennzahl eine eigene Auskunft neben dem Brier;
  abweichende Urteile gibt es in R1, R2 und R5, und dort vor allem bei den Kalibrierungs-Kennzahlen.** Grundmenge
  176 Staende (11 Familien, 8 Epochen, 2 Seeds), Tessa-Val-Satz, Punktwerte ohne Bootstrap; Artefakt
  `evaluations/artifacts/value_tower_metric_sweep.json`, Dumps aus 22 Laeufen `value_sweep_eval_<version>.json`.
  Laufzeit: 22 Auswertungen zusammen 21.507 s (GEBREMST, neben Arena und zweiter Auswertung), Sichtung selbst 490 s.
  - **Rangkorrelation mit dem Brier** (Spearman ueber 88 Staende je Seed, Seed 1 / Seed 2):

    | Kennzahl | R1 | R2 | R3 | R4 | R5 |
    | --- | --- | --- | --- | --- | --- |
    | U-Brier | +0,98 / +0,95 | +0,99 / +0,99 | +1,00 / +1,00 | +0,99 / +1,00 | +0,99 / +0,99 |
    | Log-Verlust | +0,49 / +0,58 | +0,84 / +0,80 | +0,96 / +0,96 | +0,95 / +0,94 | +0,92 / +0,91 |
    | CRPS | +0,64 / +0,64 | +0,95 / +0,91 | +0,96 / +0,98 | +0,98 / +0,99 | +0,98 / +0,99 |
    | Fehler des Mittels (RMSE) | +0,79 / +0,64 | +0,96 / +0,90 | +0,93 / +0,92 | +0,92 / +0,95 | +0,98 / +0,98 |
    | Trennschaerfe V_P | +0,78 / +0,87 | +0,86 / +0,85 | +0,98 / +0,95 | +0,98 / +0,98 | +1,00 / +1,00 |
    | Steigung V_P | +0,62 / +0,44 | +0,91 / +0,90 | +0,98 / +0,97 | +0,98 / +0,95 | +0,74 / +0,72 |
    | `spread_ratio` | +0,40 / +0,36 | +0,76 / +0,76 | +0,95 / +0,95 | +0,90 / +0,89 | +0,63 / +0,65 |
    | `cov50` | +0,04 / +0,33 | +0,63 / +0,64 | +0,96 / +0,94 | +0,91 / +0,90 | +0,71 / +0,71 |

  - **Gegenlaeufige Paare** (Brier-Abstand mindestens 0,002, Kennzahl ordnet andersherum; getrennte Paare je Runde
    1.294 / 2.599 / 3.097 / 3.144 / 2.907 in Seed 1 und 1.140 / 2.423 / 3.027 / 3.100 / 3.004 in Seed 2): U-Brier
    hoechstens 2; Trennschaerfe V_P 129 / 188 / 22 / 22 / 2 und 94 / 167 / 69 / 7 / 3; CRPS 147 / 35 / 52 / 26 / 11
    und 163 / 84 / 22 / 9 / 7; Log-Verlust 304 / 183 / 63 / 100 / 195 und 321 / 218 / 77 / 104 / 215; Steigung V_P
    163 / 91 / 7 / 36 / 461 und 241 / 84 / 20 / 73 / 517; `spread_ratio` 255 / 316 / 85 / 210 / 567 und 274 / 274 /
    98 / 194 / 559. Der U-Brier ist damit praktisch der Brier und scheidet als EIGENE Kennzahl aus.
  - **Beste Epoche je Familie** (110 Zellen = 11 Familien x 5 Runden x 2 Seeds): abweichend vom Brier waehlen
    Log-Verlust 10, CRPS 9, Trennschaerfe V_P 18 (davon 13 eine spaetere Epoche), Steigung V_P 27 (19 spaeter),
    `spread_ratio` 34 (21 spaeter), `cov50` 36 (30 spaeter). Wo eine Kennzahl anders waehlt, waehlt sie meist spaeter.
  - **Paare W1 bis W4 (Punktwerte):** an W1, W2 und W3 urteilen alle gerichteten Kennzahlen in R2 bis R5 beider
    Seeds wie der Brier (einzelne Abweichungen nur in R1 und in R5 von W3 Seed 2). Diese Paare koennen zwischen den
    Kennzahlen NICHT entscheiden, auch W2 nicht. An W4 (Brier-Abstand 0,001 bis 0,003) widersprechen in Seed 1
    Breite und Abdeckung, in Seed 2 nicht.
  - **Suche nach einem entscheidenden Paar** (Mittel R2-R4, Brier-Abstand mindestens 0,002 in BEIDEN Seeds, Kennzahl
    in mindestens 2 der 3 Runden beider Seeds andersherum; 81 Staende je Seed, Phase 1 nur Epoche 8; 2.346 so
    getrennte Paare): Trennschaerfe V_P 4, CRPS 2, Log-Verlust 7, Steigung V_P 1, `spread_ratio` 14, `cov50` 16,
    RMSE 27. Die Faelle sind schwach: beim staerksten Paar fuer die Breite (g2-b35sN_p2row Epoche 2 gegen
    g2-b35sN_p1 Epoche 8, Brier-Abstand 0,006 bis 0,007) unterscheidet sich `spread_ratio` in R3 um 0,01 (0,695
    gegen 0,706); beim staerksten fuer die Trennschaerfe (g2-b47asN Epoche 8 gegen g2-b35sN_p2row Epoche 5, Abstand
    0,003) liegt die AUC in R2 bis R4 um hoechstens 0,007 auseinander und in jedem Seed in einer der drei Runden andersherum.
  - **Folge (Koordinator):** aus der Sichtung wird KEIN zusaetzliches Arena-Paar angesetzt; ein Paar, an dem eine
    Kennzahl dem Brier in den spielentscheidenden Runden deutlich widerspricht, gibt es in diesem Bestand nicht.
    Innerhalb dieser Bauform (gleiche Basis, nur der Wert-Turm verschieden) bleibt der Brier je Runde die
    Arbeitskennzahl fuer die RICHTUNG. Offen bleiben zwei andere Fragen, die keine dieser Kennzahlen beantwortet:
    (1) ab welcher Groesse ein Abstand im Spiel sichtbar ist (W4, danach W3), und (2) warum g2-b41 gegen g2-b28
    verliert, obwohl die Wert-Kennzahlen das nicht anzeigen (par.1a); dafuer ist K8 (Kennzahl auf der Suche) der
    Kandidat. Reihenfolge der Arenen deshalb: W4 vor W2. W2 bleibt registriert, bringt nach dieser Sichtung aber
    nur eine zweite Bestaetigung der Richtung und ist nachrangig; ob es noch gespielt wird, ist Nutzer-Entscheid.

## par.7b Nachtrag: Kalibrierung je Runde an den Urform-Staenden (registriert 2026-12-07, VOR dem Lauf)

Nutzer 2026-12-07 (zur Frage, ob die Ueberkonfidenz in den fruehen Runden sitzt): *"schau mal wie gut das in die
value head kennzahl prereg passt"*, dann *"ja trag es so ein"*.

- **Anlass (Nutzer-Linie, nicht gemessen):** Hauptproblem des Wert-Kopfs sei die Ueberkonfidenz in den ersten Runden,
  daneben die Ueberanpassung an die Trainingsdaten.
- **Aus dem Bestand nachgelesen (2026-12-07, `evaluations/artifacts/value_tower_metric_sweep.json`, Tessa-Val-Satz,
  n je Runde 57.147 / 67.540 / 65.846 / 63.659 / 48.803 Val-Zeilen, Punktwerte OHNE Bootstrap, Seed 1 / Seed 2):**

  | Stand | Kennzahl (Soll 1) | R1 | R2 | R3 | R4 | R5 |
  | --- | --- | --- | --- | --- | --- | --- |
  | g2-b35sN `_p2row` Epoche 1 (Urform) | `slope_p` | 0,870 / 0,862 | 0,855 / 0,857 | 0,870 / 0,871 | 0,943 / 0,932 | 1,029 / 1,031 |
  | g2-b35sN `_p2row` Epoche 1 (Urform) | `spread_ratio` | 0,835 / 0,983 | 0,806 / 0,940 | 0,785 / 0,846 | 0,784 / 0,806 | 0,976 / 0,995 |
  | g2-b38sN Epoche 2 (128 kalt) | `slope_p` | 0,750 / 0,823 | 0,796 / 0,812 | 0,858 / 0,860 | 0,934 / 0,924 | 1,025 / 1,030 |
  | g2-b47dsN Epoche 2 (weiches Ziel) | `slope_p` | 0,831 / 0,870 | 0,845 / 0,826 | 0,862 / 0,865 | 0,929 / 0,930 | 1,014 / 1,024 |
  | g2-b47dsN Epoche 2 (weiches Ziel) | `spread_ratio` | 1,054 / 1,004 | 0,952 / 0,907 | 0,835 / 0,833 | 0,796 / 0,813 | 0,951 / 1,009 |
  | g2-b35s1 `_p2row` Epoche 8 (nur Seed 1) | `slope_p` | 0,679 | 0,587 | 0,645 | 0,756 | 0,907 |
  | g2-b35s1 `_p2row` Epoche 8 (nur Seed 1) | `spread_ratio` | 0,947 | 0,585 | 0,406 | 0,348 | 0,381 |

  Lesung des Koordinators (Hinweis, kein Befund, da ohne Bootstrap): die Siegchance ist in R1 bis R3 zu extrem
  (`slope_p` rund 0,86), in R5 passt sie; der Verfall ueber die Epochen ist der groessere Effekt; das weiche Ziel
  hebt die Breite in R1 / R2 auf rund 1, die Steigung der Siegchance aber kaum. Breite der Margin-Verteilung und
  Ueberkonfidenz der Siegchance sind zwei verschiedene Groessen. Brier R1 liegt bei allen sieben Staenden bei
  0,241 bis 0,244.
- **Was fehlt:** der parametrische Kopf (g2-b51) und alle Staende mit Turm-Lernrate 1,5e-05 waren nicht in der
  Grundmenge von par.7.
- **Lauf (PLAN, nach der Trainingskette g2-b44 / g2-b65):** dieselbe Sichtung (`value_tower_metric_sweep.py`, Dumps
  aus `checkpoint_val_eval.py --dump-predictions`) ueber g2-b65, g2-b44a, g2-b44b, g2-b42a und g2-b51a, je 2 Seeds,
  alle Epochen (10 Auswertungen). Kein neues Werkzeug. UNGEPRUEFT: ob die Val-Auswertung der Kette
  `entity_g2_value_arms.ps1` die Dumps schon schreibt (der Trockenlauf-Befehl traegt `--dump-predictions` nicht) und
  ob `checkpoint_val_eval.py` den parametrischen Hauptkopf von g2-b51a ohne Bloecke laedt. Kosten: beim letzten
  Mal 21.507 s fuer 22 Auswertungen, GEBREMST gemessen.
- **Gelesen wird (vor dem Lauf festgelegt):** `slope_p` und `spread_ratio` in R1 bis R3 am Brier-besten Stand und
  ueber die Epochen, je Seed, gegen g2-b65sN. Fragen: (1) mindert die parametrische Form die Ueberkonfidenz der
  Siegchance (g2-b51a gegen g2-b42a, beide 128 kalt, 1,5e-05); (2) aendert die offene Basis sie (g2-b44 gegen
  g2-b65); (3) verschiebt 1,5e-05 den Verfall nach hinten (g2-b65 gegen g2-b35 `_p2row`). Die Lesung ist ERKUNDEND
  wie par.7: Punktwerte, kein Verdikt ueber einen Arm; ein Unterschied, der tragen soll, wird gepaart mit
  Datei-Bootstrap nachgelesen (`value_tower_metrics.py --pairs`).

## par.7c Kalibrierungs-Arena g2-b66: kostet die Ueberkonfidenz im SPIEL? (registriert 2026-12-07, VOR Bau und Lauf)

Nutzer 2026-12-07, auf den Vorschlag des Koordinators (gleiches Netz, Siegchance je Runde entschaerft, gegeneinander
in der Arena): *"Ja, registrieren"*.

- **ERGEBNIS w7 (2026-12-08): par.8.6.** Gepoolt +3,42 Punkte je Partie fuer B (z +4,29, 80 Bloecke), Leseregel
  "kostet im Spiel"; Skala und Huellen-Gewicht dabei nicht getrennt.
- **ERGEBNIS w8 (2026-12-08): par.8.7.** Ohne Huelle gepoolt +2,43 Punkte je Partie fuer B (z +3,14, 80 Bloecke);
  Differenz zu w7 -0,985 bei SE 1,11, innerhalb 2 SE: nach der Leseregel unten traegt die SKALA den Effekt.
- **Frage:** die Offline-Zahlen zeigen eine zu extreme Siegchance (par.7b). Ob das die Suche schlechter macht, ist
  nie gemessen; darauf wuerden die Ziel-Arme g2-b62 und Quelle `d` (`PREREG_entity_round_result_heads.md`) bauen.
- **Praezedenz, nachgelesen 2026-12-07 (`PREREG_value_scale_correction.md`, Kopf und Design-Absatz):** eine GLOBALE
  monotone Skalen-Korrektur (`MOSAIC_VALUE_CAL_A/B`, Streckung B = 1,93, 2D-Netz v19 gegen die Heuristik) hatte im
  Erstlauf +6 Prozentpunkte n.s. und in der Replikation KEINEN Effekt. Die Richtung war damals umgekehrt (Kopf
  gestaucht), das Netz ein anderes, die Korrektur nicht je Runde. Folge fuer diesen Entwurf: eine Korrektur um den
  Faktor 0,86 am BESTEN Stand (Epoche 1) waere fast dasselbe Experiment mit kleinerem Faktor; erwartet wird dort
  nichts Messbares (Erwartung des Koordinators, keine Messung). Deshalb der Zuschnitt unten.
- **Zuschnitt: am UEBERANGEPASSTEN Stand messen, wo die Ueberkonfidenz gross und der Spielschaden bekannt ist.**
  g2-b35sN `_p2row` Epoche 8 verliert gegen Epoche 1 desselben Laufs gepoolt mit -16,71 Punkten Margin je Partie
  (z -29,3, 80 Bloecke, par.8.3). An diesem Stand (par.7-Sichtung, Punktwerte, Seed 1 / Seed 2): `slope_eu`
  0,625 / 0,678 (R1), 0,554 / 0,586 (R2), 0,629 / 0,634 (R3), 0,754 / 0,746 (R4), 0,921 / 0,917 (R5);
  `spread_ratio` 0,947 / 0,760, 0,585 / 0,498, 0,406 / 0,391, 0,348 / 0,347, 0,381 / 0,382.
- **Kennung und Seiten:** **g2-b66sN = g2-b35sN `_p2row` Epoche 8 mit Kalibrierung je Runde**, sonst bitgleich
  (gleiche Gewichte, gleiche Suche, gleiche Spec bis auf die Kalibrierung). Arena-Tag **w7**: A = g2-b35sN `_p2row`
  Epoche 8 (roh), B = g2-b66sN, Seeds 1 und 2, Aufbau wie W1 (200 Paare je Seed, @400, Blockgroesse 5, nativ,
  ohne A1). Kennung g2-b66 und Tag w7 vor der Vergabe gegriffen, ohne Treffer; naechste freie damals g2-b67 und w8 (inzwischen vergeben, Stand in STATUS).
- **Kalibrierung (PLAN):** je Runde R1 bis R5 eine lineare Stauchung des Blattwerts um 0,5,
  `E[u]' = 0,5 + s_r * (E[u] - 0,5)`, mit s_r = `slope_eu` der Runde, gefittet auf einer HAELFTE der Val-Dateien
  und auf der anderen nachgeprueft (Datei-Split, vor der Arena im Artefakt festgehalten). Korrigiert wird die
  Groesse, die die Suche liest (Blattwert `eu`), nicht `p_win`.
- **Bau (GEBAUT 2026-12-07, vor dem Lauf):** Spec-Feld `leaf_value_round_scale` je Seite (5 Zahlen, Runde 1 bis 5;
  `SearchConfig::leaf_value_round_scale`, `engine/src/net_mcts.rs:1562`; Leser `parse_leaf_value_round_scale`,
  `net_mcts.rs:2694`: genau 5 endliche Zahlen in (0, 4], schliesst `round_transition_leaf` 1 aus). Kein Env-Knopf.
  Formel `v' = 0,5 + s_r * (v - 0,5)`, geklemmt auf [0, 1], Runde des BEWERTETEN Zustands
  (`scale_leaf_value_for_round`, `net_mcts.rs:2737`); fehlt das Feld oder sind alle Faktoren 1, gibt die Funktion
  den Wert unveraendert zurueck (Bestand bitgleich durch fruehen Ausstieg). Der prozessweite Knopf
  `MOSAIC_VALUE_CAL_A/B` bleibt unberuehrt.
  - **Wirkstelle, genau eine:** `node_from_net_outputs` (`net_mcts.rs:5321`), auf den Blattwert des Netzes direkt
    VOR den Zustands-Korrekturen (`shape_leaf`). Die fruehere offene Frage ist damit beantwortet: der
    Entity-Blattwert `eu` geht ueber `blended_leaf_win_prob` (`net_mcts.rs:4162`) in den Knoten.
  - **Bewusst NICHT skaliert:** `win_p_leaf` (Buchhaltung, keine Zugwahl); die Tiling-Wahl S0
    (`self_play::value_select_win_prob`, `self_play.rs:2898`: argmax innerhalb EINER Runde, eine monotone
    Stauchung aendert die Wahl nicht); die Zustands-Korrekturen in `shape_leaf` (unter der Spec von w7 das
    Huellen-Potential, `envelope_search_c` 1,0).
  - **Pruefstand:** `cargo test --release --no-run` gruen; Lib-Suite 1002 gruen, 1 rot, 31 ignoriert, rot war
    `self_play::opponent_net_tests::role_swap_gives_the_same_game` (Seed 21) neben einem GPU-Training, allein
    wiederholt gruen (dieselbe Lastabhaengigkeit wie in `PREREG_entity_g2_window.md`, Bau- und Pruefdurchgang
    2026-12-03); ein lastfreier Gesamtlauf fehlt. Drei neue Tests, einer davon auf dem Champion-Netz.
- **Faktoren (FEST vor der Arena, 2026-12-07):** Werkzeug `tools/probes/leaf_value_round_scale_fit.py`, Artefakt
  `evaluations/artifacts/leaf_value_round_scale_fit_g2-b66.json`; Dump mit `tools/checkpoint_val_eval.py
  --dump-predictions` ueber `data/window_entity_g1_k12_val.txt` (150 Val-Dateien, Datei-Split 75 / 75 nach
  Position der sortierten Namen). Grundmenge wie `slope_eu` (mask_vw > 0, endliches M*, margin_nll, value_eu),
  Einheit Val-Zeile, je Runde n = 24.476 bis 33.899 auf Haelfte A und 24.327 bis 33.641 auf Haelfte B.
  - Seed 1 (`models/g2-b66s1.spec.json`): 0,6071 / 0,5172 / 0,6177 / 0,7365 / 0,9094 (R1 bis R5).
  - Seed 2 (`models/g2-b66s2.spec.json`): 0,6071 / 0,5416 / 0,6036 / 0,7228 / 0,9030.
  - Beide Specs gleichen `models/g2-b28sN.spec.json` bis auf dieses Feld.
  - Pruefung auf Haelfte B: der quadratische Fehler sinkt in allen 10 Zellen (z.B. R2 Seed 1 0,1690 auf 0,1616);
    die Steigung nach der Korrektur liegt aber in allen 10 Zellen UEBER 1 (1,02 bis 1,23, am hoechsten R1 Seed 2).
    Haelfte A ist durchweg extremer als Haelfte B, die Faktoren stauchen also etwas staerker, als es Haelfte B
    oder alle Zeilen verlangten (alle Zeilen: 0,625 / 0,678 in R1, deckungsgleich mit der Sichtung oben). Die
    Faktoren bleiben wie registriert die von Haelfte A; nichts nachgestellt.
  - Die Steigungen je Haelfte und ueber alle Zeilen sind unabhaengig vom Werkzeug nachgerechnet (np.polyfit auf
    denselben Dumps, auf 4 Stellen gleich).
- **Leseregel (vor dem Lauf):** gepoolte Margin je Partie B minus A auf Block-Ebene, 80 Bloecke, je Runde und mit
  den sechs Standard-Kennzahlen.
  - z >= 2: die Ueberkonfidenz kostet im Spiel. Der zurueckgewonnene Anteil der 16,71 Punkte wird berichtet; der
    Rest gehoert der schlechteren ORDNUNG der Stellungen.
  - |z| < 2: bei einem Stand, dessen Siegchance um den Faktor 0,55 bis 0,75 zu extrem ist, kostet die Skala im
    Spiel nichts Messbares; der Schaden der Ueberanpassung sitzt in der Ordnung. Dann tragen Arme, die NUR die
    Breite oder die Skala des Ziels aendern, keine Begruendung aus der Ueberkonfidenz mehr; g2-b62 und Quelle `d`
    werden dem Nutzer mit diesem Befund vorgelegt (kein Automatismus).
  - z <= -2: die Korrektur schadet; ebenfalls vorlegen.
- **Was die Arena NICHT trennt:** die Stauchung ist je Runde einheitlich. Ein Fehler, der von der Stellung abhaengt
  (in manchen Stellungen zu sicher, in anderen nicht), wird damit nicht behoben; ein Nullbefund sagt nur etwas
  ueber die SKALA.
  Zweitens (beim Bau gefunden, vor dem Lauf eingetragen): das Huellen-Potential der Spec (`envelope_search_c`
  1,0) wird NACH der Stauchung unskaliert addiert. Mit s_r < 1 in R1 bis R4 steigt sein relatives Gewicht gegen
  den Netzwert. w7 misst also Skala UND Gewichtung Netz gegen Huelle zusammen und trennt die beiden nicht.
- **Zusatz-Arena w8 OHNE Huelle (registriert 2026-12-07, vor dem Ende von w7 Seed 1; Nutzer: *"dann ist die frage
  ob wir irgendwie einen sauberen vergleich ohne huelle bekommen"*):** dieselbe Frage wie w7, aber mit
  `envelope_search_c` 0 auf BEIDEN Seiten, damit die Seiten sich nur in der Skala des Netzwerts unterscheiden.
  - **Seiten:** A = **g2-b69sN** = g2-b35sN `_p2row` Epoche 8 mit Spec `models/g2-b69sN.spec.json`
    (= `g2-b28sN.spec.json` mit `envelope_search_c` 0); B = **g2-b70sN** = derselbe Stand mit Spec
    `models/g2-b70sN.spec.json` (= `g2-b66sN.spec.json` mit `envelope_search_c` 0, also dieselben, schon festen
    Faktoren; kein neuer Fit). Sonst Aufbau wie w7. Kennungen g2-b69, g2-b70 und Tag w8 vor der Vergabe
    gegriffen, ohne Treffer.
  - **Leseregel (vor dem Lauf):** je Arena dieselbe Regel wie oben (z >= 2 / |z| < 2 / z <= -2 auf 80 Bloecken).
    Zusammen gelesen: ist die Margin in w8 aehnlich gross wie in w7 (Differenz der beiden gepoolten Margins
    innerhalb von 2 SE der Differenz), traegt die SKALA den Effekt; ist sie in w8 um mehr als 2 SE kleiner, kam
    ein Teil des w7-Effekts aus dem gestiegenen relativen Gewicht der Huelle; ist sie groesser, hat die Huelle
    einen Teil der Ueberkonfidenz bereits abgefangen.
  - **Grenze:** w8 misst in einer Suche OHNE Huelle, also nicht in der Bauform, in der die Netze sonst spielen;
    die absoluten Punktzahlen sind mit w7 nicht vergleichbar, nur die Margins B minus A.
  - **Stand zum Zeitpunkt der Registrierung (Offenlegung):** von w7 Seed 1 war ein Zwischenstand bekannt
    (30 Paare, Margin +4,75, SE 3,00, z 1,58 auf 6 Bloecken). Faktoren, Seiten und Leseregel von w8 haengen
    davon nicht ab.
  - Wie g2-b66 NUR Messinstrument; g2-b69 und g2-b70 sind keine Kandidaten.
- **Reihenfolge:** nach t5 und der Trainingskette g2-b44 / g2-b65; Quelle `d` ruht bis zum Ergebnis.
- **NUR Messinstrument, kein Rezept:** der Nutzer hat am 2026-12-01 eine nachtraegliche Temperatur je Runde als
  Weg abgelehnt (*"das waer wieder handcrafted. von dem wollen wir ja weg"*, `PREREG_entity_value_target.md`
  par.4j, "Notiert, nicht geplant"); Kalibrierung soll aus dem Training kommen. g2-b66 beantwortet allein, ob
  Ueberkonfidenz im Spiel kostet, und ist kein Kandidat fuer den Spieler.
  - **UEBERHOLT durch Nutzer-Klarstellung 2026-12-08 (nach w7 und w8):** *"ich hab nicht gesagt dass ich nicht
    stauchen moechte. das sind ja gemessene werte und keine handgesetzten."* Die Stauchung mit GEFITTETEN Faktoren
    (Werkzeug `tools/probes/leaf_value_round_scale_fit.py`, Faktoren aus den Val-Dateien des jeweiligen Stands) ist
    damit als Weg NICHT ausgeschlossen. Die Einstufung "nur Messinstrument" war die Lesung der Sitzungen aus dem
    Zitat vom 2026-12-01, kein Nutzer-Entscheid ueber gemessene Faktoren. Ob und wie die Stauchung Teil eines
    Rezepts wird (Fit je Stand, Datenbasis des Fits, Abnahme), ist NICHT entschieden und nichts davon gebaut.
- **Vorab gesucht (2026-12-07, Subagent ueber 22 Entity-Preregs, STATUS, `docs/`, Knopf-Register, Spec-Felder;
  `archive/history.md` vom Koordinator nachgegriffen):** in der Entity-Reihe gibt es keine Arena, deren Seiten sich
  nur in Skala, Kalibrierung oder Schaerfe des Werts unterscheiden. Geplant und ohne gefundenes Ergebnis: M4
  (Blattwert Siegchance gegen Erwartungsnutzen, `PREREG_entity_search_generations.md`); kein Suchknopf, der den
  Wert gegen den Prior gewichtet, ist dort als A/B gemessen (Befund des Agenten, vom Koordinator nicht Zeile fuer
  Zeile nachgeprueft).

## par.7d Kriterium "robust" fuer den Wert-Kopf (Nutzer 2026-12-07)

Nutzer 2026-12-07, zu "in R1 gibt es fast nichts zu holen, robust heisst dort nur, ehrlich 'weiss ich nicht' zu
sagen": *"das wuerde mir schon reichen"*, dann zum Vorschlag des Koordinators: *"ja schreib das kriterium fuer
robust so rein"*.

Ein Wert-Kopf gilt als robust, wenn alle drei Punkte erfuellt sind:

1. **Spiel:** in der Arena nicht schlechter als das gemeinsame Netz g2-b28 (gepoolte Margin, 80 Bloecke, nicht
   z <= -2).
2. **Ehrlichkeit je Runde:** die Steigung der Siegchance (`slope_p`, fuer den Blattwert `slope_eu`) liegt in R1 bis
   R3 nahe 1. **In R1 wird KEINE bessere Vorhersage verlangt, nur eine ehrliche:** Steigung nahe 1 bei einem Brier
   nicht ueber 0,25 (Muenzwurf). Gemessen daran fehlt der Urform in R1 nicht die Trefferquote, sondern die
   Zurueckhaltung (`slope_p` 0,870 / 0,862 bei Brier 0,242 / 0,241, par.7b).
3. **Kein Einbruch ueber die Epochen:** der Kopf haengt nicht daran, dass man die richtige Epoche erwischt (Bestand:
   `slope_p` in R2 faellt von 0,855 auf 0,587 zwischen Epoche 1 und 8, par.7b).

- **OFFEN, vor der ersten Anwendung als Verdikt festzulegen:** was "nahe 1" und "kein Einbruch" in Zahlen heisst.
  Eine Schwelle ohne Messung waere ein Handwert; sie braucht die Streuung von `slope_p` zwischen den Seeds und
  einen Datei-Bootstrap (bisher nur Punktwerte, Seed-Abstand in R1 bis 0,07 bei g2-b38). Bis dahin ist das Kriterium
  die Linie, an der Aeste gelesen werden, kein Tor.
- **Stand des Wissens (nicht gemessen):** Punkt 2 soll aus dem TRAINING kommen, nicht aus einer nachtraeglichen
  Stauchung je Runde (am 2026-12-01 als handgemacht notiert, am 2026-12-08 vom Nutzer fuer GEMESSENE Faktoren
  ausdruecklich nicht ausgeschlossen, siehe par.7c); ob die Ueberkonfidenz im
  Spiel ueberhaupt kostet, misst par.7c (ERGEBNIS 2026-12-08: sie kostet, mit und ohne Huelle, par.8.6 / par.8.7).
  Fuer Punkt 3 ist bisher kein Weg gefunden (Nutzer
  2026-12-07: *"bis dato haben wir auch keinen weg gefunden sie zu beheben"*).

## par.7e Kalibrierungs-Arena am gemeinsamen Netz g2-b28: ist es selbst zu selbstsicher? (registriert 2026-12-08, VOR Dump, Fit und Lauf)

Auftrag des Koordinators vom 2026-12-08 (laut ihm Nutzer: *"ja mach das"* auf seinen Vorschlag; das Zitat ist in
dieser Sitzung nicht gefallen). Anlass: w7 und w8 (par.8.6, par.8.7) sind am ueberangepassten Tuerme-Stand
g2-b35sN `_p2row` Epoche 8 gemessen; die Tuerme-Aeste sind zurueckgestellt, g3 wird mit dem gemeinsamen Netz
geplant (Tuerme-Prereg par.13, vom Koordinator berichtet, hier nicht nachgelesen).

- **Frage:** ist der beste Stand des gemeinsamen Netzes g2-b28sN im Spiel ebenfalls zu selbstsicher, und wie viel
  Margin ist dort mit einer Stauchung je Runde zu holen?
- **Seiten, Arena w9:** A = g2-b28sN (Export `models/alphazero_g2-b28sN_leafeu.onnx`, Spec
  `models/g2-b28sN.spec.json`, also MIT Huelle, die Bauform, in der g2-b28 sonst spielt). B = g2-b78sN = derselbe
  Export, Spec = `models/g2-b28sN.spec.json` plus `leaf_value_round_scale` mit den Faktoren aus dem Fit unten.
  Einziger Unterschied der Seiten: das Spec-Feld.
- **Worauf der Fit sitzt (geprueft 2026-12-08, vor dem Fit):** g2-b28sN traegt Rundenbloecke im Modus `leaf` (A1):
  Puffer `margin_round_mode` = 1 in beiden Checkpoints (`models/alphazero_g2-b28sN.pth`, gelesen;
  `engine/py/neural_net.py:1550-1556`). Im Export ist `value` = 2 x `value_eu` - 1 (Abweichung 0,0) und `value_eu`
  weicht von `value_eu_main` ab (groesste Abweichung 0,446 / 0,393); Grundmenge dieser Pruefung: 64 Zufallseingaben
  je Seed, onnxruntime, keine Spielstellungen. Die Suche liest damit in R1 bis R4 den Erwartungsnutzen des
  BLOCKS der Runde und in R5 den des Hauptkopfs. Der Dump (`tools/checkpoint_val_eval.py --dump-predictions`)
  schreibt unter `value_eu` dieselbe Groesse (Zeilen 474-483: `value_eu` aus den Blatt-Logits, Block der Runde in
  R1 bis R4). Die Faktoren fuer R1 bis R4 kalibrieren also die Rundenbloecke, der Faktor fuer R5 den Hauptkopf.
  Das Fit-Werkzeug laeuft dafuer mit `--allow-round-blocks`.
- **Fit wie bei g2-b66 (par.7c):** `tools/probes/leaf_value_round_scale_fit.py`; 150 Val-Dateien aus
  `data/window_entity_g1_k12_val.txt` (alle vom Erzeuger `selfplay_v35-b16-policy-s400-k12`, ausgezaehlt), Umgebung
  `tools/chains/entity_g2_tessa_val_eval_env.json` (gegen das Trainingsmanifest von g2-b25s1_p verglichen: gleich
  bis auf `MOSAIC_CARRIER_MANIFEST`, das nur das Policy-Gewicht betrifft). Datei-Split nach sortiertem Namen,
  gerade Position = Fit-Haelfte A (75 Dateien), ungerade = Pruefhaelfte B. Faktor je Runde = OLS-Steigung von
  u(M*) auf `value_eu` - 0,5 auf Haelfte A, Grundmenge Val-Zeilen mit mask_vw > 0 und endlichen Werten, auf 4
  Stellen gerundet. Die Faktoren stehen damit VOR der Arena fest und werden nach dem Fit hier eingetragen.
- **FAKTOREN FEST (2026-12-08, nach der Registrierung oben, vor der Arena;
  `evaluations/artifacts/leaf_value_round_scale_fit_g2-b78.json`, Dump-Lauf
  `leaf_value_round_scale_dump_eval_g2-b78.json`):** R1 bis R5, Fit-Haelfte A (75 Dateien, je Runde 24.476 bis
  33.899 Val-Zeilen): g2-b78s1 **0,8419 / 0,7297 / 0,8425 / 0,9128 / 1,0135**, g2-b78s2 **0,8924 / 0,7539 / 0,8312 /
  0,9067 / 1,0152** (Specs `models/g2-b78sN.spec.json`; gegen `models/g2-b28s1.spec.json` unterscheidet sich nur
  das Feld, per Diff geprueft fuer Seed 1). Zum Vergleich g2-b66: 0,61 / 0,52 / 0,62 / 0,74 / 0,91 (par.7c);
  g2-b28 ist nach diesem Fit deutlich weniger selbstsicher, in R5 gar nicht.
  - **Vor der Arena offengelegt: die Pruefhaelfte B traegt die Faktoren nur schwach.** Steigung auf B VOR der
    Korrektur (Seed 1 / Seed 2): R1 0,959 / 1,034, R2 0,870 / 0,876, R3 0,914 / 0,916, R4 0,956 / 0,955, R5 1,032 /
    1,035; NACH der Korrektur 1,139 / 1,158, 1,193 / 1,162, 1,085 / 1,102, 1,047 / 1,053, 1,018 / 1,019 (Soll 1).
    Der quadratische Fehler auf B faellt nicht: R1 0,16808 -> 0,16820 / 0,16813 -> 0,16828, R2 0,15469 -> 0,15478 /
    0,15441 -> 0,15439. Die auf A gefitteten Faktoren stauchen auf B also ZU STARK; ueber alle 150 Dateien liegt
    die Steigung bei 0,90 / 0,96 (R1), 0,80 / 0,81 (R2), 0,88 / 0,87 (R3), 0,93 / 0,93 (R4). Dieselbe Richtung
    (Haelfte A selbstsicherer als B) zeigte der Fit von g2-b66 auf denselben Dateien; das spricht fuer einen
    Unterschied der Datei-Haelften, nicht der Netze (Lesung, nicht gemessen). Die Faktoren bleiben wie registriert
    die der Haelfte A; ein Ergebnis z <= -2 oder |z| < 2 waere mit "zu stark gestaucht" vertraeglich und wird dann
    so gelesen, nicht als Beleg, dass g2-b28 ehrlich ist.
- **Offenlegung zur Datenbasis:** die Bloecke von g2-b28 sind je Block nach bester Epoche gewaehlt
  (`round_block_posttrain.best_epoch_per_block` im Checkpoint: R1 4, R2 2, R3 1, R4 1, beide Seeds). Auf welcher
  Liste diese Wahl fiel, ist hier NICHT nachgelesen; fiel sie auf dieselbe Val-Liste, sind die Fit-Zeilen von der
  Standwahl nicht unabhaengig. Und wie bei g2-b66: die Stellungen stammen aus Tessas Self-Play, nicht aus Partien
  von g2-b28.
- **Aufbau wie w7:** je Seed 200 Paare = 400 Partien = 40 Bloecke zu 5 Paaren, @400, c_puct 1,5, feste Laenge,
  h1 0,65, Basis-Seed 20263101, native Inferenz, 14 Threads, `--board-calls sequential`, ein Block nach dem
  anderen. Kette `tools/chains/entity_g2_value_swap_arena.ps1 -Tag w9 -A g2-b28sN -B g2-b78sN -ModelB g2-b28sN
  -SpecB models/g2-b78sN.spec.json -Seed N`; die Kette nimmt fuer das gemeinsame Netz die vorhandene Paritaet
  `entity_native_margin_parity_g2-b28sN.json` statt der Tuerme-Paritaet. Am Startlog wird geprueft, dass der native
  Pfad `rundenbloecke=true` und Blatt eu meldet.
- **Leseregel (vor Fit und Lauf):** gepoolte Margin je Partie B minus A auf Block-Ebene, 80 Bloecke, je Runde und
  mit den sechs Standard-Kennzahlen.
  - z >= 2: auch g2-b28 ist im Spiel zu selbstsicher; die Margin ist das, was dort mit der Stauchung zu holen ist.
  - |z| < 2: am besten Stand des gemeinsamen Netzes kostet die Skala nichts Messbares. Aufloesung: bei einer SE
    wie in w7 / w8 (0,80 / 0,77) bleiben Effekte unter rund 1,6 Punkten je Partie unerkannt.
  - z <= -2: die Stauchung schadet dort.
  - Die Arena laeuft unabhaengig von der Groesse der Faktoren. Liegen sie nahe 1, unterscheiden sich die Seiten
    kaum, und ein Ergebnis |z| < 2 ist dann die erwartete Lesung, kein Befund ueber die Methode.
  - Der Vergleich mit w7 (+3,42) ist arena-uebergreifend und beschreibend: anderes Netz, andere Faktoren, nicht
    gepaart ausgewertet.
- **Rolle der Seite B:** Messseite. Ob eine Stauchung mit gefitteten Faktoren Teil eines Rezepts wird, ist offen
  (Klarstellung des Nutzers vom 2026-12-08, par.7c); diese Arena entscheidet das nicht.
- **Kennungen:** g2-b78 und Tag w9 vor der Vergabe gegriffen (`evaluations/`, `docs/`, `models/`,
  `evaluations/artifacts/`): nur als "naechste freie" genannt, keine Vergabe. Naechste freie danach g2-b79 und w10.

- **w9 ABGEBROCHEN (2026-12-08, 09:47, auf Nutzer-Anweisung):** nach 15 Paaren von Seed 1 (3 Bloecke; Teilartefakt
  `evaluations/artifacts/value_swap_w9_s1_g2-b28s1_vs_g2-b78s1_s20263101_fixed200.json.partial.json` bleibt
  liegen, wird nicht ausgewertet). Kein Ergebnis, keine Lesung. Grund: die Fit-Basis (fremde Stellungen aus Tessas
  Self-Play, par.7f) soll erst ersetzt werden. Die Faktoren von g2-b78 und die Specs bleiben als registrierter
  Stand stehen; ob w9 mit ihnen noch laeuft, ist offen.

## par.7f Fit-Basis: eigene Partien von g2-b28 und die Blaetter der Suche (registriert 2026-12-08, VOR Erzeugung und Bau)

**FORTSETZUNG:** Ergebnisse, Lesart und alles Weitere zur Kalibrierung stehen seit 2026-12-08 in
`PREREG_entity_leaf_value_calibration.md`. Dieser Absatz bleibt als Registrierung von Bauform und Umfang stehen.

Nutzer 2026-12-08, auf die Frage nach der Datenbasis: *"kannst du auf partien von g2-b28 selbst fitten?"*, und auf
den Hinweis, dass auch eigene Partien nur gespielte Stellungen sind, nicht die Blaetter tief in der Suche: *"dann
brich die arena ab, mach die self plays und bau was du brauchst fuer die tiefen blaetter der suche"*.

- **Zwei Maengel der bisherigen Basis (par.7c, par.7e):** (1) die Val-Dateien sind Tessas Self-Play, also Stellungen
  eines anderen Spielers; (2) auch eigene Partien enthalten nur Stellungen der gespielten Linie, die Suche bewertet
  aber Blaetter unterhalb der Wurzel.
- **Stufe 1, eigene Partien in ARENA-FORM (Hauptlauf zusammen mit Stufe 2, Umfang und Seeds unten; kein Bau noetig):** Self-Play von g2-b28s1
  und g2-b28s2 gegen sich selbst, Rezept `models/entity_g2_b28_calibration.recipe.json`, Klassen `s1` / `s2`: je
  1.500 Partien = 150 Dateien, @400, 10 Threads, native Inferenz, Spec `models/g2-b28sN.spec.json`. Dateien
  `data/selfplay_g2-b28sN-arenaform_*`. KEIN Fenster-Material.
  - **Arena-Form (Nutzer 2026-12-08, *"Ja, neu starten"*):** `--deterministic` (meistbesuchter Zug, Gleichstand
    nach Q; `engine/src/self_play.rs:9760-9767`, laut Kommentar dort dasselbe Muster wie
    `net_mcts::best_root_child`), kein Wurzel-Rauschen, alle Erzeugungs-Knoepfe aus (Startslot-Streuung,
    Rueckgabe-Streuung, Spiegelknopf, tau-Zweig, Weg C), Umgebung `MOSAIC_ENTITY_NATIVE` 1 und
    `MOSAIC_R5_NET_SOLVER` 0 (wie das Spec-Feld). Insbesondere KEIN `MOSAIC_SINGLE_PASS_OTHER_VAL`: je Blatt zwei
    Vorwaertspaesse wie in den Wert-Tausch-Arenen, deren Artefakte als Umgebung nur `MOSAIC_ENTITY_NATIVE` tragen.
    Startzeile des Laufs: "Root-Noise AUS, Zugwahl ARGMAX (deterministisch), Startslot-Streuung AUS".
    Nicht Zeile fuer Zeile gegen die Arena-Funktion verglichen: ob die Arena an weiteren Stellen anders spielt als
    das Self-Play (Startspieler-Wechsel, Partie-Seed-Ableitung).
  - **Vorgeschichte:** ein Erstlauf in der Sockel-Form (Wurzel-Rauschen an, `start_slot_random_p` 0,15,
    `return_order_random_p` 0,81, `tie_mirror_p` 0,5, Einpass-Blattwert) lief 09:54 bis 10:00 und ist auf
    Nutzer-Anweisung abgebrochen; seine 5 Dateien (50 Partien) sind auf Nutzer-Anweisung geloescht. Grund: der
    Ausgang entsteht dort unter verrauschtem Spiel und auf Stellungen, die das Netz in der Arena so nicht erreicht.
  - Fit darauf wie par.7c / par.7e (Dump, Datei-Split gerade / ungerade, OLS je Runde), je Seed auf den EIGENEN
    Partien des Seeds. Berichtet wird neben den Faktoren der Vergleich mit den Faktoren aus Tessas Stellungen
    (par.7e) und die Steigung auf der Pruefhaelfte vor und nach der Korrektur.
- **Stufe 2, Blaetter der Suche (BAUFORM registriert 2026-12-08, vor dem Bau; GEBAUT, siehe "Bau" unten):**
  - **Grundmenge:** alle Knoten unterhalb der Wurzel, die die Suche mit dem Netz bewertet (Entscheidungsknoten und
    Ausgaenge von Zufallsknoten, auch Knoten mitten in einem Mehrschritt-Zug und Knoten, an denen das Drafting
    endet), ueber alle Suchen einer Partie GLEICHVERTEILT. Begruendung: jeder solche Knoten wird genau einmal
    bewertet und sein Wert geht einmal in die Rueckrechnung ein; gleichverteilt ueber die Bewertungen ist damit die
    Menge der Zahlen, die die Suche verbraucht. Keine Schichtung nach Tiefe; die Tiefe (Baumkanten, zaehlt
    Teilstufen und Zufallsknoten, keine Halbzuege) wird mitgeschrieben und der Fit zusaetzlich je Tiefenklasse
    BERICHTET.
  - **Stichprobe:** je Partie ein Reservoir von k Blaettern mit eigenem Zufallsstrom (abgeleitet, der Such- und
    der Partie-Strom bleiben unberuehrt). Schalter im Self-Play, Default aus: ohne Schalter kein Feld, keine
    Rechnung, kein Zufallsverbrauch, Bestand bitgleich (Netz-Paritaets-Fixture und Anker-Invarianz als Abnahme).
  - **Je Blatt gespeichert:** Zustand, Runde des Blatts und der Wurzel, Tiefe, Knotenart, der ROHE Netzwert, den
    die Suche gelesen hat (`value_eu` vor jeder Korrektur), Spieler am Zug, Besuche.
  - **Ausgang:** vom Blatt-Zustand aus spielt dasselbe Netz mit derselben Spec @400 die Partie zu Ende, nach dem
    Muster des Ausflugs (Weg B, `engine/src/self_play.rs`), mit neu gemischtem verdecktem Bestand, den keiner
    kennt (`reshuffle_hidden_world_for_excursion`). M* = End-Margin aus Sicht des Spielers, der am Blatt am Zug
    ist. Gefittet wird auf dem gespeicherten Suchwert, nicht auf einer Neuberechnung; die Neuberechnung dient nur
    als Gegenprobe.
  - **Benannte Grenzen:** (a) der Blatt-Zustand ist eine Welt, die die Suche aus Sicht des WURZELSPIELERS gezogen
    hat; die Sicht des Gegners auf seinen eigenen Rueckgabe-Block ist darin gesampelt. (b) Kann die Spielschleife
    eine Knotenart nicht fortsetzen (Start mitten in einer Stufe oder in der Tiling-Phase), wird diese Art
    ausgeschlossen und ihr Anteil berichtet. (c) Das Ausspielen folgt der Form der Stufe 1 (Arena-Form: deterministisch,
    ohne Wurzel-Rauschen).
  - **Fit und Leseregel (vor Bau und Lauf):** je Runde OLS-Steigung von u(M*) auf den Suchwert minus 0,5, Block =
    Quellpartie, Haelften nach Quellpartie geteilt; mindestens 100 Blaetter je Runde und Haelfte, sonst kein
    Faktor fuer diese Runde. Gelesen wird der Vergleich der drei Basen je Runde (Tessas Stellungen par.7e, eigene
    Partien Stufe 1, Suchblaetter Stufe 2): liegen die Blatt-Faktoren innerhalb der Streuung zwischen den
    Fit-Haelften bei den gespielten Stellungen, ist die gespielte Linie als Basis gut genug; liegen sie in
    mindestens zwei Runden und beiden Seeds ausserhalb, sitzt die Kalibrierung der Suche woanders als die der
    gespielten Linie, und Faktoren fuer eine Arena kommen aus den Blaettern.
  - **Bau (2026-12-08):** Schalter `--leaf-sample-k` / `MOSAIC_LEAF_SAMPLE_K` (Default 0), Reservoir in
    `engine/src/net_mcts.rs` (`leaf_sampler_offer_tree`), Ausspielen und Record in `engine/src/self_play.rs`
    (`leaf_sample_record`), Fit `tools/probes/leaf_sample_scale_fit.py`. Abnahme: Netz-Paritaets-Fixture gruen,
    Anker hv4 in beiden Modi GRUEN (`evaluations/artifacts/anchor_drift_live_wheel_20261208_leafsample.json`,
    `anchor_conservation_20261208_leafsample.json`). Die Blatt-Dateien liegen in `data/leafsample/`, nicht in
    `data/`: `train.py` (`all_files`) sammelt jedes `data/*.pkl` ohne Praefixfilter ein. Die Gegenprobe per
    Neuberechnung des Blattwerts ist NICHT gebaut.
  - **Kosten-Kurzlauf (2026-12-08, g2-b28s1, Seed 20279000, 20 Partien, k 4, chunk 10, 10 Threads; GEBREMST,
    daneben 96 s Testsuite eines Commits):** 844,4 s Wanduhr = 42,2 s je Partie samt 4 Blaettern (Manifest
    `data/manifest_g2-b28s1-leafcost_20261208_104218.json`). Die Partien allein kosten bei 0,15 Spielen je
    Sekunde (Fortschrittszeile des gestoppten Laufs, chunk 50) rund 133 s; Herleitung daraus: rund 9 s Wanduhr
    je Blatt gegen rund 7 s je Partie, ein Blatt kostet also etwa eine Partie. n = 80 Blaetter, alle 80
    ausgespielt, kein `skip_reason`. Verteilung (Grundmenge: die 80 Blaetter): Runde 1-5 = 15 / 21 / 23 / 7 / 14;
    Tiefe 1 nur 2, Tiefe 2-4 37, Tiefe 5 und mehr 41; Knotenart main 53, moon_order 11, rotation 9, stack_sub 6,
    drafting_end 1; Baumart decision 74, Zufallsausgaenge 6; Besuche 1 bei 49 von 80. Je Partie 40.474-51.048
    Kandidaten aus 128-159 Suchen (n = 20 Partien).
  - **UMFANG, festgelegt vor dem Hauptlauf (2026-12-08):** k = 2, 1.500 Partien je Seed, beide Stufen in EINEM
    Lauf je Seed (Rezept `common.leaf_sample_k` 2, Kette `tools/chains/entity_g2_b28_leaf_sample.ps1`). Das gibt
    3.000 Blaetter je Seed. Begruendung: die duennste Runde lag im Kurzlauf bei 7 von 80 (rund 9 %, n klein); bei
    10 % waeren es 300 Blaetter, also 150 je Haelfte gegen die Mindestzahl 100. k klein haelt die Blaetter einer
    Quellpartie wenige (Block = Quellpartie). Erwartete Kosten (Herleitung, nicht gemessen): 1.500 Partien plus
    3.000 Blaetter zu je etwa einer Partie bei 0,15 Spielen je Sekunde = rund 8 Stunden je Seed. Seeds 20277000
    (s1) und 20277500 (s2): die Basis 20276000 ist durch 100 Partien eines gestoppten Laufs verbraucht.
  - **Hauptlauf LAEUFT seit 2026-12-08 10:58 (s1, danach s2):** chunk 30 statt 50, weil ein Chunk samt Blaettern
    sonst rund 1.000 s gegen den Not-Deckel von 1.350 s braeuchte (ein Start mit chunk 50 nach Sekunden gestoppt,
    nichts geschrieben). Chunk 1 (30 Partien, 60 Blaetter) 10:58 bis 11:17, GEBREMST durch eine Testsuite daneben;
    Chunk 2 11:17 bis 11:22, rund 5 min ohne Nebenlast (Dateizeiten `data/leafsample/`), hochgerechnet gut 4 Stunden
    je Seed statt der hergeleiteten 8. Die Laufzeit steht am Ende im Manifest des Laufs.
- **Kennungen:** Self-Play-Dateien heissen nach dem Erzeuger und brauchen keine eigene Kennung. Fuer die Seiten
  spaeterer Arenen sind g2-b79 (Faktoren aus eigenen Partien) und g2-b80 (Faktoren aus Suchblaettern) sowie die
  Tags w10 / w11 vorgemerkt (gegriffen 2026-12-08, ohne Treffer); vergeben werden sie erst mit der Registrierung
  der jeweiligen Arena. NICHT VERFOLGT seit 2026-12-08 (Nutzer): keine Stauchungs-Arena auf g2-b28, die Stauchung
  laeuft als bedingter Schritt am Gewinner von g2-b81 und folgenden
  (`PREREG_entity_leaf_value_calibration.md` par.7); die vier Kennungen bleiben unvergeben.
  NACHTRAG 2026-12-10: t15 / t16 zeigen keinen Unterschied, es gibt keinen Gewinner
  (`PREREG_entity_brier_minimum_teacher.md` par.11); die Linie ist auf Nutzer-Entscheid geschlossen, die
  Stauchung an g2-b84 / g2-b85 entfaellt (`PREREG_entity_leaf_value_calibration.md` par.7).

## par.8 Ergebnisse

### par.8.1 W1 Seed 1 (2026-12-05, EIN Seed, Verdikt erst gepoolt mit Seed 2)

A = g2-b35s1_p2row_ep1, B = g2-b35s1_p2row_ep8, 200 Paare = 400 Partien, 40 Bloecke, @400, tract beide Seiten.
Artefakte `evaluations/artifacts/value_swap_w1_s1_*.json`. Laufzeit 10.678,7 s Wanduhr (26,7 s je Partie, 14
Threads), GEBREMST (GPU-Training g2-b47ds2 und zeitweise die Sichtung daneben).

- **Endstand:** Siege A 348, B 52. Margin B minus A -17,29 Punkte je Partie (Mittel ueber 40 Blockmittel, SE 0,80,
  z -21,7); eigene Punkte A 58,11, B 40,82 je Partie; Steine auf der Strafleiste A 8,50, B 12,96 je Partie.
- **Je Runde** (Rundensaldo B minus A, Punkte je Brett, z ueber 40 Bloecke; `value_swap_w1_s1_rounds.json`):
  R1 -0,35 (z -2,2), R2 -2,91 (z -9,6), R3 -5,40 (z -14,4), R4 -5,20 (z -10,3), R5 -1,14 (z -1,9), Summe -15,01
  (z -21,5). Davon Tiling-Punkte -11,26 (z -15,9), Strafe +4,49 (z +9,9), Spezial-Punkte -1,62 (z -6,9).
- **Gegen den Brier gelesen (beschreibend):** der Brier-Abstand dieses Paars ist in R1 klein (+0,0018) und in R2-R4
  gross (+0,014 bis +0,019); die Arena verliert in derselben Lage, kaum in R1, am meisten in R3 und R4. In R5 ist
  der Brier-Abstand +0,013, der Rundensaldo aber nicht nachweisbar verschieden.
- **Noch offen aus den sechs Standard-Kennzahlen:** Reihen- und Spaltenauslastung und Punkte je Wertungsplatte
  liegen als Artefakte vor (`value_swap_w1_s1_columns.json`, `_plate_points.json`) und werden mit dem gepoolten
  Verdikt berichtet.

### par.8.2 Aenderung des Aufbaus ab W1 Seed 2: native Inferenz (festgelegt 2026-12-05, vor dem Lauf)

Nutzer 2026-12-05: *"hast noch keine native inferenz fuer die tuerme gebaut?"*. Sie ist gebaut und abgenommen
(`PREREG_entity_shared_base_towers.md` par.5, "Native Inferenz fuer das Tuerme-Netz" und "Abnahme des Baus"), und
die Paritaet der beiden W1-Staende von Seed 1 meldet "nativ gleich PyTorch" (`towers_parity_g2-b35s1_p2row_ep{1,8}_leafeu.json`,
groesste Abweichung des Werts rund 7e-6). Die Arenen liefen trotzdem ueber tract, weil der Vermerk "nur tract" im
Exporter und in den Ketten nie nachgezogen wurde; Kosten rund das Dreifache (`docs/measured_runtimes.md`: nativ
rund 8 s, tract rund 23 bis 26 s je Partie).
Ab W1 Seed 2 laufen die Wert-Tausch-Arenen mit `-Inference native` auf BEIDEN Seiten. Die Seiten bleiben
untereinander gleich behandelt; die Partien von Seed 1 (tract) und Seed 2 (nativ) sind nicht zugweise vergleichbar,
das gepoolte Verdikt bleibt davon unberuehrt (verschiedene Netze je Seed ohnehin). UNGEPRUEFT: eine Tuerme-Arena
ueber den nativen Pfad ist noch nie gelaufen; die Laufzeit des ersten Laufs wird als Messwert eingetragen.

### par.8.3 W1 Seed 2 und gepooltes Verdikt W1 (2026-12-06): ENTSCHIEDEN in Richtung des Brier

A = g2-b35s2_p2row_ep1, B = g2-b35s2_p2row_ep8, 200 Paare = 400 Partien, 40 Bloecke, @400, NATIV beide Seiten
(`mosaic_env` im Artefakt: `MOSAIC_ENTITY_NATIVE` 1). Artefakte `evaluations/artifacts/value_swap_w1_s2_*.json`.
Laufzeit 11.299,3 s Wanduhr (28,2 s je Partie, 14 Threads, `cpu_s` 80.305), GEBREMST (GPU-Training g2-b47ds2 bis
00:18, danach Sichtung und g2-b47-Auswertung daneben).

- **Endstand Seed 2:** Siege A 314, B 86. Margin B minus A -16,12 Punkte je Partie (40 Blockmittel, SE 0,81,
  z -19,8); eigene Punkte A 58,39, B 42,27; Steine auf der Strafleiste A 9,12, B 12,79 je Partie.
- **Gepoolt W1 (80 Bloecke, 800 Partien, beide Seeds):** Margin B minus A **-16,71 Punkte je Partie** (SE 0,57,
  z -29,3, 95-%-Intervall -17,82 bis -15,59); Siege A 662, B 138. Nach par.5 Punkt 1: die Arena SIEHT den Wert-Turm,
  und zwar in der Richtung des Brier. Der Stand mit dem um 0,013 bis 0,022 schlechteren Brier in R2-R5 verliert
  deutlich; der Brier-Wert ist bei grossem Abstand als Richtungsanzeige bestaetigt. Ueber Abstaende von 0,001
  (Groesse der Arm-Unterschiede) sagt W1 nichts; dafuer sind W3 / W4 da.
- **Groessenordnung der Umrechnung (HERLEITUNG, erster von drei Punkten nach par.5):** Brier-Abstand im
  ungewichteten Mittel ueber R1-R5 0,0132 (Seed 1) und 0,0136 (Seed 2) aus par.3; gegen -17,29 und -16,12 Punkte
  sind das rund 12 bis 13 Margin-Punkte je 0,01 Brier. Das Mittel ueber die Runden ist eine Wahl, keine Messung
  (die Suche gewichtet die Runden nicht gleich); als Planungsgroesse erst mit W2 und W3 lesen.
- **Je Runde Seed 2** (Rundensaldo B minus A, Punkte je Brett, z ueber 40 Bloecke; `value_swap_w1_s2_rounds.json`):
  R1 +0,01 (z +0,0), R2 -1,83 (z -6,7), R3 -4,72 (z -13,7), R4 -5,64 (z -10,4), R5 -1,56 (z -3,4), Summe -13,74
  (z -19,9). Davon Tiling-Punkte -10,59 (z -16,8), Strafe +4,17 (z +8,3), Spezial-Punkte -1,20 (z -5,8). Gleiche
  Lage wie Seed 1: kaum etwas in R1, das meiste in R3 und R4, in R5 wenig trotz Brier-Abstand +0,015.
- **Kandidaten (par.5 Punkt 2):** an W1 urteilen alle gepaart gelesenen Kennzahlen (Brier, Log-Verlust, CRPS,
  Trennschaerfe V_P und E[u]; `value_tower_metrics_w1.json`) in R2-R5 beider Seeds wie die Arena. Keine scheidet
  aus, und W1 trennt sie nicht voneinander (par.1a); das leisten erst gegenlaeufige Paare aus der Sichtung (par.7).
- **Die sechs Standard-Kennzahlen, je Partie, A / B (Seed 1; Seed 2):**
  - Reihen: im Drafting vollgemachte Musterreihen B minus A -1,47 (z -11,9); -1,15 (z -11,3). Drafting-Zuege in
    Reihe 4-6 -1,66 (z -12,8); -0,64 (z -4,4), in Reihe 1-3 -0,89 (z -7,1); -1,04 (z -8,9), direkt auf die Strafleiste
    +0,87 (z +10,4); +0,69 (z +5,7). Gelegte Steine im Tiling -1,61 (z -16,4); -1,33 (z -14,9).
  - Spalten (`_columns.json`, n = 400 Bretter je Seite): volle Spalten 1,07 / 0,60; 1,01 / 0,76. Groesste
    Spaltenhoehe 5,75 / 5,40; 5,68 / 5,51. Spalten mit mindestens 4 Steinen 2,41 / 2,06; 2,39 / 2,08, mit mindestens
    3 Steinen 3,44 / 3,02; 3,37 / 2,99.
  - Strafleiste: Steine 8,49 / 12,96; 9,12 / 12,79; Rundenstrafe B minus A +4,49; +4,17 Punkte.
  - Wertungsplatten (`_plate_points.json`): Endwertung 8,04 / 5,75; 8,28 / 5,83 (gepaart A minus B +2,29, z +5,6;
    +2,46, z +6,6). Je Kriterium A minus B, nur Partien mit aktivem Kriterium: Vertikale Reihen +2,81 (z +4,5,
    61 Paare); +1,84 (z +3,1). Eckplatten +1,43 (z +3,3, 68 Paare); +1,69 (z +4,6). Aeussere Felder +0,93 (z +6,1,
    89 Paare); +0,83 (z +5,2). Spezialfelder +0,51 (z +1,2, 89 Paare); +1,50 (z +4,2). Diagonale, Horizontale,
    Farbenreiche Reihen und Mehrfarbige Felder: in mindestens einem Seed nicht nachweisbar (|z| < 2).
  - Eigene Punkte 58,11 / 40,82; 58,39 / 42,27. Tiling-Punkte 56,53 / 45,27; 57,38 / 46,78.
  - Margin: siehe oben.
- **Native Inferenz, erster Messwert (par.8.2):** nativ 28,2 s je Partie gegen tract 26,7 s je Partie in Seed 1,
  beide GEBREMST mit verschiedener Nebenlast. Der erwartete Faktor 3 ist NICHT eingetreten; ob der native
  Tuerme-Pfad in der Arena ueberhaupt schneller ist, ist damit offen und braucht einen kurzen Vergleich auf freier
  Maschine (gleiche Paare, beide Schalterstellungen). Bis dahin ist "nativ rund 8 s" fuer Tuerme-Arenen keine
  Planungsgroesse.

### par.8.4 W4, beide Seeds (2026-12-06): gepoolt entschieden, aber die Seeds sind UNEINIG

A = g2-b35sN_p2row_ep1 (Wert-Fusion 512 warm), B = g2-b38sN_ep2 (128 kalt), je Seed 200 Paare = 400 Partien,
40 Bloecke zu 5 Paaren, @400, NATIV beide Seiten, `--board-calls sequential`, Spec `models/g2-b28sN.spec.json`.
Wert-Tausch-Pruefung je Seed OK (ausserhalb S3 gleich). Artefakte `evaluations/artifacts/value_swap_w4_s{1,2}_*.json`.
Laufzeit 6.899,6 s und 6.789,4 s Wanduhr (17,2 und 17,0 s je Partie, 14 Threads, `cpu_s` 30.983 und 30.877), beide
GEBREMST (GPU-Training g2-b43 / g2-b42 und Val-Auswertungen daneben).

- **Margin B minus A, Punkte je Partie, aus den Blockmitteln (`per_pair_scores`, (b_score - a_score) / 2):**

  | | Bloecke | Margin | SE | z | Siege A : B | eigene Punkte A / B |
  | --- | --- | --- | --- | --- | --- | --- |
  | Seed 1 | 40 | -5,40 | 1,07 | -5,03 | 249 : 151 | 56,30 / 50,90 |
  | Seed 2 | 40 | +0,47 | 0,96 | +0,49 | 208 : 192 | 53,10 / 53,57 |
  | gepoolt | 80 | **-2,46** | 0,79 | -3,12 | 457 : 343 | |

  95-%-Intervall gepoolt -4,01 bis -0,92.
- **Lesung nach par.5 Punkt 1:** gepoolt entschieden in Richtung des Brier (B schlechter). ABER die Seeds sind
  uneinig: der Abstand Seed 1 minus Seed 2 ist -5,87 Punkte bei SE 1,44 (HERLEITUNG aus den zwei SE, z rund -4,1).
  Das gepoolte Mittel beschreibt also keinen gemeinsamen Effekt, sondern zwei verschiedene Netz-Paare; das Verdikt
  traegt Seed 1 allein.
- **Was die Offline-Kennzahlen dazu sagen (der eigentliche Befund):**
  - Brier, gepaart B gegen A an R3 / R4 / R5 (`towers_b43_pairs_s{1,2}.json`, Zeile g2-b38sN_ep2, Bezug minus B):
    Seed 1 -0,0013 / -0,0014 / -0,0009 (keine Runde signifikant), Seed 2 -0,0014 / -0,0022 (sig.) / -0,0015. Der
    Brier-Abstand ist in Seed 2 eher GROESSER, die Arena-Margin dort aber null.
  - K8a (par.6): 0,434 (Seed 1) und 0,440 (Seed 2) bei Rauschboden 0,178 / 0,200, also in beiden Seeds gleich.
  - Weder der Brier noch K8a unterscheiden die zwei Seeds, die Arena tut es mit 5,9 Punkten. Bei Abstaenden dieser
    Groesse (Brier 0,001 bis 0,002) sagt KEINE der beiden Kennzahlen die Margin eines einzelnen Netz-Paars voraus.
    Die Leseregel "besser / schlechter nach Brier" kann einen Arm-Unterschied dieser Groesse damit weder belegen
    noch ausschliessen; und "weder besser noch schlechter" heisst nicht "im Spiel gleich".
  - K8a: der Ausschlag an W4 entspricht in Seed 1 einem Spielunterschied, in Seed 2 keinem. Lesart (b) aus par.6
    (K8a misst Verschiedenheit, nicht Guete) ist damit die tragende; als Tor taugt K8a nicht.
- **Groessenordnung der Umrechnung (HERLEITUNG, zweiter Punkt nach par.5):** W1 gab rund 12 bis 13 Margin-Punkte je
  0,01 Brier; der W4-Abstand von rund 0,0012 bis 0,0017 (Mittel R3-R5) liesse danach -1,5 bis -2,2 Punkte erwarten,
  gemessen sind gepoolt -2,46. Das passt in der Groessenordnung, ist bei uneinigen Seeds aber kein Beleg.
- **Je Runde** (Rundensaldo B minus A, Punkte je Brett, z ueber 40 Bloecke; `value_swap_w4_s{1,2}_rounds.json`):
  Seed 1 R1 -0,46 (z -3,0), R2 -0,99 (z -3,4), R3 -1,18 (z -2,8), R4 -0,52 (z -0,9), R5 -1,51 (z -2,7), Summe -4,66
  (z -5,1), Endwertung -0,74 (z -2,2). Seed 2 R1 +0,65 (z +3,7), R2 +0,33, R3 +0,78, R4 -0,50, R5 -0,74, Summe +0,52
  (z +0,6), Endwertung -0,07.
- **Die sechs Standard-Kennzahlen (Seed 1; Seed 2), B minus A, wo nicht anders gesagt:**
  - Reihen: vollgemachte Musterreihen +0,21 (z +2,1); +0,36 (z +3,0). Drafting-Zuege in Reihe 4-6 -0,59 (z -3,6);
    +0,22 (z +1,8), in Reihe 1-3 +0,21; +0,15, direkt auf die Strafleiste +0,53 (z +5,1); -0,08 (z -1,1). Gelegte
    Steine im Tiling +0,06; +0,28 (z +2,4).
  - Spalten (`_columns.json`, n = 400 Bretter je Seite, A / B): volle Spalten 0,99 / 0,77; 0,93 / 0,89. Groesste
    Spaltenhoehe 5,70 / 5,53; 5,67 / 5,62. Spalten mit mindestens 4 Steinen 2,36 / 2,29; 2,24 / 2,38, mit
    mindestens 3 Steinen 3,28 / 3,34; 3,23 / 3,33.
  - Strafleiste: Steine +2,11 (z +4,6); +0,34 (z +0,8). Rundenstrafe +2,81 Punkte (z +5,3); +0,47 (z +0,9).
    Absolutwerte je Seite nicht ausgelesen.
  - Wertungsplatten (`_plate_points.json`, A minus B, gepaart ueber 200 Paare): Endwertung +0,74 (KI +0,08 bis
    +1,40); +0,07 (KI -0,65 bis +0,78). Je Kriterium in Seed 1 keines nachweisbar (Diagonale Reihen +0,48,
    Spezialfelder +0,34, Eckplatten +0,30, jedes KI schliesst die 0 ein); in Seed 2 Spezialfelder +1,01 (KI +0,34 bis +1,68),
    sonst keines.
  - Eigene Punkte: Tabelle oben. Tiling-Punkte -1,32 (z -1,8); +0,17 (z +0,2), davon vertikal -1,48 (z -2,7); +0,15.
    Kosten gezogener Kuppelplatten +0,54 (z +2,0); -2,26 (z -5,6).
  - Margin: Tabelle oben.
  - Lage in Seed 1: B verliert ueber Strafe (+2,81) und vertikales Legen (-1,48), nicht ueber die Platten. In Seed 2
    gleicht B dieselbe Schwaeche nicht aus, sie tritt gar nicht auf.
- **Folge (Koordinator):** die Grundform der Folgearme (128 kalt, g2-b38 Epoche 2) ist im Spiel in einem Seed klar
  schwaecher als 512 warm an Epoche 1 und im anderen gleich. Nutzer-Entscheid 2026-12-06: *"128 kalt bleibt"*; die Folgearme laufen weiter auf der Grundform g2-b38
  (`PREREG_entity_shared_base_towers.md` par.5b / par.5c).

### par.8.5 W3, beide Seeds (2026-12-06): ENTSCHIEDEN in Richtung des Brier, Seeds einig

A = g2-b38sN_ep1, B = g2-b38sN_ep8 (Wert-Fusion 128 kalt, Verfall ueber die Epochen), je Seed 200 Paare = 400
Partien, 40 Bloecke, @400, NATIV, `--board-calls sequential`, Spec `models/g2-b28sN.spec.json`. Wert-Tausch-Pruefung
je Seed OK. Artefakte `evaluations/artifacts/value_swap_w3_s{1,2}_*.json`. Laufzeit 4.937,2 s und 5.106,7 s Wanduhr
(12,3 und 12,8 s je Partie, 14 Threads, `cpu_s` 22.283 und 22.566), GEBREMST (GPU-Training g2-b42 daneben, bei Seed
2 zeitweise ein `cargo`-Bau).

- **Margin B minus A, Punkte je Partie, aus den Blockmitteln (`per_pair_scores`):**

  | | Bloecke | Margin | SE | z | Siege A : B | eigene Punkte A / B |
  | --- | --- | --- | --- | --- | --- | --- |
  | Seed 1 | 40 | -11,09 | 0,82 | -13,60 | 295 : 105 | 56,37 / 45,28 |
  | Seed 2 | 40 | -12,99 | 1,04 | -12,52 | 298 : 102 | 56,89 / 43,90 |
  | gepoolt | 80 | **-12,04** | 0,66 | -18,13 | 593 : 207 | |

  95-%-Intervall gepoolt -13,34 bis -10,74. Die Seeds sind einig (Abstand 1,90 bei SE 1,32, HERLEITUNG).
- **Lesung nach par.5 Punkt 1:** entschieden in Richtung des Brier. Der Verfall ueber die Epochen kostet auch auf
  Breite 128 kalt rund 12 Punkte je Partie; gegen W1 (Breite 512, -16,71) ist er kleiner, nicht weg.
- **Groessenordnung der Umrechnung (HERLEITUNG, dritter Punkt nach par.5):** Brier-Abstand im ungewichteten Mittel
  ueber R1-R5 aus par.3 0,0068 (Seed 1) und 0,0063 (Seed 2); gegen -11,09 und -12,99 sind das rund 16 und 21
  Margin-Punkte je 0,01 Brier, gegen 12 bis 13 bei W1. Die Umrechnung ist also NICHT konstant: sie liegt je nach
  Paar zwischen 12 und 21, und bei W4 (par.8.4) gibt derselbe Brier-Abstand in einem Seed 5 Punkte und im anderen
  keinen. Als Planungsgroesse taugt nur die Groessenordnung "gut 10 bis 20 Punkte je 0,01 Brier bei Abstaenden ab
  rund 0,006"; darunter traegt sie nicht.
- **Je Runde** (Rundensaldo B minus A, Punkte je Brett, z ueber 40 Bloecke; `value_swap_w3_s{1,2}_rounds.json`),
  Seed 1; Seed 2: R1 -0,09 (z -0,5); -0,07 (z -0,4). R2 -2,39 (z -8,8); -3,02 (z -9,2). R3 -3,88 (z -9,6); -4,49
  (z -11,0). R4 -4,11 (z -7,8); -4,70 (z -8,6). R5 +0,21 (z +0,4); +0,43 (z +0,9). Summe -10,26 (z -14,1); -11,85
  (z -13,3). Endwertung -0,84 (z -2,4); -1,19 (z -3,5). Das Bild folgt dem Brier-Abstand je Runde (par.3: gross in
  R2 bis R4, klein in R1 und R5); beschreibend, nach par.5 Punkt 3 keine Zuordnung.
- **Die sechs Standard-Kennzahlen (Seed 1; Seed 2), B minus A, wo nicht anders gesagt:**
  - Reihen: vollgemachte Musterreihen -1,42 (z -13,3); -1,15 (z -11,0). Drafting-Zuege in Reihe 4-6 -0,74 (z -5,7);
    -1,20 (z -7,4), in Reihe 1-3 -0,98 (z -8,1); -0,80 (z -6,9), direkt auf die Strafleiste +0,35 (z +3,6); +0,84
    (z +8,3). Gelegte Steine im Tiling -1,56 (z -16,3); -1,34 (z -13,5).
  - Spalten (`_columns.json`, n = 400 Bretter je Seite, A / B): volle Spalten 0,93 / 0,69; 0,97 / 0,69. Groesste
    Spaltenhoehe 5,63 / 5,46; 5,66 / 5,46. Spalten mit mindestens 4 Steinen 2,43 / 2,11; 2,47 / 2,10, mit
    mindestens 3 Steinen 3,49 / 3,09; 3,42 / 3,12.
  - Strafleiste: Strafpunkte je Partie A / B 9,01 / 11,18; 8,70 / 12,51. Steine B minus A +2,17 (z +5,1); +3,80
    (z +8,4). Rundenstrafe +1,38 Punkte (z +2,8); +3,75 (z +6,2).
  - Wertungsplatten (`_plate_points.json`): Endwertung A / B 7,39 / 6,55; 7,46 / 6,28 (gepaart A minus B +0,84,
    KI +0,12 bis +1,56; +1,19, KI +0,46 bis +1,92). Je Kriterium A minus B, in beiden Seeds nachweisbar: Vertikale
    Reihen +1,55 (KI +0,30 bis +2,80, 61 Paare); +1,78 (KI +0,54 bis +3,02). Aeussere Felder +0,48 (KI +0,18 bis
    +0,79, 89 Paare); +0,70 (KI +0,42 bis +0,98). Eckplatten nur in Seed 2 (+0,85, KI +0,09 bis +1,61). Diagonale,
    Farbenreiche, Horizontale Reihen, Mehrfarbige Felder, Spezialfelder: in keinem Seed nachweisbar.
  - Eigene Punkte: Tabelle oben. Tiling-Punkte A / B 56,86 / 46,48; 56,30 / 47,41 (B minus A -10,38, z -14,7;
    -8,89, z -10,5), davon vertikal -4,62 (z -9,8); -4,70 (z -9,4).
  - Margin: Tabelle oben.
- **Folge (Koordinator):** der beste Stand eines Arms wird gelesen und gespielt, nie der letzte; ein Arm ohne
  Verfall (g2-b42) ist deshalb auch bei gleichem bestem Brier ein Kandidat fuer die Arena
  (`PREREG_entity_shared_base_towers.md` par.5e, "Arena fuer g2-b42"); ERGEBNIS dort 2026-12-06: g2-b42a verliert
  gegen g2-b38sN Epoche 2 mit -2,89 Punkten (z -4,06, 80 Bloecke) bei Brier-Abstand 0,0001 / 0,0011.

### par.8.6 ERGEBNIS g2-b66 / w7, beide Seeds (2026-12-08): die Ueberkonfidenz kostet im Spiel, rund ein Fuenftel des W1-Verlusts

A = g2-b35sN_p2row_ep8 roh (Spec `models/g2-b28sN.spec.json`), B = g2-b66sN (derselbe Checkpoint
`models/alphazero_g2-b35sN_p2row_ep8_leafeu.onnx`, Spec `models/g2-b66sN.spec.json` mit `leaf_value_round_scale`,
Faktoren par.7c), je Seed n = 200 Paare = 400 Partien = 40 Bloecke zu 5 Paaren, @400, c_puct 1,5, feste Laenge,
NATIV beide Seiten (`mosaic_env` im Artefakt: `MOSAIC_ENTITY_NATIVE` 1), 14 Threads, `--board-calls sequential`
(Default der Kette `tools/chains/entity_g2_value_swap_arena.ps1`; das Artefakt protokolliert den Schalter nicht);
W1 lief mit `parallel`. Einheit der Margin: Punkte je Partie, B minus A, aus den Blockmitteln (`per_pair_scores`,
(b_score - a_score) / 2). Wert-Tausch-Pruefung entfaellt (beide Seiten derselbe Checkpoint, Unterschied nur in der
Spec). Auswertung `python -X utf8 tools/probes/value_swap_block_summary.py w7 --reference-loss 16.71`.
Artefakte `evaluations/artifacts/value_swap_w7_s{1,2}_g2-b35sN_p2row_ep8_vs_g2-b66sN_s20263101_fixed200.json`,
dazu `value_swap_w7_s{1,2}_rounds.json`, `_columns.json`, `_plate_points.json`.
Laufzeit Seed 1 9.743,0 s Wanduhr, 40.337,7 s CPU, 24,36 s je Partie, GEBREMST (`cargo` aus einem anderen
Worktree, restic-Snapshot ab 23:19, pre-commit-Haken mehrerer Commits); Seed 2 6.956,9 s Wanduhr, 32.585,0 s CPU,
17,39 s je Partie (Nebenlast in diesem Fenster nicht beobachtet; damit nicht als exklusiv belegt).

- **Margin B minus A, Punkte je Partie:**

  | | Bloecke | Margin | SE | z | Siege A : B | eigene Punkte A / B |
  | --- | --- | --- | --- | --- | --- | --- |
  | Seed 1 | 40 | +2,83 | 1,10 | +2,58 | 178 : 222 | 46,09 / 48,92 |
  | Seed 2 | 40 | +4,00 | 1,16 | +3,45 | 162 : 238 | 45,59 / 49,59 |
  | gepoolt | 80 | **+3,42** | 0,80 | +4,29 | 340 : 460 | |

  95-%-Intervall gepoolt +1,86 bis +4,98. Die Seeds sind einig (Abstand 1,17 bei SE 1,60, HERLEITUNG aus den zwei
  SE, z rund 0,7).
- **Zurueckgewonnener Anteil der W1-Bezugsgroesse** (16,71 Punkte je Partie, par.8.3, gleiche Einheit und Richtung):
  **0,205** (Intervall 0,111 bis 0,298), also rund ein Fuenftel.
- **LESUNG nach der Leseregel par.7c:** z = 4,29 >= 2, also **die Ueberkonfidenz kostet im Spiel**. B gewinnt rund
  ein Fuenftel des W1-Verlusts zurueck; der Rest (HERLEITUNG: 16,71 - 3,42 = 13,29 Punkte je Partie) gehoert nach
  derselben Regel der schlechteren ORDNUNG der Stellungen. Dazu zaehlt nach par.7c ("Was die Arena NICHT trennt")
  auch jeder stellungsabhaengige Kalibrierfehler, den eine je Runde einheitliche Stauchung nicht erreicht.
  Zwei Vorbehalte, ausdruecklich:
  - **(a)** w7 trennt Skala und Gewichtung Netz gegen Huellen-Potential nicht (`envelope_search_c` 1,0 wird nach
    der Stauchung unskaliert addiert, par.7c). Deshalb w8 (beide Seiten ohne Huelle, par.7c); **Ergebnis von w8:
    par.8.7** (ohne Huelle +2,43, z +3,14; Differenz zu w7 innerhalb 2 SE, die Skala traegt den Effekt).
  - **(b)** Die Faktoren stammen von Haelfte A; auf Haelfte B liegt die Steigung nach der Korrektur bei 1,02 bis
    1,23 (par.7c, "Faktoren"), die Stauchung ist also etwas staerker als noetig.
- **Je Runde** (Rundensaldo B minus A, Punkte je Brett, z ueber 40 Bloecke; `value_swap_w7_s{1,2}_rounds.json`),
  Seed 1; Seed 2:

  | | R1 | R2 | R3 | R4 | R5 | Summe R1-R5 | Endwertung |
  | --- | --- | --- | --- | --- | --- | --- | --- |
  | Seed 1 | **-0,72 (z -4,15)** | -0,43 (z -1,21) | +1,13 (z +2,51) | +2,16 (z +3,07) | +0,37 (z +0,59) | +2,50 (z +2,79) | +0,34 (z +0,87) |
  | Seed 2 | **-0,52 (z -3,24)** | +0,23 (z +0,72) | +0,23 (z +0,49) | +1,52 (z +2,82) | +1,57 (z +3,07) | +3,04 (z +3,10) | +1,00 (z +2,62) |

  - **Runde 1 ist in BEIDEN Seeds NEGATIV** (z -4,15 / -3,24): dort kostet die Stauchung Punkte, der Gewinn
    entsteht in R3 bis R5. Zusammensetzung in R1 (B minus A, Seed 1; Seed 2): Rundenstrafe inkl. Startspielerstein
    +0,28 (z +2,9); +0,23 (z +2,0), Startspielerstein genommen +0,11 (z +2,9); +0,11 (z +2,1), Drafting-Zuege in
    Reihe 4-6 +0,21 (z +3,9); +0,20 (z +3,5), Kosten gezogener Kuppelplatten +0,57 (z +3,5); +0,14 (z +1,4),
    Tiling-Punkte -0,04 (z -0,5); -0,17 (z -2,4). Ob das an der Skala selbst oder am gestiegenen relativen Gewicht
    der Huelle liegt, trennt w7 nicht (Vorbehalt a); beschreibend, keine Zuordnung.
  - Ueber alle Runden (Seed 1; Seed 2): Tiling-Punkte +3,77 (z +5,13); +4,55 (z +5,33), davon horizontal +1,59
    (z +4,45); +2,09 (z +3,94), vertikal +2,26 (z +4,40); +2,61 (z +5,35). Spezial-Punkte +0,70 (z +3,90); +0,38
    (z +2,05). Rundenstrafe (positiv gezaehlt, B zahlt mehr) +1,56 (z +2,87); +1,23 (z +2,10). Kosten gezogener
    Kuppelplatten +1,16 (z +3,75); +0,74 (z +3,34).
  - Gegen W1 gelesen (beschreibend): Epoche 8 verlor dort vor allem Tiling-Punkte (-11,26 / -10,59) und zahlte mehr
    Strafe (+4,49 / +4,17, par.8.1 / par.8.3). Die Stauchung holt einen Teil der Tiling-Punkte zurueck, die Strafe
    holt sie nicht zurueck, sie steigt weiter.
- **Die sechs Standard-Kennzahlen (Seed 1; Seed 2), B minus A, wo nicht anders gesagt:**
  - Reihen (`_rounds.json`, Anzahl je Brett, z ueber 40 Bloecke): vollgemachte Musterreihen +0,47 (z +3,91); +0,54
    (z +4,01). Drafting-Zuege in Reihe 4-6 +0,45 (z +3,42); +0,30 (z +2,01), in Reihe 1-3 +0,29 (z +2,26); +0,40
    (z +3,00), direkt auf die Strafleiste -0,17 (z -1,73); -0,26 (z -2,23). Gelegte Steine im Tiling +0,47
    (z +4,38); +0,54 (z +3,98). Brett-Zeilen (`_columns.json`, n = 400 Bretter je Seite, A / B): volle Zeilen 0,10 /
    0,10; 0,07 / 0,07, Summe der Zeilenfuellung 17,20 / 17,83; 17,12 / 17,74.
  - Spalten (`_columns.json`, n = 400 Bretter je Seite, A / B): volle Spalten 0,72 / 0,90; 0,81 / 0,95. Groesste
    Spaltenhoehe 5,48 / 5,59; 5,51 / 5,65. Spalten mit mindestens 4 Steinen 2,12 / 2,31; 2,09 / 2,28, mit mindestens
    3 Steinen 3,13 / 3,20; 3,06 / 3,21. Belegte Spezialfelder 1,22 / 1,38; 1,27 / 1,35.
  - Strafleiste: Strafpunkte der Strafleiste je Partie (`total_floor`, positiv; `engine/src/round_end.rs:447-451`)
    A / B 11,41 / 12,51; 11,59 / 12,28, gepaart B minus A +1,10 (KI +0,15 bis +2,05); +0,70 (KI -0,23 bis +1,62).
    Dieselbe Groesse je Runde summiert (`floor_tiles`, Record `floor_per_round`): +1,10 (z +2,42); +0,70 (z +1,52).
    Hinweis: `arena_round_breakdown.py` beschriftet `floor_tiles` als "Steine auf der Strafleiste"; das Record-Feld
    `floor_per_round` traegt aber die Strafpunkte der Runde (`round_end.rs:449-451`), keine Steinzahl. Rundenstrafe
    inkl. Startspielerstein siehe "Je Runde".
  - Wertungsplatten (`_plate_points.json`): Endwertung A / B 7,14 / 7,48; 6,55 / 7,55, gepaart B minus A +0,34
    (KI -0,39 bis +1,07); +1,00 (KI +0,29 bis +1,72). Je Kriterium, B minus A, Punkte je Partie, nur Partien mit
    beidseitig aktivem Kriterium, 95-%-KI (das Artefakt rechnet A minus B; Vorzeichen hier umgedreht):

    | Kriterium | Paare | Seed 1 | Seed 2 |
    | --- | --- | --- | --- |
    | Diagonale Reihen | 84 | 0,00 (-0,62 bis +0,62) | +0,24 (-0,26 bis +0,73) |
    | Eckplatten | 68 | +0,59 (-0,25 bis +1,43) | 0,00 (-0,71 bis +0,71) |
    | Farbenreiche Reihen | 78 | +0,03 (-0,11 bis +0,16) | 0,00 (-0,16 bis +0,16) |
    | Horizontale Reihen | 70 | +0,06 (-0,17 bis +0,30) | +0,11 (-0,10 bis +0,32) |
    | Mehrfarbige Felder | 61 | -0,25 (-1,30 bis +0,81) | +0,33 (-0,84 bis +1,50) |
    | Spezialfelder | 89 | -0,17 (-0,86 bis +0,52) | +0,56 (-0,17 bis +1,28) |
    | Vertikale Reihen | 61 | +0,75 (-0,63 bis +2,12) | +0,98 (-0,16 bis +2,11) |
    | Aeussere Felder | 89 | +0,07 (-0,22 bis +0,37) | **+0,49 (+0,18 bis +0,80)** |

    Nachweisbar ist nur Aeussere Felder in Seed 2; die Plattenpunkte tragen den Gewinn kaum, er sitzt im Tiling.
  - Eigene Punkte: Tabelle oben. Tiling-Punkte aus dem Log A / B 47,94 / 51,72; 47,45 / 52,00, Kuppel-Boni 5,22 /
    5,92; 5,50 / 5,88.
  - Margin: Tabelle oben.
- **Folge:** g2-b66 bleibt NUR Messinstrument (par.7c, Nutzer 2026-12-01); der Befund wird dem Nutzer vorgelegt. UEBERHOLT 2026-12-08: der Nutzer schliesst die Stauchung mit gemessenen Faktoren nicht aus (par.7c, Klarstellung; par.8.7 Folge).

### par.8.7 ERGEBNIS g2-b69 / g2-b70 / w8, beide Seeds (2026-12-08): auch ohne Huelle kostet die Ueberkonfidenz, die Skala traegt den Effekt

A = g2-b69sN (Spec `models/g2-b69sN.spec.json`, `envelope_search_c` 0, keine Stauchung), B = g2-b70sN (Spec
`models/g2-b70sN.spec.json`, `envelope_search_c` 0, `leaf_value_round_scale` mit den Faktoren von g2-b66, par.7c);
beide Seiten derselbe Checkpoint `models/alphazero_g2-b35sN_p2row_ep8_leafeu.onnx` (`model_a` = `model_b` im
Artefakt, Specs im Artefakt `spec_a` / `spec_b` nachgelesen). Je Seed n = 200 Paare = 400 Partien = 40 Bloecke zu
5 Paaren, @400, c_puct 1,5, feste Laenge, NATIV beide Seiten (`mosaic_env`: `MOSAIC_ENTITY_NATIVE` 1), 14 Threads,
`--board-calls sequential` (Default der Kette `tools/chains/entity_g2_value_swap_arena.ps1`, Zeile 30; im Artefakt
nicht protokolliert). Einheit der Margin: Punkte je Partie, B minus A, aus den Blockmitteln wie par.8.6.
Auswertung `python -X utf8 tools/probes/value_swap_block_summary.py w8 --reference-loss 16.71`.
Artefakte `evaluations/artifacts/value_swap_w8_s{1,2}_g2-b69sN_vs_g2-b70sN_s20263101_fixed200.json` (N = Seed),
dazu `value_swap_w8_s{1,2}_rounds.json`, `_columns.json`, `_plate_points.json`.
Laufzeit Seed 1 7.158,8 s Wanduhr, 33.227,3 s CPU, 17,90 s je Partie; der Start faellt mit dem Ende der Sonde
`arena_inference_share_w8_s1.json` zusammen (359,0 s Wanduhr; Ueberlappung nach Dateizeiten hoechstens Sekunden,
HERLEITUNG: mtime des Arena-Artefakts minus Wanduhr), daher nicht als exklusive Planungsgroesse. Seed 2 7.054,9 s
Wanduhr, 32.973,9 s CPU, 17,64 s je Partie, keine bekannte Nebenlast (nicht als exklusiv belegt).

- **Margin B minus A, Punkte je Partie:**

  | | Bloecke | Margin | SE | z | Siege A : B | eigene Punkte A / B |
  | --- | --- | --- | --- | --- | --- | --- |
  | Seed 1 | 40 | +2,90 | 1,21 | +2,39 | 174 : 226 | 43,63 / 46,53 |
  | Seed 2 | 40 | +1,96 | 0,97 | +2,03 | 193 : 207 | 44,44 / 46,40 |
  | gepoolt | 80 | **+2,43** | 0,77 | +3,14 | 367 : 433 | |

  95-%-Intervall gepoolt +0,92 bis +3,95. Anteil an der W1-Bezugsgroesse 16,71 Punkte je Partie: **0,146**
  (Intervall 0,055 bis 0,236).
- **LESUNG je Arena nach par.7c:** z = 3,14 >= 2, also **die Ueberkonfidenz kostet im Spiel auch in einer Suche
  ohne Huelle**.
- **LESUNG w8 gegen w7 nach der Zusatz-Leseregel par.7c:** Differenz der gepoolten Margins w8 minus w7
  2,4325 - 3,4175 = **-0,985** Punkte je Partie; SE der Differenz bei unabhaengiger Behandlung
  sqrt(0,77^2 + 0,80^2) = 1,11; |Differenz| < 2 SE (2,22). Damit **traegt die SKALA den Effekt**; ein Anteil des
  gestiegenen relativen Huellen-Gewichts am w7-Effekt ist nicht belegt.
  - Nebenrechnung, keine registrierte Auswertung: gepaart je Block (gleiche Block-Seeds in w7 und w8, 80
    Blockpaare, aus `per_pair_scores` beider Artefakte) -0,985, SE 1,12, z -0,88; die Paarung verkleinert die SE
    nicht.
  - **Grenzen, ausdruecklich:** (1) Die Regel erkennt einen Huellen-Anteil erst ab rund 2,2 Punkten; das
    95-%-Intervall der Differenz reicht von -3,16 bis +1,19 (HERLEITUNG: -0,985 +/- 1,96 x 1,11). Ein Anteil der
    Huelle bis in diese Groesse ist also nicht ausgeschlossen; der Punktschaetzer von w8 liegt um 0,985 unter w7.
    (2) w8 misst in einer Suche OHNE Huelle, also nicht in der Bauform, in der die Netze sonst spielen (par.7c,
    "Grenze"). (3) Vorbehalt (b) aus par.8.6 gilt unveraendert (dieselben Faktoren, etwas zu starke Stauchung).
- **Je Runde** (Rundensaldo B minus A, Punkte je Brett, z ueber 40 Bloecke; `value_swap_w8_s{1,2}_rounds.json`),
  Seed 1; Seed 2:

  | | R1 | R2 | R3 | R4 | R5 | Summe R1-R5 | Endwertung |
  | --- | --- | --- | --- | --- | --- | --- | --- |
  | Seed 1 | **-0,48 (z -2,89)** | +0,22 (z +0,68) | +0,52 (z +1,30) | +1,62 (z +2,73) | +0,20 (z +0,36) | +2,08 (z +2,01) | +0,86 (z +2,04) |
  | Seed 2 | -0,28 (z -1,71) | +0,21 (z +0,81) | +0,94 (z +2,46) | +0,57 (z +1,06) | +0,30 (z +0,54) | +1,74 (z +2,02) | +0,24 (z +0,62) |

  - Runde 1 ist wieder in beiden Seeds negativ, einzeln signifikant nur in Seed 1. Zusammensetzung in R1 (B minus
    A, Seed 1; Seed 2): Rundenstrafe inkl. Startspielerstein +0,25 (z +2,12); +0,12 (z +1,14), Startspielerstein
    genommen +0,11 (z +2,25); +0,04 (z +0,91), Drafting-Zuege in Reihe 4-6 +0,14 (z +2,36); +0,05 (z +0,67),
    Kosten gezogener Kuppelplatten +0,64 (z +3,01); +0,10 (z +0,73), Tiling-Punkte +0,18 (z +2,13); +0,01
    (z +0,12). Beschreibend: in w8 gibt es kein Huellen-Potential, das R1-Muster von Seed 1 kann dort also nicht
    aus dessen Gewicht kommen; eine Zuordnung fuer w7 folgt daraus nicht.
  - Ueber alle Runden (Seed 1; Seed 2): Tiling-Punkte +1,82 (z +2,24); +1,84 (z +2,53), davon horizontal +0,43
    (z +0,88); +0,58 (z +1,26), vertikal +1,35 (z +2,78); +1,16 (z +2,85). Spezial-Punkte +0,62 (z +2,77); +0,01
    (z +0,03). Rundenstrafe (positiv gezaehlt) -0,32 (z -0,59); -0,58 (z -1,15). Kosten gezogener Kuppelplatten
    +1,47 (z +3,47); +0,50 (z +2,00).
- **Die sechs Standard-Kennzahlen (Seed 1; Seed 2), B minus A, wo nicht anders gesagt:**
  - Reihen (`_rounds.json`, Anzahl je Brett, z ueber 40 Bloecke): vollgemachte Musterreihen +0,35 (z +2,87); +0,42
    (z +3,37). Drafting-Zuege in Reihe 4-6 +0,42 (z +2,69); +0,35 (z +2,77), in Reihe 1-3 +0,30 (z +2,45); +0,30
    (z +2,34), direkt auf die Strafleiste -0,36 (z -2,94); -0,40 (z -3,84). Gelegte Steine im Tiling +0,30
    (z +2,71); +0,48 (z +4,41). Brett-Zeilen (`_columns.json`, n = 400 Bretter je Seite, A / B): volle Zeilen 0,09 /
    0,07; 0,09 / 0,05, Summe der Zeilenfuellung 17,14 / 17,55; 17,03 / 17,53.
  - Spalten (`_columns.json`, n = 400 Bretter je Seite, A / B): volle Spalten 0,66 / 0,79; 0,70 / 0,79. Groesste
    Spaltenhoehe 5,38 / 5,50; 5,43 / 5,53. Spalten mit mindestens 4 Steinen 2,06 / 2,20; 2,10 / 2,19, mit mindestens
    3 Steinen 3,15 / 3,17; 3,09 / 3,19. Belegte Spezialfelder 1,20 / 1,31; 1,20 / 1,22.
  - Strafleiste: Strafpunkte der Strafleiste je Partie (`total_floor`, positiv; `engine/src/round_end.rs:447-451`)
    A / B 12,43 / 11,56; 12,09 / 11,20, gepaart B minus A -0,87 (KI -1,90 bis +0,16); -0,89 (KI -1,91 bis +0,12).
    Dieselbe Groesse je Runde summiert (`floor_tiles`, Record `floor_per_round`, Strafpunkte, keine Steine; siehe
    Hinweis par.8.6): -0,87 (z -1,74); -0,89 (z -2,13). B zahlt in w8 also WENIGER Strafpunkte; in w7 zahlte B mehr
    (+1,10 / +0,70, par.8.6). Arena-uebergreifend und beschreibend, keine Zuordnung.
  - Wertungsplatten (`_plate_points.json`): Endwertung A / B 6,38 / 7,24; 6,49 / 6,72, gepaart B minus A +0,86
    (KI +0,03 bis +1,68); +0,23 (KI -0,47 bis +0,94). Je Kriterium, B minus A, Punkte je Partie, nur Partien mit
    beidseitig aktivem Kriterium, 95-%-KI (Vorzeichen gegen das Artefakt umgedreht):

    | Kriterium | Paare | Seed 1 | Seed 2 |
    | --- | --- | --- | --- |
    | Diagonale Reihen | 84 | +0,36 (-0,08 bis +0,79) | +0,18 (-0,27 bis +0,63) |
    | Eckplatten | 68 | +0,16 (-0,69 bis +1,01) | -0,73 (-1,53 bis +0,07) |
    | Farbenreiche Reihen | 78 | -0,03 (-0,18 bis +0,13) | 0,00 (-0,14 bis +0,14) |
    | Horizontale Reihen | 70 | -0,09 (-0,30 bis +0,13) | -0,06 (-0,27 bis +0,14) |
    | Mehrfarbige Felder | 61 | +0,18 (-1,09 bis +1,45) | +0,48 (-0,61 bis +1,56) |
    | Spezialfelder | 89 | +0,32 (-0,49 bis +1,13) | +0,24 (-0,46 bis +0,93) |
    | Vertikale Reihen | 61 | +1,26 (-0,24 bis +2,77) | +0,46 (-0,86 bis +1,78) |
    | Aeussere Felder | 89 | +0,25 (-0,04 bis +0,53) | +0,09 (-0,24 bis +0,42) |

    Kein einzelnes Kriterium ist nachweisbar; nur die Summe der Endwertung in Seed 1.
  - Eigene Punkte: Tabelle oben. Tiling-Punkte aus dem Log A / B 46,95 / 48,77; 46,92 / 48,76 (gepaart +1,81, KI
    +0,24 bis +3,39; +1,84, KI +0,38 bis +3,29), Kuppel-Boni 4,975 / 5,59; 5,28 / 5,29.
  - Margin: Tabelle oben.
- **Nebenbefund, arena-uebergreifend und NICHT gepaart ausgewertet:** die A-Seiten punkten ohne Huelle niedriger
  (43,63 / 44,44 in w8 gegen 46,09 / 45,59 in w7). Keine Deutung; die absoluten Punkte sind nach par.7c ("Grenze")
  zwischen w7 und w8 nicht vergleichbar.
- **Folge:** dem Nutzer vorgelegt (2026-12-08). Nutzer dazu: *"ich hab nicht gesagt dass ich nicht stauchen
  moechte. das sind ja gemessene werte und keine handgesetzten."* Die Einstufung "nur Messinstrument" ist damit
  ueberholt (par.7c, Klarstellung); die Stauchung mit gefitteten Faktoren ist als Weg offen, entschieden oder
  gebaut ist dazu nichts. g2-b69 / g2-b70 (ohne Huelle) bleiben reine Messseiten, weil sie nicht in der
  Spiel-Bauform suchen.

## par.9 Abschluss (2026-12-14, Nutzer: *"schliess die Wert-Kennzahl-Prereg ab"*)

**Antwort auf die Frage der Prereg:**

1. **Grosser Brier-Abstand (rund 0,01 bis 0,02 in R2-R5):** der Brier-Wert gibt die Richtung des Spiels richtig an
   (W1 -16,71 Punkte je Partie, par.8.3; W3 entschieden, Seeds einig, par.8.5). Die Umrechnung ist nicht konstant (12 bis 13
   Margin-Punkte je 0,01 Brier bei W1, 16 und 21 bei W3); als Planungsgroesse taugt nur "gut 10 bis 20 Punkte je
   0,01 Brier bei Abstaenden ab rund 0,006" (par.8.5). Der vorhandene Abbruch der Arena entscheidet W1 schon nach 40 von 400 Partien je Seed (par.6d).
2. **Kleiner Abstand (0,001 bis 0,002, die Groesse der Arm-Unterschiede):** keine gepruefte Offline-Kennzahl sagt die
   Margin eines Paars voraus. Geprueft: Brier und zehn verwandte Ausgangs-Kennzahlen (Sichtung par.7), K8a
   Zugabweichung (empfindlich, ohne Richtung, trennt die W4-Seeds nicht, par.6 und par.8.4), K8b Ausgang an den
   Abweichungen (kein billiger Vorabtest, etwa so teuer wie die Arena, par.6b), K8c Regret gegen Tessa
   (durchgefallen, par.6c), K9 Entscheidungs-Schieflage (durchgefallen, Richtung an W1/W3 verkehrt, par.6b).
   Ueber Arm-Unterschiede dieser Groesse entscheidet die gepaarte Arena; der vorhandene Abbruch spart dort nichts
   (par.6d).
3. **K8a** bleibt Zusatzgroesse ohne Torfunktion: an W4 zeigt sie in beiden Seeds denselben Ausschlag, die Arena
   einmal -5,40 und einmal +0,47 (par.8.4).
4. **Ueberkonfidenz des Blattwerts** kostet im Spiel rund ein Fuenftel des W1-Verlusts (w7 +3,42, w8 +2,43,
   par.8.6, par.8.7); Kalibrierung und Stauchung leben seit 2026-12-08 in `PREREG_entity_leaf_value_calibration.md`.

**Was mit dem Abschluss entfaellt oder weiterwandert:**

- **W2** wird nicht mehr gespielt (nach par.7 nur noch eine zweite Bestaetigung der Richtung).
- **Kriterium "robust" (par.7d):** die Zahlen fuer "nahe 1" und "kein Einbruch" sind nicht festgelegt; das
  Kriterium bleibt Lese-Linie, kein Tor. Wer es als Tor will, legt die Schwellen in der Prereg fest, die es benutzt.
- **Stauchung mit gefitteten Faktoren (par.8.7, w9 abgebrochen par.7e):** offen als Weg, Ort ist
  `PREREG_entity_leaf_value_calibration.md`.
- **Streuung zwischen Seeds:** `PREREG_arena_seed_variance.md` (par.5 Seed-Duell g2-b87s1 gegen s2, registriert).
- **Werkzeuge:** `value_tower_move_divergence.py` (K8a) bleibt im Baum. `value_tower_move_outcome.py` (K8b, Einstieg
  `net_playouts_from_state_json`), `value_decision_skew.py` (K9) und `search_decision_regret.py` (K8c) sind seit
  2026-12-21 samt Tests entfernt (Nutzer-Entscheid E4, Git-Historie); der Einstieg `net_playouts_from_state_json`
  in `lib.rs`, `run_net_playouts_from_state` und der Helfer `restore_round_dome_count` samt Test sind seit
  2026-12-22 ebenfalls entfernt (Git-Historie).
