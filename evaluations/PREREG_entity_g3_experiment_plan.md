<!-- STATUS: ENTSCHIEDEN | Frage: Welche Trainingshebel (Plan T) und welche Lese- und Suchknoepfe (Plan S) traegt die dritte Generation der Entity-Linie, mit Schwerpunkt Wert-Kopf? | Beleg: Plan T (par.13a): Fenster 52.000 TRAEGT +4,36 je Partie (z 9,0), C/E/D ohne Effekt; Plan S (par.12, par.12b): S traegt +5,33 (z 9,4), Einpass verliert; S und Fenster 52.000 sind in die g4-Erzeugung uebernommen; geschlossen beim Generationswechsel g3 -> g4 (par.14). -->
<!-- OFFEN: keine (geschlossen 2026-12-20, Generationswechsel g3 -> g4) -->
# Versuchsplan g3: Plan T (8 Laeufe zu je 2 Seeds) und Plan S (7 gespielte Laeufe zu je 2 Seeds), Schwerpunkt Wert-Kopf (2026-12-10, nichts gebaut, nichts gelaufen)

Ausgelagert am 2026-12-11 aus `PREREG_entity_g3_window.md` par.12 (Nutzer: *"kannst für den g3 versuchsplan bitte eigene prereg machen, das gehört nichts ins g3 window"*). Inhalt unveraendert bis auf die Nummern: par.12.N heisst hier par.N; "Fenster par.X" meint `PREREG_entity_g3_window.md` par.X (Fenster, Erzeuger, Aeste und g4-Kandidaten bleiben dort).

Nutzer 2026-12-10: *"arbeite den versuchsplan für g3 aus. mir geht noch ein arm/fokus auf den value head ab."*
Grundlage ist der Vorschlag im Lagebericht `tools/chains/entity_gap_report_g2.md` Abschnitt 6; das Budget
(hoechstens 16 Laeufe, Mindestaufloesung IV, bis zu 8 Faktoren) steht in `CLAUDE.md`, Abschnitt
"Workflow-Praeferenzen". Dieser Absatz ist ein ENTWURF: verbindlich wird er erst mit den Nutzer-Entscheiden aus
par.8. Pruefstand: jede Zahl unten ist an der genannten Prereg-Stelle in dieser Sitzung GELESEN, nicht
nachgerechnet; was als HERLEITUNG markiert ist, ist keine Messung.

## par.1 Verhaeltnis zu Fenster par.3 und Fenster par.5

Fuer die Faktoren dieses Plans ersetzt der faktorielle Aufbau den Satz "jeder Ast bekommt einen eigenen Arm"
(Fenster par.3) und den Ausschluss eines faktoriellen Sweeps (Fenster par.5, erster Absatz). Der Paket-Arm aus Fenster par.5 Nr. 1 bis 3
ist in Plan T die Zelle mit allen drei Faktoren an (g3-b08) und braucht keinen eigenen Lauf. Fenster par.5 Nr. 4 (volles 2x2
fuer Ast W mal Ast U) bleibt gueltig und liegt ausserhalb dieses Plans. Aufgehoben vom Nutzer am 2026-12-11 (par.8 Nr. 1: *"aufheben"*).

## par.2 Wert-Kopf: wo er im Spiel sitzt und was schon gemessen ist

- **Wer spielt:** in den Runden 1 bis 4 ersetzt der Rundenblock den Hauptkopf, der Hauptkopf spielt nur Runde 5
  (`PREREG_entity_round_result_heads.md` par.1, dort mit `engine/src/entity_infer.rs:127` und `:1999-2002`).
  Die Bloecke werden auf eingefrorenem Rumpf nachtrainiert (ebd.).
- **Wo der Rueckstand liegt:** g2-b28 verliert gegen Tessa die Runden 2 bis 4 (-1,93 / -2,44 Punkte je Partie,
  Seed 1 / 2, n = 400 Partien je Seed) und gewinnt Runde 5 (+3,36 / +3,77); Lagebericht Abschnitt 2. Der
  Rueckstand liegt also dort, wo die Bloecke lesen, der Vorsprung dort, wo der Hauptkopf liest (HERLEITUNG aus
  den zwei Stellen, kein Beleg fuer eine Ursache).
- **Drei gemessene Maengel:** (1) Verfall ueber die Epochen: Brier-Minimum in Epoche 1 bis 2, Policy-Minimum in
  Epoche 7 (`PREREG_entity_brier_minimum_teacher.md` par.1); (2) zu scharfe Werte in R2 und R3: Steigung 0,74 bis
  0,84 und 0,88 bis 0,95 an g2-b28 (`PREREG_entity_leaf_value_calibration.md` par.6.6); (3) Versatz auf sauberem
  Spiel: Achsenabschnitt -0,063 / -0,096 / -0,084 in R2 bis R4 (Arena-Form, 1.500 Partien), mit der vollen
  Erzeugungs-Einstellung -0,021 / -0,030 / -0,014 (300 Partien; ebd. par.8.1, Zwischenstand ohne Verdikt).
- **Bilanz der Trainingshebel am gemeinsamen Netz (alle gelaufen, Fundstelle je Zeile):**

  | Hebel | Ergebnis | Fundstelle |
  | --- | --- | --- |
  | mehr Suchwert im Ziel (lambda) | geschlossen als festes lambda; lambda JE RUNDE offline gestuetzt, Wiedervorlage g4 (Fenster par.11 B, Nachrechnung 2026-12-10) | `PREREG_entity_shared_base_towers.md` par.8 |
  | jede Partie seltener zeigen (g2-b31) | keine Lesung erfuellt, keine Arena | `PREREG_entity_g2_lambda_sweep.md` par.7 |
  | neuer Wertkopf auf spaetem Rumpf (g2-b10, g2-b26) | kein Arena-Signal | `PREREG_entity_g2_value_head_retrain.md` Kopf |
  | Bloecke auf dem Rumpf der Epoche 7 (g2-b25) | -2,19 gegen g2-b01 (z -3,00) | `PREREG_entity_g2_carrier_mask_arena.md` Kopf |
  | kleine Lernrate bis zum Minimum (g2-b86) | nicht besser (Seed 1) | `PREREG_entity_brier_minimum_teacher.md` par.7 |
  | Lehrer-Ziel ab dem Brier-Minimum (t15, t16) | -0,10 / +0,08, kein Unterschied | ebd. par.11 |
  | Blockform weich, parametrisch, Lehrer der Folgerunde (t9 bis t13) | zwei verlieren, drei offen | `PREREG_entity_round_result_heads.md` par.10 |
  | zwei Tuerme | zurueckgestellt | `PREREG_entity_shared_base_towers.md` par.13 |
  | **Blockform g2-b87 (Zielquelle `d`)** | **+1,62 (z 3,34, 120 Bloecke)** | `PREREG_entity_round_result_heads.md` par.12 |
  | **spaete Policy auf fruehem Wert (g2-b30, zwei Netze)** | **+1,31 (z 2,25)** | `PREREG_entity_g2_actor_critic.md` par.1 |
  | **Stauchung beim Lesen (w7, w8; nur am Tuerme-Stand)** | **+3,42 / +2,43** | `PREREG_entity_value_metric_validation.md` par.8.6 |

- **Folge fuer g3 (HERLEITUNG des Koordinators):** fuer Rumpf und Kopfform gibt es am gemeinsamen Netz keinen
  ungemessenen Trainingshebel mehr, der einen Platz im Plan verdient. Offen und messbar sind drei Dinge: die
  MENGE, an der der Wert lernt (Faktor A von Plan T, mit eigenen Wert-Lesepunkten, par.6), das ZIEL des
  Hauptkopfs (Faktor C von Plan T) und wie die Suche den Wert LIEST (Plan S: Blattwert M4 und Einpass, beide gebaut
  und vor der Erzeugung messbar; bis 2026-12-11 stand hier die Stauchung). Der Schwerpunkt Wert-Kopf liegt damit in Plan S. (Fassung nach dem Umbau vom
  2026-12-10; der erste Entwurf fuehrte hier noch "saubere Partien" und "Versatz je Runde", par.4.)
- **Nicht aufgenommen, mit Grund:** g2-b09 (`root_win_p` statt `root_q`, `PREREG_entity_root_win_p_blend.md`)
  aendert den Seiten-Term des Bestandsverlusts. Die Stufe 2 von g2-b87 lernt ohne Seiten-Zerlegung gegen die
  gefaltete Verteilung (`PREREG_entity_round_result_heads.md` par.11, "KORREKTUR DES VERLUSTS"); der Arm wirkte
  im Spiel also nur ueber Runde 5, den Rumpf und den Lehrer (HERLEITUNG). Er bleibt in seiner Prereg, offline
  entscheidbar. Derselbe Vorbehalt gilt fuer Faktor C, der auf Nutzer-Auftrag im Plan steht (Fenster par.6).

## par.3 Plan T: Trainingshebel (2^(4-1), Generator E = ACD, 8 Laeufe zu je 2 Seeds = 16 Trainings)

**Zaehlung (Nutzer 2026-12-10: *"ich glaub wir müssen präzisieren mit 8 läufen mein ich eigentlich 8x jeweils 2
seeds."*):** ein Lauf ist eine ZELLE des Plans mit 2 Seeds (so jetzt in `CLAUDE.md` und im Skill). Verlauf des
Tages: der erste Entwurf fuehrte als dritten Faktor "saubere Partien" (gestrichen, par.4), die zweite Fassung
war ein 2^2 mit zwei Seeds (nach dieser Zaehlung nur vier Laeufe). Dritter Faktor ist jetzt das Chip-Gedaechtnis
(Nutzer 2026-12-10: *"das wäre der kandidat und soweit ich weiß liefert der erzeuger die daten"*), vierter
Faktor Weight Decay als Trainingsarm gegen den Verfall des Werts (Nutzer 2026-12-10: *"an sich kannst weight
decay als vierten faktor reinwerfen ja"*).

| Faktor | Stufe aus | Stufe an | Was vorher gebaut sein muss |
| --- | --- | --- | --- |
| A Fenstergroesse | 26.000 Partien | 52.000 Partien (26.000 ist Teilmenge) | doppelte Erzeugung (Fenster par.4) |
| C Form-Ziel des Hauptkopfs aus der Suche | Partie-Ende | Mischung mit der Glocke aus `root_margin_mean` / `root_margin_sq_mean` | Cache-Feld und Verlust (Fenster par.6); mu 0,3 (par.8 Nr. 6) |
| D Chip-Gedaechtnis im Netzeingang | Eingang 890 | Eingang 920 (30 Chip-Werte, Bauform g2-b14) | gebaut (`PREREG_entity_g2_input_package.md` par.2); eigener Cache |
| E Weight Decay im Rumpf-Training | 0 (Bestand: Adam ohne Weight Decay, `train.py:3269-3278`) | 1e-4, entkoppelt (AdamW), ganzes Netz, nur im Rumpf-Training (Rundenbloecke ohne) | NICHT gebaut: Rezept-Knopf in `train.py`; Stufe entschieden (par.8) |

| Lauf | A | C | D | E | Trainings |
| --- | --- | --- | --- | --- | --- |
| g3-b01 | 26.000 | aus | aus | aus | s1, s2 |
| g3-b02 | 52.000 | aus | aus | an | s1, s2 |
| g3-b03 | 26.000 | an | aus | an | s1, s2 |
| g3-b04 | 52.000 | an | aus | aus | s1, s2 |
| g3-b05 | 26.000 | aus | an | an | s1, s2 |
| g3-b06 | 52.000 | aus | an | aus | s1, s2 |
| g3-b07 | 26.000 | an | an | aus | s1, s2 |
| g3-b08 | 52.000 | an | an | an | s1, s2 |

- **Vermengung (Aufloesung IV):** Haupteffekte frei von Zweifach-Wechselwirkungen; AC mit DE, AD mit CE, AE mit
  CD. Die inhaltlich erwartete Wechselwirkung A mal E (wirkt Weight Decay bei doppeltem Fenster schwaecher?)
  liegt auf C mal D (Form-Ziel mal Chip-Gedaechtnis); dass diese klein ist, ist ANNAHME.
- **Abweichung von Fenster par.4:** g3-b02 ist dort der schlichte Arm mit 52.000 Partien; hier traegt er Weight Decay.
  Der reine Mengenvergleich ist der Haupteffekt A ueber alle acht Laeufe, nicht mehr g3-b02 gegen g3-b01.
- **Faktor E, Anlass (gelesen 2026-12-10):** der Verfall ist Auswendiglernen auf Partie-Ebene (Train-Brier
  faellt, Val-Brier steigt, 10 von 10 Laeufen; `PREREG_entity_g2_lambda_sweep.md` par.5). Nicht geholfen haben:
  jede Partie seltener zeigen (g2-b31, ebd. par.7) und das Lehrer-Ziel ab dem Brier-Minimum (g2-b84 / g2-b85
  gegen g2-b28 -0,10 und +0,08, `PREREG_entity_brier_minimum_teacher.md` par.11). Klassische Regularisierung ist
  in der Entity-Linie nie gemessen: Adam ohne Weight Decay, Dropout im Python-Code ausserhalb der Tests ohne
  Treffer (grep 2026-12-10). Gewichtsmittelung ist NICHT aufgenommen (v35-b08: gemittelter Stand schlechter als
  der Brier-beste, `PREREG_v35_window.md` par.16a). Erwartung begrenzt: am Hauptkopf hat bisher kein Eingriff in
  der Arena getragen (par.2).
- **Faktor E, Lesepunkte:** neben der Arena die Epoche des Brier-Minimums und die Luecke Val minus Train je
  Epoche (Verfahren des Train/Val-Brier-Tests); der Faktor wirkt auf den Verfall, wenn die Luecke kleiner
  bleibt, und im Spiel nur, wenn der Haupteffekt z >= 2 erreicht.

g3-b01 und g3-b02 sind die Arme aus Fenster par.4; g3-b03 bis g3-b08 am 2026-12-10 gegriffen (`evaluations/`, `docs/`,
`tools/`, `models/`), ohne Treffer.

- **Faktor D, Herkunft:** g2-b14 verlor gegen den Zwilling g2-b29 gepoolt -2,07 Punkte je Partie (z -2,63, 80
  Bloecke) und wird in g3 wiederholt (Fenster par.8; `PREREG_entity_g2_input_package.md` par.2).
- **Faktor D, Datenlage (geprueft 2026-12-10):** die Record-Felder `hidden_bonus_chip_kinds` und
  `spent_bonus_chips` stehen in aktuellen Self-Play-Dateien (je EINE Datei entpackt und nach den Feldnamen
  durchsucht: `selfplay_g2-b28s1-arenaform_20261208_1116_g10.pkl`,
  `selfplay_g2-b28s1-offsetcause-all_20261209_0746_g10.pkl`, `selfplay_g1-b58-value-plain_20261203_0436_g10.pkl`;
  Anwesenheit des Namens, keine Inhaltspruefung). Eine Erzeugung mit dem heutigen Wheel liefert sie also. In g2
  fehlten sie in den Tessa- und v34-Klassen, deshalb das Teilfenster (ebd.). Folge fuer das g3-Fenster: es darf
  nur Dateien mit den Feldern enthalten, der Record-Export bricht sonst ab (ebd., "g2-b14 auf dem Teilfenster").
- **Faktor D, Vorbehalt:** als Grund des Scheiterns in g2 ist dort notiert, die Frage
  sei "auf Daten des Erzeugers g1-b58 (Lehrer ohne Chip-Block)" nicht beantwortbar (ebd., laut Bericht der
  zweiten Maschine). Auch g2-b87 hat keinen Chip-Block (Eingang 890, HERLEITUNG aus der Bauform auf
  `g2-b25sN_p_ep2`); seine Partien tragen die Felder, sein Spiel nutzt das Gedaechtnis aber nicht. Ob das die
  Frage wieder unbeantwortbar macht, ist Nutzer-Entscheid vor dem Lauf (par.8 Nr. 7). Lesart des Koordinators
  (HERLEITUNG): der Wert-Kopf kann den Eingang auch aus diesen Partien nutzen (sein Ziel ist das echte Ende),
  die Policy-Ziele enthalten kein gedaechtnisgestuetztes Spiel; Erwartung in g3 neutral bis leicht positiv, der
  volle Test waere ein Erzeuger mit Chip-Eingang in g4. Der Vorbehalt erklaert nicht den VERLUST in g2 (gegen
  den Zwilling waere ein nutzloser Eingang neutral); dessen Grund ist offen.
- **Faktor D, BERICHTIGUNG der Lesart (Code gelesen 2026-12-10, Nutzer-Auftrag):** die Suche kennt die Multimenge
  der verdeckten Chips. `determinize_hidden_information_for_body` (`engine/src/net_mcts.rs:3099-3122`) nimmt die
  ECHTEN verdeckten Chips des Zustands (Vorrat plus nicht aufgedeckte Fabrik-Chips), mischt sie und verteilt sie
  neu; aufgedeckte bleiben stehen. Aktiv (`DETERMINIZE_ROOT_HIDDEN_INFO` true, `:3056`), eine Welt je Suche
  (`NUM_DETERMINIZATIONS` 1, `:3189`). Jeder Chip, den die Suche im Baum aufdeckt, stammt also aus dem wahren
  Restbestand; genau dieselbe Menge zaehlt der Eingangsblock (`serialize.rs:516-528`, `chip_memory.rs` Kopf: "Eine
  Determinisierung der Suche ... aendert die Multimenge nicht"). Folge: die Policy-Ziele JEDES Erzeugers enthalten
  bereits Spiel mit Chip-Wissen, soweit die Suche bis zu einer Aufdeckung reicht (eine gezogene Welt, also
  verrauscht); was fehlt, ist allein, dass das NETZ am Blatt und im Prior den Restbestand nicht sieht. Der
  Vorbehalt "Lehrer ohne Chip-Block" ist damit schwaecher als oben geschrieben: ein Erzeuger mit Chip-Eingang ist
  keine Voraussetzung. Zugleich begrenzt es den erwartbaren Gewinn (HERLEITUNG): der Eingang liefert dem Netz, was
  die Suche schon hat.
- **Faktor D, Einordnung des Nutzers (2026-12-10): *"naja, eigentlich gehört er hinein aus transparenz gründen.
  die sachen sind halt bekannt."*** Der Block zeigt nur, was ein Spieler mit Gedaechtnis rechtmaessig weiss
  (`chip_memory.rs` Kopf, Abschnitt "Sicht"); die Frage ist damit eine der Sicht, nicht nur der Staerke
  (`CLAUDE.md`, "Symmetrische Defekte sieht keine Arena"). LESEREGEL, ENTSCHIEDEN (Nutzer auf den Vorschlag des
  Koordinators: *"Ja, passt"*): Faktor D bleibt in g3 ein Faktor, weil die einzige Messung ein Verlust
  ist (-2,07, z -2,63); er wird aber mit umgekehrter Beweislast gelesen: der Chip-Eingang wird Standard ab g4,
  SOFERN sein Haupteffekt nicht verliert (z > -2); bei z <= -2 geht der Befund mit der Bauform an den Nutzer.
- **Nicht aufgenommen: Rumpfstand Epoche 2 gegen 4** (Vorschlag des Koordinators vom selben Tag, auf Nachfrage
  des Nutzers zurueckgezogen): der Faktor haette den Verfall des Werts vermessen, nicht behoben; im besten Fall
  die Groessenordnung von g2-b30 (+1,31 mit zwei Netzen). Der Rumpfstand bleibt eine Festlegung (par.8 Nr. 2).
- **Fest in allen acht Laeufen (kein Faktor):** Rundenbloecke in der Form g2-b87 (A1 als Lehrer, dann Stufe 1 und
  Stufe 2, b = 30, mu 0; `tools/chains/entity_g2_b87.ps1`), Eingangsskalierung (Fenster par.8), Fenster nach Fenster par.13 (drei Erzeuger, alle voll
  gesucht), Record-Felder (Fenster par.6, Fenster par.7).
- **Rumpfstand (ENTSCHIEDEN 2026-12-11, par.8 Nr. 2):** Epoche 2, festgelegt ohne Blick auf die `epoch_history`, wie bei
  g2-b28 und g2-b87 (`PREREG_entity_round_result_heads.md` par.12, "Festgelegt bleibt Epoche 2"). Bei 52.000
  Partien heisst Epoche 2 die doppelte Zahl an Updates; das gehoert zur Definition von Faktor A.
- **Arena je Lauf:** Seite A = der Erzeuger g2-b87 (Trainings-Seed N gegen g2-b87sN, VORSCHLAG wie Fenster par.11 E), Seite B = Kandidat, 200 Paare fester
  Laenge @400 je Arena-Seed, zwei Arena-Seeds, Blockgroesse 5, nativ, 14 Threads; gepoolt 80 Bloecke, Margin B
  minus A. Beide Seiten mit derselben Spec OHNE `leaf_value_round_scale` und mit zwei Paessen (Bestand der
  Linie): die Faktoren des Erzeugers sind auf g2-b87 gefittet und duerfen nach Fenster par.9 nicht auf ein anderes Netz
  uebernommen werden. Die Referenz ist damit das Netz g2-b87, nicht die Identitaet des Erzeugers. Traegt in Plan
  S der Einpass, entscheidet der Nutzer vor dem ersten Lauf von Plan T, ob beide Seiten mit Einpass spielen.
- **Fallzahl (HERLEITUNG, Varianz je Training 0,41 + 0,36 wie par.7):** Haupteffekt aus 8 gegen 8 Trainings,
  SE 0,44, sichtbar ab rund 0,9 Punkten. Jede Zelle steht zweimal: die Seed-Streuung wird IM Plan geschaetzt
  (acht Freiheitsgrade) statt aus `PREREG_arena_seed_variance.md` uebernommen.

## par.4 Zurueckgezogen: Faktor D "saubere Partien" und Vortest V0 (g2-b88, g2-b89)

- **Verlauf am 2026-12-10:** der erste Entwurf fuehrte "saubere Partien im Fenster" als Wert-Kopf-Faktor D von
  Plan T, mit einem Vortest V0 (Block-Nachtraining wie g2-b28 auf `g2-b25sN_p_ep2`, g2-Fenster plus 375 bzw. 750
  Partien von g2-b28sN in Arena-Form, Lesung des Achsenabschnitts auf 750 zurueckgehaltenen Partien). V0 wurde
  registriert (Nutzer: *"v0 kannst registrieren"*) als g2-b88 (375) und g2-b89 (750), je Seeds 1 und 2.
- **ZURUECKGEZOGEN am selben Tag, vor Bau und Lauf (Nutzer: *"Ja, umbauen"*).** Grund: die Ursache des Versatzes
  ist gemessen und ist nicht das Rauschen (`PREREG_entity_leaf_value_calibration.md` par.8.2, g2-b28s1, acht
  Klassen je 300 Partien, Einheit Stellung; vom Koordinator dieses Absatzes an der Tabelle nachgelesen). Mit
  Einpass-Blattwert allein faellt der Achsenabschnitt in R2 bis R4 von -0,063 / -0,096 / -0,084 auf -0,018 /
  -0,021 / -0,022, jedes Intervall schliesst den Vergleichswert aus; Gumbel-Stichprobe, Auswahlregel,
  Rueckgabe-Streuung, Startslot, Spiegel und Sparsuche bleiben einzeln auf dem Arena-Form-Wert. Es bleibt ein
  Rest von rund -0,02 mit offener Herkunft.
- **Kennungen:** g2-b88 und g2-b89 bleiben vergeben und unbenutzt; naechste freie g2-b91 (g2-b90 = gestauchte Erzeuger, par.8), Arena-Tag t20 (t19 vergeben an die Abnahme-Arena g2-b16, STATUS).
- **Wohin die Frage gewandert ist:** Faktor B von Plan S (par.5).

## par.5 Plan S: Lese- und Suchknoepfe auf dem Erzeuger g2-b87 (2^(4-1), Generator D = ABC)

| Faktor | Stufe aus | Stufe an | Stand des Baus |
| --- | --- | --- | --- |
| A Blattwert M4 (Wert-Kopf) | E[u] (`_leafeu`, Bestand) | P(Sieg) (`_leafp`) | gebaut: Export-Schalter `--margin-leaf-mode p\|eu` (`export_onnx.py:19-23`, nur Auslesung, Gewichte gleich); je Seite eigenes ONNX, keine Engine-Aenderung; `_leafp` fuer g2-b87s1/s2 noch zu exportieren |
| B Einpass (Wert-Kopf) | zwei Vorwaertspaesse je Blatt (Bestand aller Entity-Arenen) | `single_pass_other_val` 1 | gebaut, Spec-Feld je Seite (`engine/src/net_mcts.rs:1374-1377`, gelesen in `:2310`, am 2026-12-10 per grep bestaetigt); keine Engine-Aenderung |
| C Tree Reuse (Ast U) | aus | an | gebaut, Smoke auf dem heutigen Suchpfad offen (Fenster par.3) |
| D Huellenprofil | Profil v23 | je Traeger neu berechnet | Werkzeug ggf. nachzubauen (`tools/chains/entity_path_to_2000_report.md` Abschnitt 5a, nur dort gelesen) |

| Lauf | A Blattwert | B Einpass | C Reuse | D Profil |
| --- | --- | --- | --- | --- |
| S1 | aus | aus | aus | alt |
| S2 | an | aus | aus | neu |
| S3 | aus | an | aus | neu |
| S4 | an | an | aus | alt |
| S5 | aus | aus | an | neu |
| S6 | an | aus | an | alt |
| S7 | aus | an | an | alt |
| S8 | an | an | an | neu |

- **Faktor B ersetzt "Versatz je Runde"** aus dem ersten Entwurf (Spec-Feld nicht gebaut) und nimmt den in Fenster par.10
  vorgemerkten Arm "Einpass gegen zwei Paesse" auf, vorgezogen auf g2-b87. Die Korrekturen B / B' aus Fenster par.10
  kaemen nur noch fuer den Rest von rund -0,02 in Frage und stehen in keinem Plan.
- **Faktor B, Budget:** beide Seiten mit gleichem Sims-Profil (Basis @400; in R1 bis R4 ersetzt die Spec das per
  Knotenart, `node_kind_net_sims` main 565 / rotation 64 / moon_order 96 / stack_sub 200 / slot_only 400, Runde 5
  `r5_net_sims` 400, `models/g2-b87s1.spec.json`). Einpass halbiert die Vorwaertspaesse je
  Blatt; die Laufzeit je Partie wird je Lauf berichtet, ein Lauf mit gleichem Zeitbudget ist nicht geplant. Fuer
  das Entity-Netz gibt es bisher keine Arena dazu; die Tessa-Linie fand Einpass gleich stark und 39,4 Prozent
  billiger (`PREREG_evaluator_pretests.md` par.8d, ueber die Kalibrierungs-Prereg gelesen).
- **Faktor A ist M4, nicht mehr die Stauchung (Nutzer 2026-12-11: *"nimm M4 als faktor A"*).** Grund: die
  Fit-Partien (par.9 Schritt 1) zeigen an g2-b87 Faktoren nahe 1 in R2 bis R5 ohne Fehlergewinn auf der
  Pruefhaelfte; die Stauchung haette kaum Hebel (Nutzer: *"stauchung bringt jetzt nicht wirklich viel
  mehrwert"*). M4 kommt aus `PREREG_entity_search_knobs.md` (Abschnitt "Offener Punkt M4", dort geparkt, nicht
  registriert; diese Registrierung ersetzt das Parken): spielt die Suche auf P(Sieg) oder auf den Nutzen des
  Abstands? Am Entity-Netz nie gemessen. Vor der Erzeugung, weil der ganze g3-Korpus die gewaehlte Lesart traegt.
  Verwandt: Ast S (Punkte-Utility, par.4c dort, Vorgeschichte negativ). Folge, falls M4 gewinnt (HERLEITUNG):
  der Suchwert im Ziel (`root_q`, lambda 0,3) misst dann P(Sieg) statt E[u]; Mitlese-Punkt aller Wert-Lesungen
  von g3 (par.9, Schluss). Ungeprueft: ob der Margin-Kopf Gleichstaende ueber den effektiven Abstand
  (Startspielerstein) aufloest; sonst waere P(Sieg) mit Einpass (`1 - P`) nicht exakt spiegelbildlich.
- **Faktor B, Verwendung der Ersparnis (Nutzer 2026-12-11: *"notier das fuer den einpass dass wir es direkt in
  die sims stecken koennen. mehr sims wird ziemlich sicher in staerkeres spiel resultieren"*):** traegt Einpass
  (oder verliert er nicht), geht die gesparte Zeit (rund 37 Prozent je Partie, par.9) in die Sims, und zwar nur
  in `main` (Nutzer 2026-12-11: *"eigentlich brauchst nur main skalieren"*; die Nebenknoten von 400 auf 64 bis
  200 zu kuerzen kostete nichts, 114:116, `PREREG_entity_search_knobs.md` par.10.20). Gleiche Wanduhr hiesse
  etwa main 900 statt 565 (HERLEITUNG: main traegt rund 90 Prozent der Sims in R1 bis R4, ebd.; die Ersparnis
  ist je Partie gemessen, nicht je Knotenart). Belege zur Erwartung: @100 gegen @400 verlor bei Tessa -11,96 Punkte je
  Partie (Fenster par.11 D); "mehr Tiefe am Hauptentscheid brachte bei g1 nichts" steht dagegen als Folgerung in
  `PREREG_adaptive_sims.md` par.2 (aus Arm R2, dort nur 565 gegen 400). Nicht in Plan S; die Verteilung der Sims
  je Entscheid ist die Frage von `PREREG_adaptive_sims.md` (Budget je Partie, Verteilung nach der Abweichung
  zwischen Suche und Netz; nicht gebaut).
- **Vermengung:** AB mit CD, AC mit BD, AD mit BC. Die zwei erwarteten Wechselwirkungen haben je einen
  unplausiblen Partner: Blattwert mal Einpass (beide aendern denselben Blattwert) liegt auf Reuse mal Profil;
  Blattwert mal Huelle (das Huellen-Potential wird auf den Blattwert addiert,
  `PREREG_entity_value_metric_validation.md` par.8.6, Vorbehalt a; auf der P(Sieg)-Skala wirkt dieselbe
  Verschiebung anders, HERLEITUNG) liegt auf Einpass mal Reuse. Dass die Partner
  klein sind, ist ANNAHME.
- **Netz und Seiten:** g2-b87, Seeds 1 und 2; Seite A die gestauchte Erzeuger-Spec ohne die Knoepfe
  (Blattwert E[u], zwei Paesse, Reuse aus, Profil v23), Seite B die Spec des Laufs; 200 Paare je Seed, Blockgroesse 5, gepoolt 80
  Bloecke. S1 traegt auf beiden Seiten dieselbe Spec; sein Effekt ist per Aufbau 0 und wird nicht gespielt, Plan
  S kostet also sieben Arenen je Seed.
- **Laufnamen S1 bis S8** sind Platzhalter; Spec-Kennungen und Arena-Tags werden beim Bau vergeben und vorher
  gegriffen (naechste freie g2-b91 (g2-b90 = gestauchte Erzeuger, par.8), Arena-Tag t20; t19 ist vergeben).
- **Wozu vor der Erzeugung:** jede Lesart, die der Erzeuger spielt, praegt den ganzen g3-Korpus (Policy-Ziele
  und Suchwert im Ziel). Die Erzeugung laeuft mit Einpass (`PREREG_entity_leaf_value_calibration.md` par.8.2,
  "Einordnung": Erzeugungs-Rezept). Verliert Faktor A oder B (Haupteffekt z <= -2), geht der Befund an den
  Nutzer, bevor die Erzeugung startet.
- **Stauchung des Erzeugers (Fenster par.9):** an g2-b87 Faktoren nahe 1 (par.9); BEIBEHALTEN (par.8 Nr. 7,
  Nutzer 2026-12-11), beide Seiten jeder Plan-S-Arena tragen sie.

## par.6 Leseregeln (vor jedem Lauf)

- **Messgroesse je Lauf:** gepoolte Margin Seite B minus Seite A, Punkte je Partie, 80 Bloecke, Fehler auf
  Block-Ebene. Ausnahme Faktor A von Plan S (M4): Sieganteil von Seite B je Block, Margin nur berichtet (par.8,
  Nr. 8).
- **Haupteffekt:** Mittel der vier Laeufe mit Stufe "an" minus Mittel der vier mit "aus". TRAEGT bei z >= 2,
  VERLIERT bei z <= -2, sonst kein Effekt nachgewiesen (kein Gleichheitsbeleg). Ausnahme Faktor D von Plan T:
  umgekehrte Beweislast (par.3).
- **Fehler in Plan T:** SE aus den Block-SE der acht Arenen PLUS der Seed-Streuung zwischen den zwei Laeufen
  jeder Zelle (acht Freiheitsgrade); daneben berichtet mit tau^2 0,34 aus `PREREG_arena_seed_variance.md`. Zweifach-
  Wechselwirkungen nur in den vermengten Paaren (par.3).
- **Fehler in Plan S:** SE aus den Block-SE (selbes Netz je Seed); Wechselwirkungen nur in den vermengten Paaren
  (par.5).
- **Pflicht je Lauf:** Lesung je Runde und die sechs Standard-Kennzahlen je Seite; in Plan S dazu die Laufzeit
  je Partie und Seite.
- **Wert-Lesepunkte je Lauf von Plan T (Bericht ohne Verdikt):** Epoche des Brier-Minimums des Hauptkopfs und
  Abstand Train zu Val (Richtungsregel 3b aus `PREREG_entity_g2_dose_curve.md`: mit Faktor A muss das Minimum
  spaeter kommen, sonst fehlt nicht Menge); Steigung und Brier der Bloecke je Runde; Achsenabschnitt je Runde
  auf eigenen Partien mit zwei Paessen und mit Einpass; Margin der Runden 2 bis 4 gegen den Erzeuger.
- **Abschluss:** die beste Zelle von Plan T mit der besten Spec aus Plan S (Stauchung auf diesem Netz neu
  gefittet, falls par.8 Nr. 7 sie beibehaelt), gegen `tessa_live`, feste Laenge, 200 Paare je Seed (`PREREG_entity_search_generations.md` par.7).

## par.7 Fallzahl und Kosten (HERLEITUNG)

- **Fallzahl** (aus dem Lagebericht Abschnitt 6, dort hergeleitet; Block-SD 5,7, Seed-Anteil tau^2 0,36): Plan T
  mit 80 Bloecken je Lauf SE 0,62 je Haupteffekt, sichtbar ab rund 1,2 Punkten; Plan S (selbes Netz) SE 0,45,
  sichtbar ab rund 0,9 Punkten. Die belegten Hebel der Linie liegen bei 1,3 bis 1,6 Punkten.
- **Kosten je Lauf von Plan T, Fenster 26.000** (Summe gemessener Stuecke): Training 8 Epochen 2.608 bis 4.070 s;
  A1 rund 570 s; Stufe 1 der Blockform 2.683 s und Stufe 2 3.833 bis 3.905 s (GEBREMST, 6 Threads;
  `PREREG_entity_round_result_heads.md` par.11, "OFFLINE-ERGEBNIS"); zwei Arenen zu je 2.270 bis 2.330 s. Zusammen
  rund 4,0 bis 4,4 Stunden. Bei 52.000 Partien verdoppeln sich Training und Blockkette etwa (Annahme: linear in
  den Zeilen), rund 7 Stunden. Acht plus acht Trainings: rund 86 bis 96 Stunden, obere Schaetzung
  (das Doppelte der Fassung mit acht Trainings).
- **Plan S:** 14 Arenen zu 2.270 bis 2.330 s, rund 9 Stunden (Laeufe mit Einpass kuerzer, nicht gemessen); dazu
  die Fit-Partien: je Seed und Pass-Einstellung 300 Partien genuegen fuer den Achsenabschnitt (par.8.2 dort,
  4,1 bis 4,7 s je Partie mit zwei Paessen, 3,00 s mit Einpass GEBREMST, 10 Threads); ob 300 auch fuer die
  Steigung je Runde reichen, ist offen (der Fit an g2-b28 stand auf 1.500 Partien, par.6.6 dort).
- **Erzeugung:** 52.000 Partien rund 48 Stunden auf einer Maschine bei 3,31 s je Partie (Lagebericht, aus
  `docs/measured_runtimes.md:95`).
- **Caches:** vier (26.000 und 52.000, je mit und ohne Chip-Werte; der Knopf aendert die Eingangsbreite und
  gehoert in den Cache-Schluessel), je Neubau 7.061 s einkernig (`tools/chains/entity_g2_b07_report.md`, im
  Lagebericht gelesen); nur, wenn das Cache-Feld von Faktor C in jedem Cache steht, sonst acht.

## par.8 Offene Nutzer-Entscheide zu diesem Plan

1. (entschieden, siehe unten: Fenster par.3 und par.5 fuer die Faktoren dieses Plans aufgehoben.)
2. (entschieden, siehe unten: Rumpfstand Epoche 2 ohne Blick.)
3. (entschieden, siehe unten: Kennungen g2-b90s1 / g2-b90s2, Warmstart von g2-b87sN.)
4. (entschieden, siehe unten: Fit-Basis der Erzeuger-Stauchung.)
5. (entschieden, siehe unten: eigener g3-Val-Satz.)
6. (entschieden, siehe unten: mu 0,3.)
7. (entschieden, siehe unten: Stauchung des Erzeugers bleibt.)
8. (entschieden, siehe unten: Faktor A wird auf die Siegquote entschieden.)

ENTSCHIEDEN am 2026-12-11:
- **Nr. 5, Val-Satz fuer den Fruehstopp der Bloecke: EIGENER g3-VAL-SATZ** (Nutzer: *"Nr. 5 eigener g3-Val-Satz"*).
  Ganze Dateien aus der g3-Erzeugung zurueckgehalten, je Erzeuger; Groesse offen (Fenster par.13.3 Nr. 2). Der
  Tessa-Val-Satz wird fuer den Vergleich zu g2 mitberichtet, entscheidet aber nicht.
- **Nr. 6, Mischgewicht von Faktor C: mu 0,3** (Nutzer: *"Nr. 6 mu 0,3"*), Form-Ziel = 0,3 Form(echtes Ende) + 0,7
  Form(Glocke aus der Suche). Angelehnt an lambda 0,3 des Seiten-Ziels (`PREREG_entity_g2_lambda_sweep.md`:
  Beimischung der Suche noetig); fuer das Form-Ziel selbst NICHT gemessen, deshalb VORLAEUFIG. Wiedervorlage,
  sobald g3-Records mit `root_margin_mean` / `root_margin_sq_mean` vorliegen (vorher nicht messbar: der Erzeuger
  ist noch nicht mit `--margin-moments` exportiert, Fenster par.13.4).
- **Nr. 1, Aufhebung: AUFGEHOBEN** (Nutzer: *"aufheben"*). Fuer die Faktoren von Plan T und Plan S gelten
  "eigener Arm je Ast" (Fenster par.3) und der Ausschluss eines faktoriellen Sweeps (Fenster par.5, erster Absatz)
  nicht mehr. Das volle 2x2 Ast W mal Ast U (Fenster par.5 Nr. 4) bleibt gueltig und ausserhalb der Plaene.
- **Nr. 2, Rumpfstand: EPOCHE 2 ohne Blick fuer alle 16 Trainings von Plan T** (Nutzer: *"anders geht es eh nicht
  beim faktoriellen plan. sonst brauchst immer einen eigenen vorreservierten faktor "epoche""*). Gleiche Epoche heisst
  gleiche Wiederholung je Partie; Faktor A misst damit doppelt so viele verschiedene Partien bei gleicher
  Wiederholung, nicht mehr Daten bei gleicher Rechenzeit (52.000 Partien: doppelte Zahl an Updates).
- **Nr. 3, Kennungen und Warmstart** (Nutzer: *"Ja, g2-b90s1/s2"*, auf den Vorschlag des Koordinators): die
  gestauchten Erzeuger heissen **g2-b90s1 / g2-b90s2** = Netz `alphazero_g2-b87sN` plus Spec `models/g2-b90sN.spec.json`
  (Spec von g2-b87sN plus `leaf_value_round_scale` mit den Zwei-Pass-Faktoren aus par.9, auf vier Stellen: s1
  0,4141 / 0,9655 / 1,0446 / 1,0483 / 1,0116, s2 0,6954 / 1,0063 / 1,0979 / 1,1142 / 1,0285; gebaut 2026-12-11).
  Einpass steht NICHT in der Spec, sondern kommt wie bisher aus dem Rezept bzw. ist in Plan S Faktor B. Unter g2-b90
  laufen Plan S (beide Seiten), die Erzeugung und die Dateinamen der g3-Partien. Warmstart: Trainings-Seed N von den
  Gewichten g2-b87sN (dieselben Gewichte wie g2-b90sN). Ungeprueft: dass die Engine die zwei Specs ohne Fehler laedt
  (zeigt der erste Lauf, Spec-Leser `net_mcts.rs` um `:2310`).
- **Nr. 7, Stauchung des Erzeugers: BEIBEHALTEN** (Nutzer: *"beibehalten."*), wie Fenster par.9 entschieden, mit
  den Zwei-Pass-Faktoren aus par.9 (s1 0,414 / 0,966 / 1,045 / 1,048 / 1,012, s2 0,695 / 1,006 / 1,098 / 1,114 /
  1,028, R1 bis R5), obwohl sie in R2 bis R5 nahe 1 liegen und R1 instabil ist. Folge (Vorschlag des
  Koordinators, BESTAETIGT vom Nutzer 2026-12-11: *"passt so, gestaucht lassen"*): Plan S misst die Knoepfe in der Einstellung, in der der Erzeuger spielt;
  beide Seiten jeder Plan-S-Arena tragen deshalb die Stauchung, und vor Plan S werden die zwei gestauchten Specs
  gebaut (Kennungen par.8 Nr. 3).
- **Nr. 8, Entscheidungsgroesse fuer Faktor A (M4): SIEGQUOTE, Margin als Nebenkennzahl** (Nutzer: *"siegquote
  mit margin als nebenkennzahl"*). Gelesen wird der Sieganteil von Seite B je Block (5 Paare = 10 Partien),
  Haupteffekt wie par.6 (Mittel der vier Laeufe "an" minus der vier "aus", Fehler auf Block-Ebene), TRAEGT ab
  z >= 2, VERLIERT ab z <= -2. Die Margin wird fuer Faktor A berichtet, entscheidet aber nicht. Fuer B, C, D
  bleibt die Margin die Entscheidungsgroesse.

ENTSCHIEDEN am 2026-12-10 (Nutzer: *"Ja, umbauen"*): V0 zurueckgezogen, Faktor D gestrichen, Einpass als Faktor
B von Plan S, Plan T zuerst als 2^2 mit zwei Trainings-Seeds, nach der Praezisierung des Budgets als 2^(4-1)
mit Chip-Gedaechtnis und Weight Decay (par.3). Stufe von Faktor E (Nutzer auf den Vorschlag des Koordinators:
*"1e-4 passt"*): 1e-4 entkoppelt (AdamW) auf dem ganzen Netz, nur im Rumpf-Training, ohne Vortest; der Wert ist
ueblich und hier NICHT gemessen. Faktor D (Chip-Gedaechtnis) mit umgekehrter Beweislast, Standard ab g4,
sofern der Haupteffekt nicht verliert (par.3).

**Fit-Basis der Erzeuger-Stauchung, REGEL (Nutzer 2026-12-10 auf den Vorschlag des Koordinators: *"Ja,
eintragen"*; festgelegt VOR den Fit-Partien):** je Erzeuger (g2-b87s1, g2-b87s2) werden beide Fits gerechnet, auf
Zwei-Pass-Partien (Arena-Form, Fenster par.9) und auf Einpass-Partien. Ueberlappen die Intervalle der Faktoren in jeder
Runde, gilt Fenster par.9 wie registriert (Zwei-Pass-Fit). Liegen sie in mindestens einer Runde getrennt, bekommt der
Erzeuger den Einpass-Fit, weil die Erzeugung mit Einpass spielt (`PREREG_entity_leaf_value_calibration.md`
par.8.2). Die Regel wird je Erzeuger angewendet; faellt sie fuer die zwei Seeds verschieden aus, geht das an den
Nutzer. Stand des Wissens beim Festlegen: gemessen ist nur, dass der ACHSENABSCHNITT mit Einpass anders liegt
(ebd.); ob die Steigung sich unterscheidet, ist ungemessen (vom Koordinator dort nicht gelesen). Intervall =
das Bootstrap-Intervall des Fit-Werkzeugs (95 Prozent, Partie als Block; welches Werkzeug das fuer die Steigung
liefert, ist vor dem Lauf zu pruefen). Ausgenommen bleibt die Gruppe der Verlustgewichte (`train.py:3273`, Bestand). Mitentschieden als Teil des Umbaus (im Vorschlag genannt):
Plan S laeuft auf g2-b87 vor der Erzeugung, die Arenen von Plan T laufen ungestaucht.

## par.9 Reihenfolge (PLAN; ab Nr. 2 ersetzt durch den Fahrplan par.10)

1. Fit-Partien von g2-b87, Seeds 1 und 2, in Arena-Einstellung mit zwei Paessen und mit Einpass; daraus
   Stauchung je Runde fuer beide Einstellungen und der Achsenabschnitt je Runde (der Versatz ist an g2-b87 noch
   nicht gemessen). Danach die Fit-Regel aus par.8 anwenden.
   GELAUFEN 2026-12-10 23:10 bis 2026-12-11 00:30 (Nutzer: *"Ja, 300 Partien"*): Rezept `models/entity_g2_b87_fit.recipe.json`, Kette
   `tools/chains/entity_g2_b87_fit.ps1`, vier Klassen nacheinander (s1-2pass, s1-1pass, s2-2pass, s2-1pass) zu je
   300 Partien, Arena-Form, Seeds 20282000 + 100 je Klasse, Dateien `data/selfplay_g2-b87sN-fit{2,1}pass_*`.
   Auswertung danach: Dump je Klasse (`tools/checkpoint_val_eval.py --dump-predictions`), Steigung und
   Achsenabschnitt je Runde mit Partie-Bootstrap (`tools/probes/value_offset_game_bootstrap.py`, liefert das
   95-%-Intervall der Steigung, Block = Partie), Faktoren mit `tools/probes/leaf_value_round_scale_fit.py`
   (Faktor = OLS-Steigung auf Haelfte A, gleiche Groesse wie die Steigung des Bootstraps). Ob 300 Partien die
   Steigung je Runde trennscharf genug machen, zeigt erst das Intervall.
   **ERGEBNIS 2026-12-11 (Fit-Regel aus par.8 angewendet).** Kette `tools/chains/entity_g2_b87_fit_readout.ps1`;
   Artefakte `evaluations/artifacts/value_offset_g2-b87_fit.json` (Bootstrap), `leaf_value_round_scale_fit_g2-b87_fit.json`
   (Faktoren), `leaf_value_round_scale_dump_eval_g2-b87sN_fit{2,1}pass.json` (Dumps, Brier je Runde). Grundmenge je
   Klasse: alle Stellungen der 300 Partien (60.745 / 62.254 / 61.173 / 61.783 Zeilen fuer s1-2pass / s1-1pass /
   s2-2pass / s2-1pass; je Runde rund 10.000 bis 13.800), Sicht der Seite am Zug; x = Blattwert der Suche minus 0,5
   (Rundenblock in R1-R4), y = u(M*); Intervalle 95 Prozent, Block = Partie, 1.000 Ziehungen. Alignment je Klasse
   ohne Abweichung (0 Runden-, 0 Ausgangs-Fehlzeilen).

   | Runde | Steigung s1 2 Paesse / Einpass | Steigung s2 2 Paesse / Einpass | Achsenabschnitt s1 2P / 1P | Achsenabschnitt s2 2P / 1P |
   |---|---|---|---|---|
   | R1 | 0,67 [0,26; 1,05] / 0,63 [0,27; 0,99] | 0,63 [0,26; 1,02] / 0,87 [0,47; 1,22] | -0,024 / -0,007 (mit 0) | -0,016 / +0,003 (mit 0) |
   | R2 | 0,92 [0,68; 1,15] / 0,86 [0,66; 1,06] | 1,02 [0,79; 1,25] / 0,86 [0,64; 1,09] | -0,065 / -0,013 | -0,070 / -0,010 |
   | R3 | 0,97 [0,83; 1,12] / 0,91 [0,76; 1,05] | 1,06 [0,91; 1,19] / 0,88 [0,73; 1,03] | -0,090 / -0,018 | -0,097 / -0,023 |
   | R4 | 1,03 [0,93; 1,12] / 1,02 [0,94; 1,10] | 1,07 [0,97; 1,15] / 1,01 [0,92; 1,11] | -0,083 / -0,017 | -0,086 / -0,024 |
   | R5 | 1,02 [0,98; 1,06] / 1,01 [0,97; 1,04] | 1,01 [0,97; 1,04] / 1,02 [0,99; 1,05] | -0,053 / -0,016 | -0,046 / -0,017 |

   - **Fit-Regel: in BEIDEN Seeds gilt der Zwei-Pass-Fit (Fenster par.9 wie registriert).** Die Steigungs-Intervalle der
     zwei Pass-Einstellungen ueberlappen in jeder Runde und in beiden Seeds; die Regel faellt fuer die Seeds gleich
     aus, kein Fall fuer den Nutzer. Faktoren (OLS auf Haelfte A, Zwei-Pass): s1 0,414 / 0,966 / 1,045 / 1,048 /
     1,012, s2 0,695 / 1,006 / 1,098 / 1,114 / 1,028 (R1 bis R5).
   - **Lesart der Faktoren (Befund mit Herleitung, kein Verdikt einer Leseregel):** in R2 bis R5 liegen die Faktoren
     bei 1 (alle Steigungs-Intervalle enthalten 1), und auf der Pruefhaelfte B senkt die Stauchung den
     quadratischen Fehler nicht (R3 s1 0,1494 -> 0,1506, R4 s2 0,1166 -> 0,1187; Einheit Nutzen-Quadrat je Zeile).
     R1 ist instabil: der Faktor aus Haelfte A (s1 0,41) passt nicht zu Haelfte B (Steigung dort 0,94, nachher
     2,27). An g2-b87 gibt es demnach kaum eine Steigung zu korrigieren; die Fehlkalibrierung sitzt im
     ACHSENABSCHNITT, und der faellt mit Einpass in R2 bis R5 von -0,05 bis -0,10 auf -0,010 bis -0,024 (Intervalle
     ohne 0), wie an g2-b28s1 (`PREREG_entity_leaf_value_calibration.md` par.8.2). Folge fuer Plan S (HERLEITUNG):
     Faktor A (Stauchung) hat an diesem Netz wenig Hebel; ob die Stauchung mit diesen Faktoren ueberhaupt gespielt
     wird, entscheidet weiter Plan S. Der Rest-Versatz mit Einpass erfuellt die erste Bedingung des bedingten
     Kandidaten in Fenster par.14 (Seite B).
   - **Mitgelesen (Fenster par.9):** Brier je Runde gegen den Ausgang, Brier der Konstanten 0,250 in allen Runden,
     erklaerter Anteil 1 - Brier / Brier_const: s1-2pass 0,008 / 0,078 / 0,141 / 0,268 / 0,557, s1-1pass 0,001 /
     0,077 / 0,154 / 0,308 / 0,572, s2-2pass 0,006 / 0,090 / 0,183 / 0,312 / 0,584, s2-1pass 0,025 / 0,072 / 0,131 /
     0,285 / 0,595 (R1 bis R5).
   - **Laufzeit (Manifeste, 10 Threads, Arena-Form, Sims-Profil der Spec: Basis 400, je Knotenart wie par.5):** Zwei Paesse 5,02 / 4,73 s je Partie, Einpass 2,90 /
     3,14 s je Partie (s1 / s2); Einpass rund 37 Prozent billiger. Waehrend der Partien liefen nur Dateiarbeit und
     eine reine JSON-Rechnung (`lambda_sweep_recalc.py`, Sekunden); als moeglicherweise leicht GEBREMST markiert.
     Dumps je Klasse 140 bis 146 s (GPU), Bootstrap 72 s.
2. Smoke fuer Tree Reuse, Huellenprofil je Traeger, Export `_leafp` fuer g2-b87s1/s2 (`export_onnx.py
   --margin-leaf-mode p`); dann Plan S.
3. Einstellung und Identitaet des Erzeugers einfrieren (Fenster par.9), Pflichten aus Fenster par.6 und Fenster par.7.
4. Erzeugung: 52.000 Partien, je zur Haelfte von g2-b87s1 und g2-b87s2; das kleine Fenster (26.000) ist eine
   Teilmenge mit derselben Haelftung.
5. Plan T: 16 Trainings, Blockkette, Arenen; Lesung nach par.6.
6. Abschluss-Arena gegen `tessa_live`.

**Mitzulesen bei allen Wert-Lesepunkten von g3:** traegt die Stauchung, stammen alle g3-Partien aus gestauchter
Suche. Suchwert im Ziel (`root_q`, lambda 0,3) und Policy-Ziel sind dann anders skaliert als in g2; ein Vergleich
der g3-Briers mit g2-Zahlen ist kein Vergleich gleicher Ziele (HERLEITUNG).

## par.10 Fahrplan g3 (PLAN 2026-12-11, ersetzt die Reihenfolge von par.9 Nr. 2 bis 6)

Nutzer 2026-12-11: *"mach mir einen fahrplan den du mehr oder weniger selbststaendig abfahren kannst für g3. ich
denk die äste sind registriert, die versuchsplanung auch. jetzt liegt es an dir die reihenfolge zu optimieren"*.
Inhalte von par.3 bis par.9 bleiben unveraendert; geaendert sind nur Reihenfolge, Maschinenzuordnung und die Halte.
Alle Dauern sind HERLEITUNG aus den Messungen in par.7, par.9 und Fenster par.13.4 (Hauptmaschine); die zweite
Maschine ist fuer g3 ungemessen.

### par.10.1 Was die Reihenfolge bestimmt (je mit Pruefstelle)

1. **Plan S legt die Lesart des g3-Erzeugers NICHT mehr fest** (Variante a, par.10.2 E3): die Haelfte g2-b87s2
   wird auf der zweiten Maschine schon mit der Bestands-Lesart erzeugt (E2), g2-b87s1 folgt in derselben Einstellung.
   Damit blockiert Plan S die Erzeugung nicht; er muss nur vor der ersten Plan-T-Arena fertig sein (E5) und speist
   Abschluss-Arena und g4-Erzeuger. Das weicht von par.5 ("Wozu vor der Erzeugung") und par.9 Nr. 2 bis 4 ab.
2. **Plan S braucht keinen Wheel-Bau:** `tree_reuse`, `envelope_profile` und `single_pass_other_val` sind
   Spec-Felder je Seite (`engine/src/net_mcts.rs:2335`, `:2357`, `:1374-1377`), M4 ist ein Export-Schalter
   (`export_onnx.py:19-23`); S2 ist mit dem Merge `e1008d37` im installierten Wheel (Spec-Feld `tiling_search_sims`,
   `PREREG_entity_net_tiling.md` par.4i-e). Das Wheel bleibt bis zum Ende der Erzeugung auf BEIDEN Maschinen
   unveraendert (Reproduktion drueben). Danach EIN Wheel-Bau mit allen bis dahin geschriebenen Engine-Aesten
   (par.10.7), Pflicht: Anker-Invarianz (`/mosaic-anchor-invariance`) UND Zugvergleich der Entity-Linie (die
   Referenzproben der g3-Klassen auf dem neuen Wheel bytegleich, `tools/probes/generator_repro_probe.py`, alle neuen
   Knoepfe aus). Beides gruen: alle folgenden Arenen (Plan S, Plan T, Aeste) laufen auf dem neuen Wheel. Rot: Halt.
3. **Teilmenge 26.000 zuerst:** jede Klasse erzeugt zuerst ihre erste Haelfte (Chunk-Seeds ab Basis), die zweite
   Haelfte wird per Chunk-Seed fortgesetzt (`--games` Rest, `--seed` Basis plus fertige Chunks). Die Teilmenge ist
   damit "erste Haelfte jeder Klasse", per Seed definiert und VOR der Erzeugung festgelegt, nicht per Auswahl.
   Folge: die vier Zellen mit 26.000 Partien (8 Trainings) laufen auf der GPU, waehrend die zweite Haelfte erzeugt
   wird.
4. **GPU und EIN CPU-Auftrag parallel** (`CLAUDE.md`, "Messungen laufen EXKLUSIV", Praezisierung 2026-08-31):
   Training, Bloecke und Dumps auf der GPU; Erzeugung, Arena oder Cache-Bau auf der CPU. Plan T laeuft als
   Pipeline: die GPU trainiert Zelle k+1, die CPU spielt die Arenen von Zelle k.
5. **Nach der Erzeugung ist die GPU der Engpass** (HERLEITUNG aus par.7: 16 Trainings rund 55 bis 75 GPU-Stunden, je nach E1,
   gegen rund 20 Stunden Arenen). Jede Ersparnis am Training verkuerzt den kritischen Pfad direkt (E1).

### par.10.2 Vorab-Entscheide des Nutzers (ohne sie haelt der Fahrplan an der genannten Stelle)

| Nr. | Frage | Vorschlag des Koordinators | haelt an |
| --- | --- | --- | --- |
| E1 | Epochenzahl der Plan-T-Trainings | ENTSCHIEDEN 2026-12-11 wie vorgeschlagen (Nutzer: *"trag es ein wie vorgeschlagen. gestartet wird erst auf mein wort"*): 4 statt 8, `lr_t_max` 12 wie bisher (Rezept `models/entity_g2_b25.recipe.json`): Epoche 2 bleibt bitgleich, nur die Lesepunkte "Epoche des Brier-Minimums" und "Luecke Val minus Train" (par.6) enden bei Epoche 4. Ersparnis rund 9 bis 13 GPU-Stunden (HERLEITUNG aus 2.608-4.070 s je 8 Epochen bei 26.000, doppelt bei 52.000) | Phase 4 |
| E2 | Zweitmaschine | ENTSCHIEDEN 2026-12-11 (Nutzer: *"ok. aber denk halt dran dass s2 spiele bereits erzeugt werden auf der zweitmaschine"*): die Haelfte g2-b87s2 laeuft drueben bereits mit der Bestands-Lesart (Rezept `s2-*`, `_moments_leafeu`, Spec g2-b90s2, Einpass) und wird nicht unterbrochen; danach g1-b58 und Tessa, danach die Haelfte der Plan-T-Arenen. Folge fuer E3 und par.10.1 Nr. 1: Plan S kann die Lesart der s2-Haelfte nicht mehr aendern (offen, E3) | Phase 0.5 |
| E3 | Uebernahme von Plan S in den Erzeuger | ENTSCHIEDEN 2026-12-11, Variante a (Nutzer: *"Ja, Variante a"*): g2-b87s1 wird in derselben Einstellung erzeugt wie die laufende s2-Haelfte (`_moments_leafeu`, Spec g2-b90sN, Einpass, ohne Reuse, Profil v23); der Erzeuger ist damit eingefroren. Was in Plan S TRAEGT, geht in die Spec der Abschluss-Arena (par.6) und in den Erzeuger von g4. VERLIERT Faktor B (Einpass), sind beide Haelften schon damit erzeugt: Befund an den Nutzer, am g3-Korpus nichts mehr zu aendern | - |
| E4 | Val-Satz (Fenster par.13.3 Nr. 2) | ENTSCHIEDEN 2026-12-11 wie vorgeschlagen (Nutzer: *"trag es ein wie vorgeschlagen. gestartet wird erst auf mein wort"*): 50 Dateien je Erzeuger-Seed aus der Teilmenge 26.000, per festem Seed gezogen (Seed 20261211 plus Erzeuger-Seed, Nutzer 2026-12-12: *"Ja der seed passt"*; Ziehung `tools/build_window_entity_g3.py`); Tessa-Val-Satz als externer Vergleich fuer Netze ohne Chip-Eingang | Phase 3 |
| E5 | Paesse der Plan-T-Arenen (par.3, "Arena je Lauf") | ENTSCHIEDEN 2026-12-11 wie vorgeschlagen (Nutzer: *"trag es ein wie vorgeschlagen. gestartet wird erst auf mein wort"*): Einpass auf beiden Seiten, sofern Faktor B in Plan S nicht VERLIERT: die Erzeugung spielt Einpass, und er ist rund 37 Prozent billiger (par.9) | Phase 4 |
| E6 | Anteil g1-b58 gegen den Erzeuger (Fenster par.13.3 Nr. 6) | ENTSCHIEDEN 2026-12-11 wie vorgeschlagen (Nutzer: *"trag es ein wie vorgeschlagen. gestartet wird erst auf mein wort"*): Leseregel steht; Koordinator wendet sie selbst an. Faellt die Sonde gruen aus: 2.000 der 4.000 Weg-C-Partien von g1-b58 gegen den Erzeuger, sonst alle 4.000 im Selbstspiel. Der Ausflugsteil von g1-b58 ist ohnehin Selbstspiel (`--opponent-model` schliesst Ausflug aus, `engine/src/self_play.rs:10479` laut Fenster par.13.2) | Phase 0.5 |

### par.10.3 Phasen (Fassung Variante a, 2026-12-11)

**Maschinen (Ausgleich der Erzeugung, HERLEITUNG aus 3,13 s je Partie g2-b87, 3,3 s g1-b58, 4,3 bis 5,5 s Tessa):**
Hauptmaschine g2-b87s1 20.000 plus g1-b58 8.000 (rund 25 Stunden); zweite Maschine g2-b87s2 20.000 (laeuft) plus
Tessa 4.000 (rund 17 plus 5 bis 6 Stunden, dort ungemessen). Abweichung von E2 (dort g1-b58 drueben): g1-b58 kommt
auf die Hauptmaschine, weil die zweite Maschine mit s2 schon die groessere Restlast traegt.

**Phase 0, Vorbereitung (Hauptmaschine, rund 2 Stunden, CPU-Laeufe nacheinander):**
1. Rezept `models/entity_g3_generation.recipe.json` um die Klassen g1-b58 (Ausflug 4.000, Weg C 4.000) und Tessa
   (Ausflug 4.000) ergaenzen, Seed-Bereiche vor der Vergabe greppen; Referenzproben der Tessa-Klasse fuer drueben
   und Probe-Chunks aller neuen Klassen mit Zaehlung der Pflicht-Felder (Fenster par.13.1).
2. Sonde g1-b58 gegen den Erzeuger (Fenster par.13.3 Nr. 6): erst die zwei Code-Pruefungen dort, dann 200 plus
   200 Partien, Lesung nach der registrierten Regel, Anteil nach E6.
3. Teilmenge 26.000 per Seed festlegen (par.10.1 Nr. 3) und in die Prereg schreiben, BEVOR s1 startet. Bei s2
   ist die erste Haelfte jeder Klasse ebenfalls per Chunk-Seed definiert (die Erzeugung drueben laeuft klassenweise,
   ihre Teilmenge ist darum erst mit der letzten s2-Klasse komplett).
4. Offener Rest des Skill-Schritts 1b: (b) Divergenz je Sims-Stufe aus den vorhandenen Records.
5. Commit, daily-Snapshot mit restic-Beleg. **HALT H0:** Freigabe der zweiten Maschine fuer Tessa im Anschluss an s2
   (Auftrag nachgezogen).

**Phase 1, Erzeugung (Hauptmaschine rund 25 Stunden):** Klassen je in EINEM Lauf, Reihenfolge g1-b58-excursion,
g1-b58-policy, s1-dice, s1-excursion, s1-policy. **TEILMENGE 26.000, FESTGELEGT 2026-12-11 vor dem Start:** je Klasse
die ersten games/2 Partien in Erzeugungsreihenfolge. Die Chunks laufen nacheinander, Chunk-Seed = Basis plus
Chunk-Index, und der g-Suffix der Datei zaehlt die Partien des Laufs (`self_play.py:1438`, `:1495-1505`); bei einem
Lauf in einem Stueck sind das die Dateien mit g-Suffix bis games/2. Wird eine Klasse unterbrochen und per Chunk-Seed
fortgesetzt, zaehlen die Partien beider Teile in Reihenfolge. Gilt gleich fuer die s2- und Tessa-Klassen drueben.
Ein Aufteilen der Laeufe in Haelften lohnt nicht: die Teilmenge wartet ohnehin auf die zweite Maschine (s2 ganz,
dann die erste Tessa-Haelfte; HERLEITUNG, beide Seiten rund 20 Stunden). Daneben auf der Hauptmaschine, ohne zweiten CPU-Dauerlauf:
1. Lastsonde vor allem anderen (Infrastruktur, BENANNTER Nutzniesser: Cache-Bau neben der Erzeugung, 2 x 7.061 s
   einkernig je Fenstergroesse laut par.7): eine Referenzprobe einer s1-Klasse (10 Partien) unter Cache-Bau-Last
   wiederholen und mit `tools/probes/generator_repro_probe.py` gegen die Referenz vergleichen. Identisch ->
   Cache-Bau neben der Erzeugung erlaubt (Laufzeit GEBREMST markiert); sonst warten die Caches.
   **HUELLENPROFIL je Traeger gerechnet (2026-12-11, Faktor D von Plan S):** Werkzeug
   `tools/probes/envelope_profile_fit.py`, Artefakt `evaluations/artifacts/envelope_profile_g2-b87.json`. rho = Spearman(Blattwert
   eu, Endmarge unclamped) je Runde, Grundmenge Stellungen der 300 Fit-Partien (Zwei-Pass-Klasse) je Traeger aus Sicht des
   Ziehenden, n je Runde 9.944 bis 13.159; Bootstrap 1.000 mit Partie als Block. Profil (MOSAIC_ENVELOPE_PROFILE):
   s1 1,0 / 0,70 / 0,50 / 0,28 / 0; s2 1,0 / 0,66 / 0,43 / 0,24 / 0. Bestand (v23-b01) 1,0 / 0,92 / 0,67 / 0,33 / 0 liegt in
   R2 und R3 bei beiden Seeds ausserhalb der 95-Prozent-Intervalle: der Wertkopf von g2-b87 ist in den mittleren Runden
   verlaesslicher, die Huelle braucht dort weniger Gewicht. Abweichungen von der Bestandsdefinition (andere Stellungen,
   Blockwert statt Ausgabe 1, Maske mask_vw) im Artefakt.
   **ERGEBNIS 2026-12-11 22:51: GRUEN, sogar unter staerkerer Last.** Statt eines Cache-Baus lief die volle Erzeugung
   (Klasse g1-b58-excursion, 10 Threads) als Nebenlast; Referenzprobe `s2-policy` (10 Partien, Seeds 20310000, chunk 10)
   gegen `data/probe_g3_ref/selfplay_g3ref-s2-policy_20261211_1550_g10.pkl`: REPRODUZIERT, 2.044 Schritte in 10 Partien
   Feld fuer Feld gleich (`tools/probes/generator_repro_probe.py`, Artefakt
   `evaluations/artifacts/g3_load_repro_s2-policy.json`). 12,38 s je Partie (GEBREMST, gegen rund 3 s exklusiv). Folge:
   Cache-Bau, Python-Tests und Kompilieren im Worktree duerfen neben der Erzeugung laufen; sie kosten nur Wanduhr, und
   die Laufzeit der Erzeugung ist fuer die Zeit der Nebenlast als GEBREMST zu markieren. Grenze: gemessen fuer diese
   Erzeugungsform und dieses Wheel; zwei Erzeugungen parallel bleiben ungemessen fuer die Planung (Laufzeit).
2. Plan-S-Bausteine ohne Dauerlast: Export `_leafp` fuer g2-b87s1/s2; Huellenprofil je Traeger (Werkzeug neu:
   Spearman Blattwert gegen Endmarge je Runde aus den Fit-Dumps
   `evaluations/artifacts/leaf_value_round_scale_dump_eval_g2-b87sN_fit2pass.json` bzw. deren Quellen, Formel
   `engine/src/envelope.rs:31-39`); Specs S2 bis S8 je Seed, Kennungen ab g2-b94, Arena-Tags ab t20 (vorher greppen).
   Der Tree-Reuse-Smoke (10 Partien) laeuft erst nach der Erzeugung, als erster Schritt von Phase 2.
3. Python-Bau nach par.10.4; Netz-Audit vor dem ersten g3-Training (Skill `/mosaic-generation-turnover`, Schritt 8),
   soweit ohne CPU-Dauerlast.
4. Sobald die Teilmenge 26.000 auf beiden Maschinen fertig ist: Val-Satz nach E4, Caches 26.000 (mit und ohne
   Chip-Werte, Cache-Feld von Faktor C in beiden), dann Start der GPU-Pipeline (Phase 3).

**Phase 2, Plan S (nach der Erzeugung, je Maschine ein Seed: Hauptmaschine Seed 1, zweite Maschine Seed 2, je 7
Arenen, rund 4,5 Stunden, par.7):** vorher der Tree-Reuse-Smoke. Laeuft, waehrend die GPU die Teilmenge 26.000
trainiert; daneben auf der Hauptmaschine die Caches 52.000 (GEBREMST markiert, `CLAUDE.md` Stand 2026-12-05: Nebenlast
veraendert Entity-Arenen nicht). Auswertung nach par.6, Registrierung, Kopf, Index, dann E5. **HALT H1:** Faktor B
VERLIERT (z <= -2) -> Befund an den Nutzer (E3).

**Phase 3, Plan T Teilmenge 26.000 (g3-b01, b03, b05, b07, je s1 und s2):** acht Trainings nacheinander auf der GPU
(Rumpf, A1, Stufe 1, Stufe 2 der Bloecke), Start in Phase 1. Arenen erst nach Plan S, je Maschine ein
Trainings-Seed (Hauptmaschine s1, zweite Maschine s2: Maschine und Seed fallen zusammen, kein Faktor wird vermengt).
Rund 8 x 2,3 bis 3,1 GPU-Stunden. **Bestaetigt 2026-12-12 (Nutzer):** *"dann warten wir bis g3-b01 hier fertig ist und
lassen arena spiele drueben laufen. seeds mischen fuers training will ich nicht"*, praezisiert: *"ich will nur dass
beide seeds auf einer maschine laufen. entweder hier oder auf der zweitmaschine"* -- s1 und s2 einer Zelle trainieren
auf DERSELBEN Maschine; eine ganze Zelle darf auf die zweite Maschine. Verworfen ist nur die Aufteilung s1 hier, s2 drueben.

**Phase 4, Plan T Fenster 52.000 (g3-b02, b04, b06, b08, je s1 und s2):** acht Trainings (rund doppelte Dauer),
Arenen in der Pipeline wie Phase 3.

**Phase 5, Abschluss:** Lesung nach par.6 (Haupteffekte, Wert-Lesepunkte, sechs Standard-Kennzahlen, je Runde),
Registrierung mit Rueckwaerts-Pruefung; Stauchung der besten Zelle neu fitten (par.9-Verfahren, 4 x 300 Partien);
Abschluss-Arena beste Zelle mit bester Plan-S-Spec gegen `tessa_live`; Lagebericht g3
(`/mosaic-generation-gap-report`). **HALT H3:** Promotion, Bezug und Gegner des Asts Fenster par.15, Freigabe der
Engine-Aeste (Wheel-Bau, Anker-Invarianz `/mosaic-anchor-invariance`, dann S2 gegen S0, Ast W).

### par.10.7 Inventur aller fuer g3 notierten Punkte und ihre Einplanung (Nachtrag 2026-12-11)

Nutzer 2026-12-11, zur ersten Fassung dieses Fahrplans: *"das ist aber nicht alles was wir für g3 aufgeschrieben
haben"*. Gesammelt aus `PREREG_entity_g3_window.md` par.2 bis par.15 und per grep nach g3-Zuweisungen in allen
`PREREG_*.md` (2026-12-11). Spalte "Wann" verweist auf die Phasen par.10.3 und die Spuren unten.

| Punkt | Fundstelle | Stand | Wann |
| --- | --- | --- | --- |
| Plan T, Plan S, Fenster, Erzeuger | par.3, par.5, Fenster par.13 | Fahrplan oben | Phase 0-5 |
| Pflicht-Felder K8, Weg C, Ausflug, Momente, Chips | Fenster par.2 Nr. 3/5, par.6, par.7 | gebaut, an s1 gezaehlt | Phase 0 (neue Klassen zaehlen) |
| Eingangsskalierung `--input-rescale-v1` in jedem g3-Training, fest im Rezept; pruefen, ob die Ketten es durchreichen | Fenster par.8 | Standard ab g3, Pruefung offen | Phase 1 (Rezepte Plan T) |
| Chip-Gedaechtnis (Wiederholung g2-b14) | Fenster par.8, par.3 Faktor D | = Faktor D von Plan T | Phase 3-4 |
| Versatz des Blattwerts nachmessen am g3-Netz | Fenster par.10 | = Wert-Lesepunkt par.6 | Phase 3-4 |
| Ast par.15 (g3-b09 bis b11, parametrischer Hauptkopf, Lehrerstufe, `d`-Bloecke) | Fenster par.15 | registriert, par.15.5 entschieden 2026-12-13, Bau des Kopfs offen | Spur G |
| Ast N Netz-Tiling: S2 gegen S0 (Lauf), S3, SR5 (gefuehrte Suche), ST (Bau und Lauf), S4 (Bau und Abnahme; Self-Play mit S4 erst g4) | Fenster par.3, `PREREG_entity_net_tiling.md` par.4i-c/-d/-e | S2 im Wheel, Rest ungebaut; Ziel "komplett in g3". GEAENDERT 2026-12-14 (Netz-Tiling par.4i-f): S4 direkt auf S0, SR5 davor, S2-Arena und S3 zurueckgestellt | Spur E |
| Ast W (Zusatzwelten bei knappen Zuegen, Arme W1, W2) | Fenster par.3, `PREREG_entity_search_knobs.md` par.4b | ungebaut | Spur E |
| Ast U Tree Reuse | Fenster par.3 | = Faktor C von Plan S; Reuse in der Erzeugung g4 (E3) | Phase 2 |
| 2x2 Ast W mal Ast U | Fenster par.5 Nr. 4 | gueltig, ausserhalb der Plaene | Spur E, nach W |
| Paket-Arm und Additivitaet fuer Aeste ausserhalb der Plaene | Fenster par.5 Nr. 1-3 | Pflicht-Lesepunkt, sobald zwei Aeste angenommen sind | Phase 5 |
| Weg C und Ausflug: Arme g2-b02 bis b05 neu zuschneiden (K2 ueber die Record-Felder, R1/R2 bauen, K7 Motor-Umbau) | `PREREG_entity_deviation_excursion_benefit.md` par.7, par.8 | nach g3 verschoben, keine Leseregel | Spur G (Zuschnitt Phase 1, Training nach Plan T) |
| K8b (Ausgang an den Abweichungen; Ausspiel-Einstieg ab gespeicherter Stellung) | `PREREG_entity_value_metric_validation.md` par.6, `PREREG_entity_shared_base_towers.md` (Befristung "bis K8b in g3") | ungebaut; Records liefert die g3-Erzeugung | Spur E (Bau), danach Zusatzgroesse der Plan-T-Arenen |
| R3-Versatz ueber dem eigenen Ziel, Ursachensuche | Fenster par.2 Nr. 1 | Messregel vor dem Lauf zu registrieren | Spur D |
| Gleichzeitige Brett-Aufrufe der Arena (Ursache) | Fenster par.2 Nr. 4, `PREREG_arena_concurrent_board_calls.md` | fruehestens g3 | Spur D |
| NICHT zugesagt, nur Erinnerung: Hilfskoepfe am gemeinsamen Netz | `PREREG_entity_aux_heads.md` par.7 | ENTSCHIEDEN 2026-12-16 (par.7.8 dort): die Koepfe TRAGEN, ohne sie (g3-b23, Punktegewicht 0) verliert das Netz gegen g3-b18 gepoolt -1,83 Punkte je Partie (z -3,02, 80 Bloecke), gut die Haelfte in R1 am Startspielerstein; Punktegewicht 0,5 bleibt, g4 traegt die Koepfe weiter; kein Arm in Plan T4 | - |
| NICHT zugesagt: weiches Ziel plus parametrischer Kopf auf der Tuerme-Grundform | `PREREG_entity_shared_base_towers.md` (FUER g3 VORGEMERKT) | Tuerme zurueckgestellt; ob par.15 ihn ersetzt, ist Nutzer-Entscheid | - |

**Spur E, Engine- und Such-Aeste (CPU):** Code in Phase 1 bis 2 schreiben (Subagenten, Worktree nach `CLAUDE.md`
"Worktrees & git-crypt"), kompiliert wird erst beim einen Wheel-Bau nach der Erzeugung (par.10.1 Nr. 2). Gespielt
wird in den CPU-Luecken von Phase 3 und 4: die GPU braucht dort rund 55 bis 65 Stunden, Plan S und die
Plan-T-Arenen belegen die CPU beider Maschinen nur rund 30 Stunden (HERLEITUNG aus par.7). Reihenfolge nach Kosten
und Abhaengigkeit: (1) S2 gegen S0 (gebaut, braucht nur ein Netz mit Zell-Policy, g2-b16); (2) Ast W; (3) W mal U;
(4) SR5, ST, S3; S4 als Bau mit Abnahme. Basisnetz der Such-Aeste: VORSCHLAG E7.

**Spur G, Trainings-Aeste (GPU):** par.15 und Weg C / Ausflug brauchen Trainings und verlaengern den GPU-Pfad
(par.15: sechs Trainings in drei Stufen, rund 15 bis 20 GPU-Stunden, HERLEITUNG aus den Blockzeiten par.7). Bezug
beider ist ein g3-Netz; ohne E7 und E8 laufen sie nach Plan T.

**Spur D, Diagnosen (wenig Last):** Messregel R3-Versatz registrieren und auf dem ersten g3-Netz lesen; Brett-Aufrufe
als Infrastruktur (BENANNTER Nutzniesser: die rund 40 Plan-T- und Plan-S-Arenen, falls parallele Brett-Aufrufe
wieder schneller werden), in einer CPU-Luecke.

**Zusaetzliche Vorab-Entscheide:**

| Nr. | Frage | Vorschlag des Koordinators |
| --- | --- | --- |
| E7 | Basisnetz und Bezug fuer Such-Aeste (W, W mal U, S2 ff.) und fuer par.15 | ENTSCHIEDEN 2026-12-11 wie vorgeschlagen (Nutzer: *"trag es ein wie vorgeschlagen. gestartet wird erst auf mein wort"*): g3-b01sN (Teilmenge, alle Faktoren aus): als erstes fertig, der Ast kann frueh laufen; der Bezug par.15.4 ist dann g3-b01 mit seinen Bloecken. Gegenvorschlag: beste Zelle von Plan T, dann alles nach Phase 5 |
| E8 | GPU der zweiten Maschine | ENTSCHIEDEN 2026-12-11 wie vorgeschlagen (Nutzer: *"trag es ein wie vorgeschlagen. gestartet wird erst auf mein wort"*): Spur G drueben trainieren (par.15 je beide Seeds drueben, damit Maschine nur zwischen Aesten wechselt, nicht innerhalb eines Paars); vorher eine Trainings-Laufzeit drueben messen |
| E9 | Weg C / Ausflug in g3 | ENTSCHIEDEN 2026-12-11 wie vorgeschlagen (Nutzer: *"trag es ein wie vorgeschlagen. gestartet wird erst auf mein wort"*): Zuschnitt in Phase 1 (Fragen neu auf die g3-Records, ob die g1-b58-Partien ohne Weg C als Vergleichsklasse taugen), Lauf in Spur G; K7 nur nach dem dortigen Ergebnis |

### par.10.4 Code-Arbeit in den Messfenstern (nur schreiben, nicht kompilieren)

Python ohne Dauerlast, in Phase 1 bis 3, je mit kleinem Test erst ausserhalb einer Arena:
- Faktor C: Cache-Feld `root_margin_mean` / `root_margin_sq_mean` im Korpus-Leser und Verlust gegen die Glocke,
  mu 0,3 (Fenster par.6, "Offen fuer den Arm selbst").
- Faktor E: Rezept-Knopf Weight Decay 1e-4 entkoppelt (AdamW) im Rumpf-Training (Bestand Adam, `train.py:3292`).
- Kette der Blockform g2-b87 wiederherstellen: `tools/chains/entity_g2_b87.ps1` ist beim Generationswechsel geloescht
  worden (Commit `3e87761b`), par.3 verweist noch darauf; Neufassung als g3-Kette mit Rezept je Zelle.
- Teilmengen- und Val-Liste nach par.10.1 Nr. 3 und E4.
Engine-Code (Ast N, Ast W, par.15 nativ) nur als Entwurf, Kompilat erst nach H3.

**STAND 2026-12-12:** Faktor C (`--margin-form-search-mu`, Modul `engine/py/search_margin_form.py`, Cache-Knopf
`MOSAIC_CACHE_ROOT_MARGIN_MOMENTS`) und Faktor E (`--weight-decay`) gebaut, Commit `ed25c859`. **Smoke g3-b12 gruen**
(Warmstart g2-b87s1, 12 Dateien, cuda): a ohne Knoepfe, b mit beiden Knoepfen und Pause nach Epoche 1 plus Resume, c wie
b ohne Pause. b und c bitgleich (max. Abweichung 0,0 ueber 65 Tensoren, geprueft), `followup_knobs` im Checkpoint
`{margin_form_search_mu 0.3, weight_decay 0.0001}` (geprueft), Trainings-Cache traegt die Momente in 9.205 von 21.457
Zeilen (Agenten-Befund, Rest Dateien von g1-b58 ohne Moments-Export). Offen, nicht blockierend: der Form-Anteil des
Value-Verlusts wird nicht getrennt geloggt; das Manifest traegt den Optimierer-Typ nur ueber `cli_args.weight_decay`.
Datei-Bloecke des Fensters laufen mitlaufend (`tools/chains/entity_g3_cache_blocks_main.ps1`, `..._remote.ps1`; s2
nach Hash-Abgleich 2.000 von 2.000 Dateien gleich).

### par.10.5 Zeitachse (HERLEITUNG, Hauptmaschine gemessen, zweite Maschine ungemessen)

| Abschnitt | Dauer | Engpass |
| --- | --- | --- |
| Phase 0 | rund 2 Stunden | CPU Hauptmaschine |
| Phase 1 | rund 25 Stunden Hauptmaschine; Teilmenge 26.000 komplett, sobald drueben s2 und die erste Tessa-Haelfte fertig sind (rund 20 Stunden ab s2-Start, dort ungemessen) | CPU beider Maschinen |
| Phase 2 | rund 4,5 Stunden je Maschine, parallel zu Phase 3 | CPU |
| Phase 3 und 4 | rund 55 bis 65 GPU-Stunden mit E1 (ohne E1 rund 65 bis 75), ab der Teilmenge | GPU |
| Phase 5 | rund 4 Stunden | CPU |

Kritischer Pfad rund 3,5 Tage gegen rund 6 Tage in der Reihenfolge von par.9; er laeuft ueber die GPU, Plan S liegt
nicht mehr darauf. Ohne Spur G; mit Spur G auf der Hauptmaschine kommen rund 15 bis 20 GPU-Stunden dazu, mit E8 laufen sie parallel. Spur E und D fuellen CPU-Luecken und verlaengern den Pfad nicht. Gewinne: s1 ohne Warten auf Plan S, Training der Teilmenge parallel zur Erzeugung, Plan S und
Arenen auf zwei Maschinen, E1.

### par.10.6 Halte und Selbststaendigkeit

**START NUR AUF AUSDRUECKLICHES WORT DES NUTZERS** (2026-12-11: *"gestartet wird erst auf mein wort"*). Alle Vorab-Entscheide E1 bis E9 sind getroffen; vor dem Wort laeuft nichts, auch nicht Phase 0.

Halte H0, H1, H3 (H2 entfaellt mit Variante a). Selbststaendig ohne Rueckfrage: alles innerhalb einer Phase nach den registrierten Leseregeln, Registrierung von
Ergebnissen (Kopf und Index im selben Zug), Commits nach jeder Phase. Halt mit Rueckfrage: die Halte oben, jede
Freigabe der zweiten Maschine, jede ROT-Reproduktion oder Abweichung in den Pflicht-Feldern, jede Leseregel, die
"Nutzer-Entscheid" vorsieht (Faktor D bei z <= -2, uneinige Seeds), jedes Loeschen, jeder Push.

## par.11 Tor-Arenen g3-b01 (Nutzer-Auftrag 2026-12-12, AUSSERHALB von Plan T und Plan S)

Auftrag des Nutzers: *"eine arena tor gegen tessa und den g3 erzeuger will mit g3 b01. frühstopp erlaubt"*. Aufbau
`tools/chains/entity_g3_b01_gate_remote.md`: zweite Maschine, `paired_gating.py` @400, c_puct 1,5, Block 5, SPRT
p0 0,5 / p1 0,65 / alpha = beta 0,05, hoechstens 200 Paare, Zwei-Pass auf beiden Seiten (bewusste Abweichung von E5).
Seite A ist immer g3-b01sN (leafeu, Spec g3-b01sN = g2-b87sN byte-gleich). Die Tessa-Seeds sind die der Arena
g2-b87sN gegen Tessa, also gepaart mit ihr. Artefakte `evaluations/artifacts/gate_g3-b01sN_vs_*` samt Runden-, Spalten-
und Plattenpunkt-Auswertung, von der Freigabe sha256-gleich geholt (2026-12-13).

| Lauf | Gegner | Paare bis zum Stopp | Siege g3-b01 | Punkte g3-b01 / Gegner | McNemar p | SPRT |
|---|---|---|---|---|---|---|
| T1 | tessa_live, Seed 20268713 | 25 | 37 / 50 | 65,82 / 56,32 | 0,0042 | H1 (g3-b01s1) |
| T2 | tessa_live, Seed 20268723 | 45 | 58 / 90 | 62,66 / 56,50 | 0,0072 | H1 (g3-b01s2) |
| G1 | g2-b90s1, Seed 20261331 | 40 | 55 / 80 | 62,86 / 56,46 | 0,0015 | H1 (g3-b01s1) |
| G2 | g2-b90s2, Seed 20261332 | 60 | 75 / 120 | 63,00 / 57,70 | 0,0081 | H1 (g3-b01s2) |

Verdikt: **alle vier Tore BESTANDEN.** Die SPRT-Entscheidung ist als Tor gueltig (Fehlerraten alpha = beta = 0,05
gelten beim Fruehstopp, dafuer ist der Test gebaut; Nutzer 2026-12-13: *"sie taugen als tor"*). Nur die Quoten am
Stoppunkt sind als Punktschaetzer der Staerke nach oben verzerrt (Stopp beim Ueberqueren der Schranke). Vergleich ohne
Fruehstopp: g2-b87s1 / s2 gegen Tessa auf denselben Seeds 232 / 400 und 206 / 400 (Punkte 59,84 / 56,08 und
59,21 / 58,37; `paired_g2-b87sN_vs_tessa_live_s<seed>_fixed200.json`). Dieser Paragraph ist kein Promotions-Beleg;
eine Promotion laeuft ueber `/mosaic-champion-promotion` und den Nutzer.


## par.12 Ergebnis Plan S (2026-12-13)

Gelesen nach par.5 und par.6 mit `tools/probes/plan_s_factorial_summary.py` (Artefakt
`evaluations/artifacts/plan_s_factorial_summary.json`). Grundmenge: je Lauf 200 Paare fester Laenge je Seed, 40 Bloecke
zu 5 Paaren, gepoolt 80 Bloecke; Seite A = g2-b90sN, Seite B = Spec des Laufs, Netz g2-b87sN. Seed 1 (t20-t26)
Hauptmaschine, Seed 2 (t27-t33) zweite Maschine, Artefakte sha256-gleich mit der Freigabe (29 Dateien, 0
Abweichungen, 2026-12-13). Einheit Margin: Punkte je Partie, B minus A; Einheit Faktor A: Sieganteil von B je Block.
S1 ist per Aufbau 0 (nicht gespielt). Die Siegzaehler in `blocks` der Arena-Artefakte sind kumuliert; die Siege je
Block kommen deshalb aus `per_pair_scores` (`a_wins_pair`), Summe gegen `b_wins_total` geprueft.

| Lauf | Tags | Margin s1 | Margin s2 | gepoolt (SE, z) | Sieganteil B gepoolt |
|---|---|---|---|---|---|
| S2 (p, -, -, neu) | t20 / t27 | -2,99 | -0,88 | -1,94 (0,66; -2,93) | 0,470 |
| S3 (eu, Einpass, -, neu) | t21 / t28 | -1,76 | -1,19 | -1,48 (0,78; -1,88) | 0,463 |
| S4 (p, Einpass, -, alt) | t22 / t29 | -2,47 | -2,43 | -2,45 (0,68; -3,62) | 0,453 |
| S5 (eu, -, Reuse, neu) | t23 / t30 | +1,16 | -1,29 | -0,06 (0,69; -0,09) | 0,505 |
| S6 (p, -, Reuse, alt) | t24 / t31 | -1,07 | -0,52 | -0,80 (0,62; -1,28) | 0,508 |
| S7 (eu, Einpass, Reuse, alt) | t25 / t32 | -0,80 | -0,77 | -0,79 (0,66; -1,19) | 0,471 |
| S8 (p, Einpass, Reuse, neu) | t26 / t33 | -2,98 | -3,39 | -3,18 (0,65; -4,90) | 0,439 |

**Haupteffekte (SE aus den Block-SE wie registriert; daneben gepaart je Block, ohne Verdikt):**

| Faktor | Messgroesse | Effekt | SE | z | Verdikt | z s1 / s2 | z gepaart |
|---|---|---|---|---|---|---|---|
| A Blattwert P(Sieg) | Sieganteil | -0,0175 | 0,0117 | -1,50 | kein Effekt nachgewiesen | -1,67 / -0,53 | -1,68 |
| (A auf der Margin, berichtet) | Punkte | -1,51 | 0,45 | -3,36 | - | | |
| B Einpass | Margin | -1,28 | 0,45 | **-2,84** | **VERLIERT** | -2,08 / -1,94 | -3,00 |
| C Tree Reuse | Margin | +0,26 | 0,45 | +0,57 | kein Effekt nachgewiesen | +1,44 / -0,56 | +0,54 |
| D Huellenprofil neu | Margin | -0,66 | 0,45 | -1,46 | kein Effekt nachgewiesen | -0,91 / -1,15 | -1,54 |

Vermengte Wechselwirkungen (Margin): AB=CD -0,18 (z -0,39), AC=BD -0,05 (z -0,12), AD=BC -0,28 (z -0,62); keine
nachgewiesen.

- **Faktor B VERLIERT: HALT H1** (par.10.3 Phase 2, E3). Der Befund liegt beim Nutzer. Die g3-Erzeugung lief mit Einpass
  (`PREREG_entity_leaf_value_calibration.md` par.8.2); die Nutzer-Notiz, die Ersparnis in die Sims zu stecken (par.5,
  "Faktor B, Verwendung der Ersparnis"), war an "traegt oder verliert nicht" gebunden und greift damit nicht.
  Je Runde (Netto je Brett, Haupteffekt B, Beschreibung): R1 -0,37, R2 -1,52, R3 -0,78, R4 +0,22, R5 +0,61; der Verlust
  sitzt in R2 und R3.
- **Faktor A:** auf der registrierten Messgroesse (Sieganteil) kein Effekt nachgewiesen; auf der berichteten Margin
  liegt P(Sieg) -1,51 Punkte zurueck (z -3,36). Kein Verdikt, aber kein Grund fuer P(Sieg) in der Erzeugung.
- **Folge fuer die Plan-T-Arenen (par.3, "Arena je Lauf"): ENTSCHIEDEN 2026-12-13, ZWEI PAESSE auf beiden Seiten**
  (Nutzer: *"dann zwei pässe für die plan-t-arenen. aber starte noch nicht"*; Grund: alle bisherigen Entity-Arenen,
  Tor- und Champion-Kanten liefen mit zwei Paessen, die Specs tragen das Feld nicht, Default 0, `knob_registry.rs:133`;
  Start auf Wort des Nutzers). Vorgeschichte: Formal ist die Bedingung von par.3 fuer einen
  Nutzer-Entscheid (Einpass traegt) nicht erfuellt. Der Nutzer haelt das Thema aber fuer nicht abgeschlossen
  (2026-12-13: *"das thema ist noch nicht durch"*; Einwand: bei einer Margin ist der zweite Pass redundant und erzeugt
  den gemessenen Versatz, par.9 Fit-Tabelle). Die Pass-Einstellung der Plan-T-Arenen bleibt bis zu seinem Entscheid
  offen; vorgesehen ist zuerst eine Sonde zur Zielqualitaet (Einpass gegen zwei Paesse gegen eine tiefe Referenz,
  Option 3, Nutzer: *"option 3 ist ok"*); gelaufen 2026-12-13, nicht entscheidbar (par.12a). Beste Plan-S-Spec fuer den Abschluss (par.6):
  keine Spec schlaegt die Referenz; S5 (nur Reuse) liegt bei -0,06.
- **Sechs Standard-Kennzahlen** (Haupteffekt auf B minus A, Beschreibung; je Lauf und Seite im Artefakt,
  `kennzahlen`): Einpass Strafleiste -0,88 (weniger), Reihenfuellung -0,25, Spezialfelder -0,17, volle Spalten -0,05,
  Punkte -1,28; P(Sieg) Strafleiste +0,45, volle Spalten -0,06, Punkte -1,51; Reuse und Profil an allen Spalten- und
  Reihengroessen unter 0,1. Plattenpunkte je Kriterium je Lauf und Seite im Artefakt.
- **Laufzeit je Partie** (beide Seiten zusammen, das Artefakt trennt die Seiten nicht): Seed 1 7,7 bis 10,5 s, Seed 2
  4,7 bis 9,7 s, 14 Threads; beide Seeds unter Nebenlast (Seed 1 neben GPU-Training der Hauptmaschine, Seed 2 neben
  g3-b05/b07 drueben) und damit GEBREMST; ein Ersparnis-Vergleich Einpass gegen zwei Paesse ist daraus nicht belastbar.
- **Nicht geprueft:** die Smoke-Pruefung von Seed 2 (Zeile `[tree_reuse]` je Partie) steht nur im Log der zweiten
  Maschine, das Log ist nicht geholt.

## par.12a Sonde Zielqualitaet Einpass gegen zwei Paesse (Option 3): Registrierung VOR Bau und Lauf (2026-12-13)

Nutzer 2026-12-13: *"option 3 ist ok"*, Freigabe zum Bau *"nur ablation und die sonde"*. Diagnose, kein Verdikt; die
Pass-Einstellung der Plan-T-Arenen (par.12) entscheidet der Nutzer danach. Frage: liefert die Suche mit Einpass
(`single_pass_other_val` 1) bei gleicher Sims-Zahl schlechtere SUCHZIELE als mit zwei Paessen, gemessen an einer
tiefen Referenzsuche, oder ist der Arena-Verlust von Faktor B (par.12, -1,28 Punkte, z -2,84) ueber die Ziele nicht
sichtbar?

- **Netz und Spec:** g2-b87s1 und g2-b87s2 (Seite B von Plan S), Basis-Spec die von S1 (eu, zwei Paesse, kein Reuse,
  Bestandsprofil); die Arme unterscheiden sich NUR in `single_pass_other_val` und in den Sims.
- **Stellungen:** 600 Drafting-Stellungen je Netz-Seed, 120 je Runde R1-R5, aus den Partien der Plan-S-Referenzlaeufe
  bzw. g3-Self-Play (Quelle legt der Bau fest und nennt sie im Artefakt), je Partie hoechstens 3 Stellungen, nur
  Stellungen mit mindestens 2 legalen Aktionen. Rekonstruktion exakt, wo die `*_exact`-Felder vorliegen, sonst mit
  festem Seed; dieselbe Rekonstruktion und derselbe Such-Seed fuer alle Arme einer Stellung.
- **Arme:** E400 (Einpass, 400 Sims), Z400 (zwei Paesse, 400 Sims). **Referenzen:** RE (Einpass, 6.400 Sims) und RZ
  (zwei Paesse, 6.400 Sims). Zwei Referenzen, weil eine Referenz im Modus eines Arms diesen Arm per Bau beguenstigt.
- **Messgroessen** (je Arm gegen je Referenz, gepaart je Stellung; Grundmenge Stellungen, Einheit je Groesse):
  (1) Top-1-Uebereinstimmung mit dem Referenz-Zug (Anteil); (2) KL(Referenz-Besuchsverteilung || Arm-Verteilung) in
  nats; (3) Geschwister-Trennschaerfe: Spearman der Kind-Q des Arms gegen die Kind-Q der Referenz ueber die Kinder,
  die in beiden mindestens 8 Besuche haben (Stellungen mit weniger als 3 solchen Kindern fallen fuer (3) raus, Zahl
  im Artefakt); (4) Wurzelwert: Versatz Arm minus Referenz und Brier gegen den Partieausgang. Je Runde R1-R5 und
  gesamt; KI 95 % per Bootstrap ueber PARTIEN (1000 Ziehungen, Seed 20261201).
- **Lesart (vorab, beschreibend):** "E400 zielgleich" heisst: in (1) bis (3) liegt E400 minus Z400 gegen BEIDE
  Referenzen nicht signifikant unter 0. Schlaegt jeder Arm nur gegen die Referenz seines eigenen Modus, ist die
  Frage mit dieser Sonde nicht entscheidbar (Referenz-Bias), und das wird so berichtet. Liegt E400 gegen beide
  Referenzen darunter, erklaeren die Ziele den Arena-Verlust mindestens teilweise. Kein Ergebnis ersetzt die Arena.
- **Nicht Teil dieser Registrierung:** der Arm gleicher Rechenzeit (Einpass mit mehr Sims) und eine Arena dazu;
  beide brauchen ein eigenes Ja des Nutzers.
- **Bau:** additiver Engine-Einstieg (Suche auf gespeicherter Stellung MIT Spec, Rueckgabe Besuche, Kind-Q,
  Wurzelwert), Wheel-Bau mit Anker-Invarianz, Sonde `tools/probes/single_pass_target_quality_probe.py` mit
  Kosten-Smoke auf 20 Stellungen vor dem Lauf; Laufzeit ins Artefakt.

**par.12a Nachtrag zum Bau, VOR dem Hauptlauf (2026-12-13).** Gebaut: Engine-Einstieg
`net_search_root_report_states_json_batch` (Rumpf der Arena-Drafting-Suche, Gumbel, exakte Zustaende; Test
`root_report_chosen_equals_arena_choice`: gewaehlte Aktion gleich der Arena-Wahl in 80 Zustand/Modus-Paaren), Sonde
`tools/probes/single_pass_target_quality_probe.py`, Merge `8057b532`; Wheel neu, Anker-Drift GRUEN (1.763 Schritte).
Abweichungen und Festlegungen gegenueber dem Text oben:
- **Sims:** die Plan-S-Spec setzt Budgets je Knotenart (`node_kind_net_sims`: main 565, rotation 64, moon_order 96,
  stack_sub 200, slot_only 400; `r5_net_sims` 400); "400" ist nominal. Arme laufen mit der Spec unveraendert, die
  Referenzen mit ALLEN Budgets mal 16 (main 9.040, R5 6.400). Das Verhaeltnis 16:1 bleibt, wie registriert.
- **Basis-Spec** `models/g2-b90sN.spec.json` (Seite A von Plan S), mit `tree_reuse` 0 und `single_pass_other_val` je
  Arm explizit; Netz `alphazero_g2-b87sN_leafeu.onnx`.
- **Stellungen:** g3-Self-Play `data/selfplay_g2-b90sN-policy_*.pkl` (Records mit `*_exact`-Feldern; die
  Plan-S-Arena-Logs haben keine). Partien mit Ausflug (`deviation`) bleiben drin, ihre Zahl steht im Artefakt.
- **KL:** additive Glaettung der Arm-Besuche mit alpha 0,5 (sonst unendlich bei Besuch 0).
- **Wurzelwert:** `root_win_p` und `root_q` getrennt, beide mit Brier gegen den Ausgang aus Sicht des Ziehenden.
- **Kosten-Smoke** (20 Stellungen, Seed 1, GEBREMST): 30,6 s, davon Referenzen 26,5 s; Hochrechnung rund 30 Minuten
  fuer 2 x 600 Stellungen (HERLEITUNG).

**par.12a ERGEBNIS (2026-12-13).** Artefakt `evaluations/artifacts/single_pass_target_quality_main.json`; Grundmenge
Drafting-Stellungen mit >= 2 legalen Aktionen aus g3-Self-Play (g2-b90sN), n = 1.200 (600 je Netz-Seed, 240 je
Runde), 400 Partien; Einheiten Anteil (Top-1), nats (KL), Spearman-rho (Geschwister, n = 902 Stellungen mit >= 3
Kindern zu >= 8 Besuchen), Brier je Stellung; KI 95 % Bootstrap ueber Partien. Wanduhr 1.062,6 s, alle Kerne, nicht
gebremst.

| E400 minus Z400 | gegen RE (Einpass-Referenz) | gegen RZ (Zwei-Pass-Referenz) |
|---|---|---|
| Top-1-Uebereinstimmung | +0,057 [+0,031; +0,083] | -0,054 [-0,078; -0,029] |
| KL (kleiner = naeher) | -0,020 [-0,028; -0,011] | +0,021 [+0,012; +0,031] |
| Geschwister-Spearman | +0,080 [+0,058; +0,104] | -0,076 [-0,098; -0,054] |

- **Verdikt nach der Lesart: mit dieser Sonde NICHT ENTSCHEIDBAR (Referenz-Bias).** Jeder Arm schlaegt den anderen
  nur gegen die Referenz seines eigenen Modus, in allen drei Groessen, beiden Seeds (Top-1 s1 +0,042/-0,055, s2
  +0,072/-0,053) und fast spiegelgleich. Je Runde dasselbe Muster, R5 gegen RZ ohne Unterschied.
- **Die beiden tiefen Referenzen sind sich selbst uneinig:** gleicher bester Zug in 56,3 Prozent der Stellungen
  (R1 0,671, R2 0,479, R3 0,512, R4 0,537, R5 0,617), E400 und Z400 dagegen in 69,3 Prozent. Tiefere Suche fuehrt die
  Modi also nicht zusammen, sondern auseinander. Lesart (HERLEITUNG): der Pass-Modus ist eine systematisch andere
  Bewertung, kein Rauschen, das mit Tiefe verschwindet. Grenze: ein Rauschboden (dieselbe Referenz, anderer Such-Seed)
  ist nicht gemessen; ohne ihn ist 56 Prozent nicht in "systematisch" und "Zufall" zerlegt.
- **Referenzfreie Groesse (Brier gegen den Partieausgang):** E400 minus Z400 -0,0031 [-0,0063; -0,0002] auf
  `root_win_p` (Brier E400 0,186, Z400 0,189); der Einpass-Wurzelwert ist knapp besser kalibriert. Mittlerer
  Wurzelwert: E400 0,485, Z400 0,513, RE 0,486, RZ 0,531 (Zwei-Pass-Versatz nach oben, wie par.9).
- **Folge (HERLEITUNG, Entscheid beim Nutzer):** die Sonde erklaert den Arena-Verlust von Faktor B nicht ueber die
  Ziele und widerlegt ihn nicht; die einzige referenzfreie Staerke-Messung bleibt die Arena (par.12: Einpass -1,28
  Punkte). Offen: Pass-Einstellung der Plan-T-Arenen; Arm gleicher Rechenzeit nicht registriert.

## par.12b Was der zweite Pass tut, und Alternativen: Registrierung VOR Bau und Lauf (2026-12-13)

Nutzer 2026-12-13: *"dann würd ich mal herausfinden was der zweipass macht und alternativen dazu suchen."* Anlass:
der Arena-Vorteil der zwei Paesse (par.12, Faktor B) ist gemessen, aber nicht erklaert; theoretisch ist Einpass im
Nullsummenspiel richtig (other = 1 - mover), der zweite Pass bewertet einen Zustand, den es im Spiel nie gibt
(`net_mcts.rs:4917-4920`, geflipptes `current_player`), und beide Sichten summieren sich auf mehr als 1 (par.9).

**Stufe 1, offline (Diagnose, kein Verdikt, nur CPU-Minuten).** Netz `alphazero_g2-b87sN_leafeu.onnx`, Blattwert
genau so, wie die Suche ihn liest (Spec `models/g2-b90sN.spec.json`, inkl. Rundenskala; der Bau belegt die
Gleichheit mit dem Suchpfad). Stellungen: die 1.200 aus par.12a, dazu je Stellung alle Nachfolger nach jeder legalen
Aktion (Kinder).
- **M1 Spalt:** g = V_mover(S) + V_other(S geflippt) - 1 je Zustand (Wurzeln und Kinder). Verteilung je Runde und
  Phase; Zerlegung in einen Anteil je Runde (Konstante) und den Rest je Zustand (Streuung um den Rundenmittelwert).
  Begruendung: eine Konstante je Runde verschiebt alle Geschwister gleich und aendert keine Rangfolge; wirksam kann
  nur der zustandsabhaengige Rest sein.
- **M2 Rangwirkung:** je Wurzel die Rangfolge der Kinder aus Sicht des Ziehenden nach Einpass (1 - V des Gegners am
  Zug im Kind) gegen zwei Paesse (V des Ziehenden im geflippten Kind): Kendall-tau, Anteil Stellungen mit anderem
  bestem Kind. Je Runde.
- **M3 Wovon der Rest abhaengt:** Korrelation des zustandsabhaengigen Spalts mit Spielgroessen, die ein Tempo-Wert
  sein koennten (wer die Startspielermarke hat oder noch nehmen kann, verbleibende Steine in der Auslage,
  Strafleistenstand beider Seiten, Punktestand-Differenz, gefuellte Musterreihen). Beschreibend, mit n und KI.
- **Lesart (vorab):** ist der Rest klein gegen die Konstante und M2 nahe "gleiche Rangfolge", erklaert der Spalt den
  Arena-Effekt nicht, und die Spur geht an die Suche selbst (Gumbel-Skalierung der Q-Werte, siehe Stufe 2, Arm Z-k).
  Ist der Rest gross und mit einer Spielgroesse verbunden, ist das ein Kandidat fuer den Mechanismus (Herleitung, bis
  eine Arena ihn traegt).

**Stufe 2, Alternativen (Arena; Bau erlaubt, LAUF erst auf Wort des Nutzers).** Gepaarte Arena gegen Z (zwei Paesse,
Bestand), Bauform von Plan S (200 Paare fester Laenge je Seed, Block 5, beide Seeds), Margin als Messgroesse:
- **S (symmetrisch):** beide Paesse, aber nullsummen-konsistent gemittelt: mover = (V_mover + 1 - V_other)/2,
  other = 1 - mover. Gleiche Kosten wie Z. Prueft, ob der Vorteil von der zweiten SICHT kommt oder vom Optimismus.
- **Z-k (ohne Konstante):** zwei Paesse, der Rundenmittelwert des Spalts aus Stufe 1 abgezogen. Prueft, ob die
  Konstante wirkt (ueber die Q-Skalierung der Gumbel-Auswahl), obwohl sie keine Rangfolge aendert.
- **Z-d (nur oben):** zwei Paesse bis Baumtiefe d, darunter Einpass; d aus Stufe 1. Kostenweg.
- **E+ (gleiche Rechenzeit):** Einpass mit so vielen Sims, dass die Wanduhr je Zug gleich Z ist (gemessen, nicht
  geschaetzt).
Welche Arme laufen, entscheidet der Nutzer nach Stufe 1.

**par.12b Stufe 1 ERGEBNIS (2026-12-13).** Sonde `tools/probes/two_pass_mechanism_probe.py`, Commit `f8afe6a1`,
Artefakt `evaluations/artifacts/two_pass_mechanism_stage1.json`. Blattwert ueber den neuen Einstieg
`net_leaf_children_states_json_batch`, der `make_node` der Suche selbst ruft (Rohwerte gleich
`net_heads_states_json_batch`, max. Abweichung 0,0 auf 80 Wurzeln; Einpass-Summe exakt 1); Wheel neu, Anker-Drift
GRUEN. Grundmenge: die 1.200 Wurzeln aus par.12a (400 Partien) und ihre 25.003 Kinder ohne Zufallskante; Einheit
P(Sieg)-Skala; KI 95 % Bootstrap ueber Partien. Wanduhr 48,1 s, nicht gebremst.
- **M1 Spalt** g = V_mover + V_other - 1: Wurzeln +0,033 [0,027; 0,040], Kinder +0,023 [0,016; 0,032], sd je rund
  0,097; Rundenmittel der Kinder R1-R5 0,012 / 0,008 / 0,023 / 0,050 / 0,029. (Kleiner als die Summen in par.9: dort
  andere Groesse, Achsenabschnitt eines Fits; hier inklusive Rundenskala der Spec, R1 0,414.) Zerlegung der
  Streuung (Kinder): Rundenmittel 2,2 Prozent, zwischen Wurzeln 83,4 Prozent, INNERHALB einer Wurzel 14,5 Prozent
  [12,4; 16,9] (sd 0,037). Nur der letzte Anteil kann Rangfolgen aendern.
- **M2 Rangwirkung** (1.131 Wurzeln mit >= 2 Kindern, Median 8): Kendall-tau-b Einpass gegen zwei Paesse 0,414
  [0,382; 0,446]; anderes bestes Kind in 48,6 Prozent [45,5; 51,6] der Wurzeln (R1-R5 0,525 / 0,512 / 0,532 / 0,469 /
  0,404). Die Rangfolgen sind also weit von gleich; das widerspricht der ersten Haelfte der Lesart.
- **M3** (Rest innerhalb der Wurzel, Pearson): Steine, die nach dem Zug in der Auslage bleiben, +0,424 [0,393;
  0,452]; Kind mit dem Wurzelspieler weiter am Zug (Zwischenphasen wie Kuppelwahl) -0,277 [-0,310; -0,245];
  Musterreihen, Startspielermarke, Strafleisten einzeln unter |0,17|; R^2 aller zwoelf Merkmale 0,224. Der globale
  Rest (zwischen Wurzeln) haengt an keiner Spielgroesse (R^2 0,030 Kinder, 0,016 Wurzeln).
- **Verdikt nach der Lesart:** der zweite Teil trifft zu: der zustandsabhaengige Rest ist gross genug, die Zugwahl
  zu aendern, und an eine Spielgroesse gebunden. **Kandidat fuer den Mechanismus (HERLEITUNG, bis eine Arena ihn
  traegt):** mit zwei Paessen bekommt jedes Kind, in dem der Gegner am Zug ist, die Bewertung "als waere ich am Zug";
  dieser Bonus waechst mit den Steinen, die noch in der Auslage liegen. Zwei Paesse bevorzugen damit gegenueber
  Einpass Zuege, die wenig nehmen und viel liegen lassen, und benachteiligen Zuege, die den Zug beim Ziehenden
  lassen. Ob das ein echter Tempo-Wert ist, den der Einpass-Wert unterschaetzt, oder ein Fehler, der zufaellig hilft,
  sagt Stufe 1 nicht.
- **Folge fuer Stufe 2 (HERLEITUNG):** Arm Z-k entfaellt; eine Konstante je Runde (2 Prozent) oder je Wurzel
  verschiebt alle Geschwister gleich. Tragend bleiben S (symmetrisch: zweite Sicht ohne Optimismus), Z-d (Kostenweg)
  und E+ (gleiche Rechenzeit). Laeufe nur auf Wort des Nutzers.

**par.12b Stufe 2: Festlegung VOR Bau und Lauf (2026-12-13).** Nutzer 2026-12-13: *"S, Z-d und E+"* (bauen und
fahren). Seite A in jeder Arena ist Z = Bestand (Spec `models/g2-b90sN.spec.json`, zwei Paesse), Seite B der Arm;
beide auf `alphazero_g2-b87sN_leafeu.onnx`. Bauform von Plan S: 200 Paare fester Laenge je Seed, Block 5, beide
Seeds, `--log-games`, Messgroesse Margin B minus A (Punkte je Partie), SE aus den Bloecken, gepoolt ueber die Seeds.
Arena-Seeds 20261371 (Seed 1), 20261372 (Seed 2), fuer alle drei Arme gleich (gepaart ueber die Arme).

| Arm | Kennung | Tag s1 / s2 | Spec-Aenderung gegen g2-b90sN |
|---|---|---|---|
| S symmetrisch | g2-b104sN | t50 / t51 | zwei Paesse, mover = (V_mover + 1 - V_other)/2, other = 1 - mover |
| Z-d nur oben | g2-b105sN | t52 / t53 | zwei Paesse nur fuer Blaetter bis Tiefe d = 2 (Plies ab Wurzel, eigener Zug und Antwort), darunter Einpass |
| E+ gleiche Rechenzeit | g2-b106sN | t54 / t55 | Einpass, alle Sims-Budgets der Spec mal f |

- **d = 2** ist gesetzt, nicht gemessen (HERLEITUNG: Stufe 1 zeigt die Wirkung an der Zugwahl zwischen Geschwistern;
  Tiefe 2 deckt den eigenen Zug und die Antwort ab). Kosten von Z-d werden mitgemessen.
- **f fuer E+** wird VOR dem Lauf gemessen, nicht geschaetzt: Wanduhr je Drafting-Suche auf den 1.200 Stellungen von
  par.12a ueber den Wurzelbericht, Z gegen Einpass mit f aus einem Gitter; gewaehlt wird das kleinste f, bei dem
  Einpass mindestens so lange braucht wie Z. Bezug: in par.12a brauchte Z400 das 1,40- bzw. 1,54-fache von E400
  (Seed 1 / 2, ungebremst).
- **Lesart (vorab, beschreibend):** S etwa gleich Z (KI der Margin schliesst 0 ein) und klar ueber E400 aus Plan S:
  der Nutzen kommt aus der zweiten SICHT, nicht aus dem Bonus. S deutlich unter Z: der Nutzen steckt im Bonus
  (Tempo-Kandidat aus Stufe 1). Z-d mit KI-Untergrenze ueber -1 Punkt: Kostenweg tragfaehig. E+ etwa gleich oder ueber
  Z: Einpass mit mehr Sims ist die billigere Gleichwertigkeit. Ein Verdikt fuer die Erzeugung g4 trifft der Nutzer.

**par.12b Arm T (Einpass mit gefitteter Tempo-Korrektur): Registrierung VOR Fit, Bau und Lauf (2026-12-13).**
Nutzer 2026-12-13: *"registrier das"*, nachdem er den doppelten Rechenaufwand des zweiten Passes als zu teuer
abgelehnt hat (*"ich will dafür eigentlich nicht das doppelte an wanduhr zahlen"*; gemessen sind 1,40 / 1,54 je
Drafting-Suche, par.12a). Idee: den Teil des zweiten Passes, der laut Stufe 1 die Zugwahl aendert, mit EINEM
Netzaufruf nachbilden.

- **Form:** Einpass, aber other = 1 - mover + g_hat(S) statt 1 - mover, mit g_hat aus Spielgroessen des Blattzustands
  S. Das ist genau die Form der zwei Paesse (dort other = 1 - mover + g, g aus Stufe 1), mit g durch eine Schaetzung
  ersetzt; der Wert ist dann wie bei zwei Paessen NICHT nullsummen-konsistent. mover bleibt unveraendert.
- **Fit, gemessen statt gesetzt:** Ziel g aus Stufe 1 (Blattwerte ueber `make_node`), Grundmenge die Kinder ohne
  Zufallskante (25.003) plus Wurzeln (1.200), getrennt je Netz-Seed. Modell linear: Achsenabschnitt je Runde plus
  gemeinsame Steigungen auf den Spielgroessen von M3, soweit sie am Blatt ohne Wurzelbezug vorliegen
  (`cp_is_root_player` entfaellt, er ist keine Eigenschaft des Zustands). Pruefung auf zurueckgehaltenen Partien
  (Haelften nach Partie, Seed 20261201): R^2 gesamt und R^2 INNERHALB einer Wurzel; nur das zweite bestimmt die
  Rangwirkung. Zusaetzlich M2 mit g_hat statt g: Anteil Wurzeln, in denen der beste Zug von T gleich dem der zwei
  Paesse ist (Ziel: deutlich ueber dem Einpass-Wert, Stufe 1 hatte 51,4 Prozent Gleichheit).
- **Vorab-Halt:** liegt das R^2 innerhalb der Wurzel auf der Pruefhaelfte unter 0,10, wird der Arm NICHT gebaut,
  sondern das Ergebnis dem Nutzer vorgelegt (eine Korrektur, die die Rangwirkung nicht trifft, kann den Arena-Effekt
  nicht nachbilden). Stufe 1 zeigt R^2 0,224 mit zwoelf Merkmalen auf derselben Menge, ohne Pruefhaelfte.
- **Bau:** Spec-Feld je Seite mit den gefitteten Koeffizienten (Werte aus dem Fit-Artefakt, keine Handwerte); fehlt
  es, Bestand byte-identisch; Anker-Invarianz. Erst NACH Abschluss des Baus von S/Z-d (dieselben Engine-Stellen).
- **Arena:** Kennung g2-b107sN, Tags t56 / t57, Arena-Seeds 20261371 / 20261372 (gepaart mit S, Z-d, E+), Seite A Z
  (g2-b90sN), sonst Bauform wie oben. Kosten je Suche mitmessen (Erwartung, HERLEITUNG: wie Einpass).
- **Lesart (vorab):** T etwa gleich Z (KI der Margin schliesst 0 ein): der Nutzen des zweiten Passes ist zum Preis
  von Einpass zu haben. T deutlich unter Z und etwa auf Einpass-Niveau (Plan S, -1,28): die lineare Korrektur trifft
  den Mechanismus nicht. Dazwischen: beschreiben. Zusammen mit S gelesen: verliert S gegen Z UND haelt T mit, ist der
  Tempo-Bonus der Kern.
- **Lauf** nur auf Wort des Nutzers.

**par.12b Stufe 2, Bau (2026-12-13, VOR dem Lauf).** Commit `5c78718f`: Spec-Felder `two_pass_symmetric` und
`two_pass_max_depth` (fehlen = Bestand), Specs g2-b104/b105/b106 je Seed, Kette `tools/chains/entity_g3_two_pass_arms.ps1`;
Wheel neu, Anker-Drift GRUEN (1.763 Schritte). Tiefe fuer Z-d = Spielerwechsel auf dem Pfad ab Wurzel (Wurzelkind 1;
Kuppelwahl, Rotation, Zufallsknoten zaehlen nicht); die Wurzel selbst rechnet immer zwei Paesse.
**f gemessen** (`tools/probes/two_pass_arm_cost_probe.py`, Artefakt `evaluations/artifacts/two_pass_arm_cost.json`;
n = 600 Drafting-Suchen je Netz-Seed, Einheit s Wanduhr je Suche, 14 Threads, 3 Wiederholungen, exklusiv):
Einpass/Z bei f 1,0 = 0,602 / 0,589, bei f 1,7 = 0,968 / 0,983, bei f 1,8 = 1,017 / 1,016 -> **f = 1,8** (beide Seeds),
E+-Budgets main 1.017, rotation 115, moon_order 173, stack_sub 360, slot_only 720, `r5_net_sims` 720, `--sims-b` 720.
Kosten gegen Z: S 1,038 / 1,052, Z-d 0,743 / 0,796. (In dieser Messung kostet Z das 1,66- bis 1,70-fache von Einpass,
in par.12a das 1,40- bis 1,54-fache; andere Threadzahl und Wiederholungen, dieselben Stellungen.) Smoke 3 Paare je Arm,
Specs je Seite im Artefakt bestaetigt. Abweichung: `two_pass_*` zusammen mit `round_transition_leaf` 1 ist ein
harter Fehler (Variante-B-Blatt kennt weder Mittelung noch Tiefe).

**par.12b Stufe 2, ERGEBNIS (2026-12-14).** Gelaufen auf der zweiten Maschine, Artefakte
`evaluations/artifacts/two_pass_arms_t5N_*` (24 Dateien, hashgleich geholt). Seite A Z (g2-b90sN), Seite B der Arm,
Netz beider Seiten g2-b87sN Leaf Eu, nativ, @400 (E+ 720), Arena-Seeds 20261371 / 20261372. Specs je Seite am Artefakt
geprueft: sie unterscheiden sich nur im Arm-Feld (E+: `single_pass_other_val` 1 plus Budgets mal 1,8). Grundmenge 200
Paare je Seed, Einheit Margin B minus A in Punkten je Partie, SE aus 40 Bloecken a 5 Paare je Seed, gepoolt 80 Bloecke
(nachgerechnet aus `per_pair_scores`, Verfahren `tools/probes/towers_arena_block_summary.py`):

| Arm | Seed 1 | Seed 2 | gepoolt | z | KI 95 % |
| --- | --- | --- | --- | --- | --- |
| S symmetrisch (t50/t51) | +5,78 (z 6,80) | +4,88 (z 6,40) | **+5,33** | 9,36 | [+4,22; +6,45] |
| Z-d nur oben (t52/t53) | -1,85 (z -1,99) | -2,05 (z -2,31) | **-1,95** | -3,06 | [-3,20; -0,70] |
| E+ gleiche Rechenzeit (t54/t55) | +1,67 (z 2,21) | +1,50 (z 1,48) | **+1,59** | 2,52 | [+0,35; +2,82] |

Je Runde (Netto aus `_rounds.json`, Seed 1 / Seed 2): S traegt in R3-R5 (R3 +1,38 / +1,11, R4 +1,28 / +2,30,
R5 +1,49 / +0,40); Z-d verliert in R1-R3 (R2 -1,27 / -0,77); E+ gewinnt in R4/R5 (R4 +0,85 / +1,06) und gibt in R2/R3
leicht ab. Wanduhr je Partie (14 Threads, drueben, Nebenlast UNGEPRUEFT): S 5,55 / 5,55 s, Z-d 4,85 / 4,90 s,
E+ 5,91 / 5,94 s.

Sechs Standard-Kennzahlen (2026-12-14 gelesen; `_columns.json` je Seite n = 400 Bretter, Replay 400/400, 0 divergiert;
`_plate_points.json` gepaart ueber 200 Paare; Einheit Punkte bzw. Stueck je Partie, B minus A, Seed 1 / Seed 2):

| Kennzahl | S | Z-d | E+ |
| --- | --- | --- | --- |
| Eigene Punkte | +5,78 / +4,89 | -1,85 / -2,05 | +1,67 / +1,50 |
| davon Tiling-Punkte | +3,21 / +3,35 (KI ohne 0) | -0,06 / -0,49 | +1,59 / +1,58 (KI ohne 0) |
| davon Strafleiste (weniger Strafe) | +1,82 / +0,63 | -0,10 / -0,61 | +2,06 / +1,39 (KI ohne 0) |
| davon Plattenpunkte gesamt | +0,84 / +0,72 | +0,48 / +0,20 | +0,69 / +0,60 |
| volle Spalten | +0,080 / +0,052 | +0,017 / +0,082 | -0,015 / -0,060 |
| Spalten >= 4 / >= 3 | +0,17 / +0,11, +0,09 / +0,17 | 0,00 / -0,11, -0,11 / -0,15 | -0,02 / +0,12, -0,04 / +0,12 |
| Reihenfuellung (Summe) | +0,48 / +0,49 | -0,31 / -0,47 | -0,23 / +0,05 |
| Margin zum Gegner | +11,56 / +9,77 (Seitenmargin, = 2 x Punkte-Differenz) | -3,70 / -4,10 | +3,34 / +3,00 |

Plattenpunkte je Kriterium (B minus A, Mittel je Brett): groesster Posten in allen Armen Spezialfelder (S +1,74 /
+0,74, Z-d +1,12 / +0,91, E+ +2,70 / +1,10); die uebrigen Kriterien je unter 1 Punkt und ohne gemeinsames Vorzeichen
ueber die Seeds, ausser Vertikal bei S Seed 1 (+1,04). Lesung: S gewinnt vor allem ueber das Tiling (rund 60 % des
Vorsprungs, in beiden Seeds gleich) und weniger Strafe, dazu leicht mehr Spalten und Reihenfuellung; E+ gewinnt fast
nur ueber weniger Strafe und Tiling, ohne mehr Spalten; Z-d verliert breit ueber Reihen und Spalten.

**Lesart nach der Vorab-Festlegung (beschreibend):** S liegt nicht "etwa gleich Z", sondern weit darueber: der
Vorteil von Z gegen Einpass kommt aus der zweiten SICHT, und der Optimismus-Bonus von Z KOSTET (S ist Z ohne Bonus).
Das ist der groesste gemessene Arm-Effekt der Entity-Linie (zum Vergleich g2-b87 +1,62). Z-d: KI-Untergrenze -3,20,
unter -1 Punkt, Kostenweg NICHT tragfaehig. E+ liegt ueber Z: Einpass mit 1,8-fachen Sims ist bei gleicher Rechenzeit
mindestens gleichwertig. Ein Verdikt fuer die Suche und die Erzeugung g4 trifft der Nutzer. Folge fuer laufende
Messungen: Plan T (par.12) spielt beide Seiten in Z; der Vergleich der Netze bleibt in sich gueltig, das absolute
Niveau aber liegt unter dem, was S erreicht (HERLEITUNG).

## par.13 Plan T: Zwischenstand Trainings-Seed 1 (2026-12-14), Verdikt erst mit Seed 2

Arenen t34-t41, zwei Paesse auf beiden Seiten, je Zelle zwei Arena-Seeds (20261351/20261352) zu 200 Paaren, Seite A
Erzeuger g2-b87s1, Seite B Kandidat. Auswertung `tools/probes/plan_t_factorial_summary.py --seeds 1` (Commits
`33922650`, `6353cc76`), Artefakt `evaluations/artifacts/plan_t_factorial_summary_s1.json`; Haupteffekte vom
Koordinator unabhaengig nachgerechnet, gleich auf zwei Stellen. Grundmenge Paare je Zelle (400, 80 Bloecke zu 5),
Einheit Punkte je Partie B minus A. Kette Wanduhr 64.677 s fuer 16 Arenen, GEBREMST (Trainings daneben).

| Zelle | A C D E | Margin | SE | z | Punkte A / B |
| --- | --- | --- | --- | --- | --- |
| b01 | 0 0 0 0 | +5,07 | 0,65 | 7,8 | 58,8 / 63,8 |
| b02 | 1 0 0 1 | +9,35 | 0,66 | 14,2 | 57,5 / 66,8 |
| b03 | 0 1 0 1 | +6,23 | 0,61 | 10,2 | 58,0 / 64,3 |
| b04 | 1 1 0 0 | +8,57 | 0,59 | 14,6 | 57,9 / 66,5 |
| b05 | 0 0 1 1 | +4,24 | 0,72 | 5,9 | 58,0 / 62,3 |
| b06 | 1 0 1 0 | +9,42 | 0,73 | 13,0 | 57,1 / 66,5 |
| b07 | 0 1 1 0 | +6,27 | 0,83 | 7,5 | 58,4 / 64,7 |
| b08 | 1 1 1 1 | +10,67 | 0,62 | 17,1 | 56,4 / 67,1 |

Haupteffekte (Mittel vier "an" minus vier "aus"), SE aus Block-SE (se_block) bzw. gepaartem Kontrast je Block:

| Faktor | Effekt | z (se_block) | z (gepaart) | Lesung nur Seed 1 |
| --- | --- | --- | --- | --- |
| A Fenster 52.000 | +4,05 | 8,42 | 8,32 | traegt |
| C Form-Ziel | +0,91 | 1,90 | 1,71 | nicht nachgewiesen, nahe an der Schwelle |
| D Chip-Gedaechtnis | +0,34 | 0,71 | 0,66 | kein Verlust; Standard ab g4 ohnehin entschieden (Nutzer 2026-12-14: Korrektheit) |
| E Weight Decay | +0,29 | 0,59 | 0,76 | nicht nachgewiesen |

Vermengte Paare AC=DE -0,68, AD=CE +0,74, AE=CD +0,73, alle |z| unter 1,7.

- **Vorlaeufig:** die Seed-Streuung (par.6 "Fehler in Plan T") ist mit einem Trainings-Seed nicht schaetzbar; das
  Verdikt faellt mit Seed 2 (zweite Maschine, Start nur auf Wort des Nutzers). Auslegungsfrage fuer dann: par.6 sagt
  "Block-SE PLUS Seed-Streuung"; die Seed-Differenz enthaelt das Block-Rauschen schon (Skript fuehrt beide Varianten,
  `se_seed` und `se_registriert`).
- **Was A misst:** alle Zellen trainieren 4 Epochen (`cli_args` der Manifeste g3-b01s1 / g3-b02s1: `epochs` 4,
  `lr_t_max` 12), die 52.000er-Zellen also rund doppelt so viele Schritte (HERLEITUNG, Schrittzahl nicht gezaehlt).
  A ist "mehr Daten plus mehr Schritte", nicht Vielfalt allein.
- **Kennzahlen, Effekt A** (auf B minus A): Strafleiste -0,65, volle Spalten +0,09, volle Zeilen +0,05, Plattenpunkte
  Spezialfelder +1,19 / Vertikale +0,58 / Ecken +0,27 / Mehrfarbige Felder -0,26; Netto je Runde R1 -0,36, R2 +0,31,
  R3 +1,17, R4 +1,79, R5 +0,33. Der Gewinn sitzt in R3/R4 und bei den Spezialfeldern.

## par.13a Plan T: VERDIKT mit beiden Trainings-Seeds (2026-12-15)

Arenen Seed 2 (t42-t49) auf der zweiten Maschine, Status dort "fertig 2026-12-15T01:57:42"; 64 Arena-Dateien plus
Smoke nach `evaluations/artifacts/` geholt, 65/65 hashgleich zur Freigabe (Liste `data/g3_plan_t_arena_s2_fetched.sha256`;
die Pruefsummen VOR dem Start drueben sind nicht belegt). Auswertung `plan_t_factorial_summary.py --seeds 1,2`, Artefakt
`plan_t_factorial_summary_s12.json`; Haupteffekte vom Koordinator am Artefakt nachgelesen. Grundmenge 16 Arenen zu 200
Paaren, Bloecke zu 5 Paaren, 160 je Zelle gepoolt; Einheit Punkte je Partie B minus A (A = g2-b87sN).

**Fehler nach par.6** ("Block-SE PLUS Seed-Streuung") ist `se_registriert` (0,48); das Verdikt ist unter allen vier
gefuehrten Varianten (se_block 0,33, se_tau 0,44, se_seed 0,36, se_registriert) dasselbe.

| Faktor | Effekt | z (se_registriert) | z (se_block) | s1 / s2 | Verdikt |
| --- | --- | --- | --- | --- | --- |
| A Fenster 52.000 | +4,36 | 9,00 | 13,3 | +4,05 / +4,66 | TRAEGT |
| C Form-Ziel | +0,55 | 1,13 | 1,67 | +0,91 / +0,18 | kein Effekt nachgewiesen |
| D Chip-Gedaechtnis | -0,06 | -0,13 | -0,19 | +0,34 / -0,47 | kein Verlust (umgekehrte Beweislast erfuellt); Standard ab g4 |
| E Weight Decay | +0,28 | 0,59 | 0,87 | +0,29 / +0,28 | kein Effekt nachgewiesen |

Vermengte Paare AC=DE -0,22, AD=CE +0,27, AE=CD +0,41, alle |z| unter 1. Zellen gepoolt (Margin, z): b01 +5,00,
b02 +9,59, b03 +5,63, b04 +9,22, b05 +4,54, b06 +9,09, b07 +5,43, **b08 +10,12 (z 24,9), beste Zelle**; alle vier
52.000er-Zellen liegen zwischen +9,1 und +10,1, alle vier 26.000er zwischen +4,5 und +5,6.

- **C faellt gegenueber Seed 1 ab** (+0,91 auf +0,18): die Seed-1-Naehe zur Schwelle war Seed-Rauschen.
- **Kennzahlen, Effekt A gepoolt** (B minus A): Strafleiste -0,46, volle Spalten +0,13, Spalten >= 4 +0,06, volle
  Zeilen +0,05, Plattenpunkte Spezialfelder +1,21 / Vertikale +1,06 / Ecken +0,34; das Bild aus Seed 1 (par.13) haelt.
- **Laufzeit:** Summe der 16 Arena-Wanduhren Seed 2 52.127 s, Ketten-Status drueben 16.374 s; passt NICHT
  (vermutlich zaehlt der Status ab dem letzten Wiederanlauf, ungeprueft). t42-t45 laufen mit 9,4-13,1 s je Partie
  etwa doppelt so lang wie t46-t49 (5,7-6,8 s), Ursache aus den Artefakten nicht belegt.
- **Folgen:** A (52.000) geht als Fenster in g4 (Nutzer 2026-12-14: *"schaut also nach 52k spielen aus"*); C und E
  NICHT als Standard; D ohnehin gesetzt. Der Abschluss nach par.6 (beste Zelle b08 mit bester Plan-S-Spec gegen
  `tessa_live`) und die Bestaetigungs-Arena des g4-Pakets (`PREREG_entity_g4_experiment_plan.md` par.9) laufen nur auf
  Wort des Nutzers.


### par.13b Abschluss b08 gegen tessa_live OBSOLET (Nutzer 2026-12-15)

Der Abschluss nach par.6 (beste Zelle g3-b08 mit bester Plan-S-Spec gegen `tessa_live`, par.13a "Folgen") entfaellt.
Nutzer 2026-12-15 auf die Frage, ob ihn die Tessa-Arena von g3-b06 erledigt: *"nein ist obsolet."* Die Standortbestimmung
gegen Tessa liefert `PREREG_entity_g4_experiment_plan.md` par.9a-1 (g3-b06, das g4-Paket ohne Kopf-Ast: +11,83 je
Partie, z 20,0); g3-b08 traegt zusaetzlich C und E, die nicht Standard werden (par.13a).

## par.14 Verdikt und Abschluss (2026-12-20, Generationswechsel g3 -> g4)

**ENTSCHIEDEN** (Nutzer 2026-12-20: *"Ja, beide schließen"*). Plan T: das Fenster 52.000 traegt (+4,36 je Partie,
z 9,0, beide Seeds), C, D und E nicht (par.13a). Plan S: der zweite Pass S traegt (+5,33, z 9,4, par.12b), Einpass
verliert (par.12). Beides ist umgesetzt: die g4-Erzeugung spielt S ausser in der Ausflug-Klasse und das g4-Fenster
hat 52.000 Partien (`PREREG_entity_g4_experiment_plan.md` par.11d Nr. 5 und 6). Der letzte OFFEN-Punkt dieser Datei
(Lagebericht g3 und Generationswechsel vor dem g4-Self-Play) ist erledigt: Lagebericht `tools/chains/entity_gap_report_g3.md`,
Wechsel `archive/history.md`, Kapitel "Generationswechsel g3 -> g4". Der Abschluss b08 gegen `tessa_live` ist
obsolet (par.13b). Offene Fragen der Folgegeneration stehen im g4-Plan.
