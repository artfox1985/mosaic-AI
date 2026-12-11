# Mosaic-AI – Status

**Pflegeregel:** wer einen Befund erzeugt, traegt ihn im selben Zug hier nach, prueft, ob ein anderer Abschnitt dadurch
falsch wird, und greppt nach den Konsumenten (CLAUDE.md, Rueckwaerts-Pruefung). **Kurz und aktuell (Nutzer 2026-12-02):**
hier steht nur der Stand; Herleitungen und Zahlen in den Preregs, Erledigtes in `../archive/history.md`. Prozesswissen
in `../docs/` (`generation_loop.md`, `promotion_checklist.md`, `working_rules.md`, `pitfalls.md`, `measured_runtimes.md`,
`architecture_reference.md`, `engine_manual.md`).

---

## 0. UEBERGABE 2026-12-08 abends (Sitzungswechsel per /mosaic-handover; Wert-Kopf-Programm am gemeinsamen Netz)

**LAEUFT auf der Hauptmaschine: NICHTS.** Der Nutzer braucht die Maschine (2026-12-08: *"halte bei naechster
gelegenheit an, ich brauch die maschine."*); alle Laeufe sind gestoppt. **Nichts von selbst starten**, auch keinen
Build und keine Sonde, bis der Nutzer die Maschine freigibt.

**LAEUFT auf der zweiten Maschine (Angaben der Verbindungssitzung, hier nicht nachgerechnet):** Teil 2 von
`tools/chains/entity_g2_block_arms_remote.md`, Arena t13 (g2-b76 gegen g2-b28). Gemeldet: t11 g2-b74 gepoolt -0,51
Punkte (SE 0,60, z -0,85) OFFEN; t12 g2-b75 -1,05 (SE 0,58, z -1,79) OFFEN, t12 auffaellig langsam (12 bis 16 s je
Partie, Ursache offen). Danach liegt als naechster Auftrag bereit: `tools/chains/entity_g2_b87_arena_remote.md`
(Arena t17, g2-b87 gegen g2-b28, beide Seeds; nur Arena, kein Bau). g2-b77 / t14 ist GESCHLOSSEN ohne Lauf (Nutzer 2026-12-08,
`PREREG_entity_round_result_heads.md` par.10). Nachtrag: t11 bis t13 sind NACHGERECHNET und
eingetragen (par.10: g2-b74 -0,51 OFFEN, g2-b75 -1,05 OFFEN, g2-b76 -1,13 z -2,11 VERLIERT). **t17 ist GELAUFEN und
nachgerechnet (par.11): g2-b87 TRAEGT gepoolt, +1,34 Punkte je Partie (SE 0,56, z 2,39, 80 Bloecke), aber nur ueber
Seed 2 (+2,55, z 3,58; Seed 1 +0,13, z 0,16); Runde 1 in beiden Seeds positiv, Runde 5 in beiden negativ (nicht
signifikant).** Zugvergleich K8a: A gegen B 0,228 / 0,236 gegen Rauschboden 0,200 / 0,168 (Anteil von 500
Stellungen je Seed). **FOLGE (Nutzer 2026-12-08): dritter Seed, registriert in par.12, nichts gelaufen:** g2-b25s3,
g2-b28s3, g2-b87s3, Arena t18 auf der zweiten Maschine (`tools/chains/entity_g2_b87_seed3_remote.md`); traegt
g2-b87 gepoolt ueber drei Seeds (120 Bloecke, z >= 2), wird es die neue Form der Rundenbloecke. Achtung: die Latte
liegt niedrig, schon rund +0,1 Punkte in Seed 3 reichen (Herleitung, par.12). Die Zweitmaschine hat den
Abschnitt 6 der Anweisung (Fast-Forward, Stufe 2 / 3, g2-b07) laut Nutzer inzwischen in der Kette laufen (hier
nicht nachgeprueft). Aufgaben 3
und 4 unten sind ERLEDIGT.

**ERGEBNISSE 2026-12-10 (zweite Maschine fertig, alles nachgerechnet):**
(1) **g2-b87 TRAEGT gepoolt ueber drei Seeds:** +1,62 Punkte je Partie (SE 0,48, z 3,34, 120 Bloecke); Seed 3 /
Arena t18 allein +2,17 (z 2,34). Nach der Nutzer-Regel ist g2-b87 die neue Form der Rundenbloecke
(`PREREG_entity_round_result_heads.md` par.12); was das fuer Ketten und Arena-Referenz heisst, ist NICHT entschieden.
(2) **t15 / t16: kein Unterschied zu g2-b28:** g2-b84 -0,10 (z -0,16), g2-b85 +0,08 (z 0,10), je 80 Bloecke
(`PREREG_entity_brier_minimum_teacher.md` par.11); die Linie g2-b81 bis g2-b86 ist GESCHLOSSEN (Nutzer
2026-12-10: *"Ja, schließen"*), Stauchung und Kalibrierung an g2-b84 / g2-b85 entfallen.
(2a) **Seed-Streuung (`PREREG_arena_seed_variance.md`, Nachmessung an 26 Arenen):** die gepoolten SE der Arenen
enthalten keinen Anteil fuer die Streuung zwischen Trainings-Seeds. Sie ist klein und haengt fast ganz an w4 (ohne
w4 tau^2 0,07, Bauform gegen g2-b28 0,34). Mit 0,34 halten g2-b87 ueber drei Seeds (z 2,74), t6, t9; t5, t13 und t17
allein fallen unter z 2. Ob die Arena-Regel einen Seed-Anteil bekommt: Nutzer-Entscheid.
(3) **g2-b07 ABGESCHLOSSEN (Nutzer 2026-12-10), Lesung: nicht aufloesbar.** Brier R3 bis R5 auf dem Tessa-Val-Satz, g2-b07 minus g2-b01:
+0,0008 [-0,0003; +0,0020] / +0,0002 [-0,0013; +0,0018] (n = 178.308 Zeilen, zwei Seeds); kein A1, keine Arena
(`PREREG_entity_g3_window.md` par.11 A, ERGEBNIS). Die Arena g2-b28 gegen Tessa steht in (4).
(4) **Lagebericht g2** (`/mosaic-generation-gap-report`, 2026-12-10): `tools/chains/entity_gap_report_g2.md`. Dort
nachgerechnet: g2-b28 gegen `tessa_live` gepoolt +2,69 Punkte je Partie (z 3,81, 80 Bloecke), Block-z der Siegquote
1,93 / 3,02 / gepoolt 3,25; die Zahlenbedingung "Tessa geschlagen" (Stammdatei par.7) ist fuer g2-b28s2 erfuellt,
in keiner Prereg registriert. **Promotion: vorerst NICHT** (Nutzer 2026-12-10: *"machen wir noch nicht"*); die
Erzeugerwahl bleibt Nutzer-Entscheid (Bericht Abschnitt 8).
(5) **LAEUFT auf der zweiten Maschine** (Nutzer 2026-12-10 abends; Stand nicht von hier geprueft): g2-b87 gegen `tessa_live`, zwei Seeds
zu je 200 Paaren fester Laenge (dritter nur, wenn es nicht klar ist, Nutzer), DANACH der Fortschritts-Lauf g2-b87 gegen g1-b58 (Seed 1 und 2, Bauform g2-Fenster
par.9), Auftrag `tools/chains/entity_g2_b87_tessa_remote.md`.
(6) **Record-Felder K3 GEBAUT 2026-12-10** (Nutzer: *"Jetzt bauen, mit Ausflug"*): `deviation` (Abweichstelle von
Weg C bzw. des Ausflugs, mit `rel` je Record), `excursion_branch` und `excursion_branch_site`; Belege
`PREREG_entity_deviation_excursion_benefit.md` par.9 (Probepartien aus dem g2-Rezept, Anker-Drift GRUEN, Lib-Suite
1.015 gruen). Wheel der Hauptmaschine neu (Zwischenstand, siehe unten); die zweite Maschine bleibt auf `f93cfbe4` und traegt die Felder
NICHT. Dazu am selben Tag `game_seed` (jeder Record) und `search_seed` (Drafting-Records) fuer K8b (Nutzer: *"Ja, mit
einbauen"*, g3 par.7). Installiert jetzt das Wheel sha256 `DC9CEB40...7073A0`. Pflicht vor der g3-Erzeugung: das
Erzeuger-Wheel traegt alle Felder, Zaehlung am Probe-Chunk (g3 par.2 Nr. 3 und Nr. 5).
Die folgenden Absaetze zu Stufe 2 und zur Reihenfolge drueben sind damit Verlauf, kein Stand.

**ERGEBNIS STUFE 2 (2026-12-09, zweite Maschine, Standwahl nachgerechnet; `PREREG_entity_brier_minimum_teacher.md`
par.10):** in drei von vier Laeufen haelt KEINE Epoche die Brier-Schranke (R3 bis R5, Lehrer + 0,0005, n = 178.308
Val-Zeilen); zulaessig nur g2-b83s1_p (mu 0,5), gewaehlt Epoche 5. NUTZER 2026-12-09: *"offline ist es nichts wert. insbesondere
wenn die policy steigt. t15 und t16 laufen"*: die Schranke gilt nicht mehr, beide Arenen laufen mit beiden Seeds;
Basis je Lauf ist die Epoche mit der kleinsten `policy_val_loss` (g2-b82s1 ep6, g2-b82s2 ep4, g2-b83s1 ep5,
g2-b83s2 ep4; Nutzer: *"ja mach das"*, par.10). A1 braucht den Fix
`--base-epochs` aus `68a7bac3`. Reihenfolge drueben jetzt: g2-b07, A1 g2-b85s1,
t16 Seed 1, dritter Seed g2-b87 (Vorspulen dafuer auf `be26f1cb`, NICHT spaeter: `arena_trends.csv` blockiert).
Die Kalibrierung plant auf g2-b84 / g2-b85 nichts ein.

**REIHENFOLGE DRUEBEN (Nutzer 2026-12-08: *"stufe 2/3 und b07 laeuft schon in der kette. danach kommt b87s3"*):**
Stufe 2 / 3 mit t15 / t16, dann g2-b07, DANACH der dritte Seed von g2-b87. Auf der Hauptmaschine laeuft Stufe 2
vorerst nicht (*"nur hier derweilen nicht"*). Der Neustart von g2-b82s1 drueben war NICHT freigegeben
(*"ich hab den neustart weder hier noch auf der zweitmaschine freigegeben"*; er stand als unbestaetigte Festlegung
des Koordinators in der Anweisung) und ist nachtraeglich hingenommen (Nutzer, uebermittelt von der
Verbindungssitzung: *"lass ihn durchlaufen."*); er laeuft seit 22:54 (aus Dateizeiten). Den Klon drueben erst NACH Ende der laufenden Kette auf `be26f1cb`
ziehen: der Commit aendert `entity_g2_towers_a1_arena.ps1`, das t15 / t16 benutzen.

**BEREIT fuer die zweite Maschine (2026-12-08 nachts vorbereitet, hier NICHTS gelaufen, alles uncommittet; Nutzer:
*"mach stufe 2 und g2-b07 bereit fuer die zweitmaschine"*, dann Stufe 3 und Arenen dazu):** Reihenfolge nach t17:
(1) `tools/chains/entity_g2_stage2_stage3_remote.md`: Stufe 2 beider Seeds (g2-b82 / g2-b83, Seed 1 samt g2-b82s1
VON VORN), Standwahl, Stufe 3 (neue Kette `tools/chains/entity_g2_stage3_a1.ps1`, ungelaufen), Arenen t15 / t16;
(2) `tools/chains/entity_g2_b07_remote.md`: g2-b07 beide Seeds, nur Training (Werkzeug
`tools/build_window_entity_g2_b07.py`, Rezept `models/entity_g2_b07.recipe.json`, beide ungelaufen). Vorbedingung
drueben: der Klon enthaelt `01c7e0b5` (bringt der Nutzer hinueber, die Anweisungen tragen keinen Schritt dafuer),
Wheel bleibt `f93cfbe4`. Festlegungen dazu in `PREREG_entity_brier_minimum_teacher.md` par.9 und
`PREREG_entity_g3_window.md` par.11 A. Aufgabe 2 unten (Fortsetzen von g2-b82s1 hier) ENTFAELLT damit, solange der
Nutzer nicht widerspricht; Aufgabe 1 (Resume-Bau) ist seit 2026-12-09 gebaut. Offen fuer den Nutzer: was mit den
vier abgebrochenen Staenden `models/alphazero_g2-b82s1_p_ep1..4.pth` und `_resume.pth` hier geschieht, bevor die
gleichnamigen Staende der zweiten Maschine geholt werden.

**GESTOPPT, mit Stand (gezaehlt an den Dateien unter `models/`):**
- g2-b82s1_p (Stufe 2, mu 0,0, Verlust ueber die ganze Lehrer-Verteilung): 4 von 6 Epochen, Staende `_ep1` bis
  `_ep4` plus `_resume.pth`. g2-b83s1_p und Stufe 2 von Seed 2 (Start g2-b81s2_p_ep3) sind nicht gestartet.
- g2-b86s2_p (Nebenarm kleine Lernrate): abgebrochen, Staende `_ep1` bis `_ep3`. Seed 1 ist fertig und NICHT BESSER
  als g2-b81 (`PREREG_entity_brier_minimum_teacher.md` par.7); Seed 2 ist nur noch ein Nachtrag.

**ERSTE AUFGABEN DER NEUEN SITZUNG (in dieser Reihenfolge; alles mit Rechenlast erst nach Freigabe der Maschine):**
1. **ERLEDIGT 2026-12-09 (Sperre entfernt, Test `test_resume_continues_offset_plan`, 71 + 13 Tests OK; ein echter
   Lauf mit `--resume` steht aus, `PREREG_entity_brier_minimum_teacher.md` par.9): Fortsetzen von Stufe 2 moeglich
   machen (Baufehler der alten Sitzung).** `--resume` zusammen mit
   `--lr-schedule-start-epoch` wird abgelehnt (`lr_schedule_start_epoch_error`, train.py:839-841); ohne das Flag
   bricht `check_resume_fingerprint` ab (train.py:1917), weil der Knopf im Fingerabdruck steht (train.py:2227-2228,
   3623). Der Resume-Stand traegt den Plan-Zustand (`lr_scheduler_state`, train.py:4174, geladen 3684-3685). Bau:
   Sperre aufheben, Test fuer die Reihenfolge Optimierer- / Plan-Zustand; UNGEPRUEFT ist, ob der `full`-Verlust unter
   Resume bitgleich weiterlaeuft. Zeilennummern vor dem Bau neu greppen. Bauvorlage:
   `PREREG_entity_brier_minimum_teacher.md` par.8 / par.9.
2. **g2-b82s1_p fortsetzen** (Epochen 5 und 6), dann g2-b83s1_p, dann Seed 2:
   `& .\tools\chains\entity_g2_b82_b83_stage2.ps1 -Seed 2 -StartEpoch 3`. Die Kette bricht ab, wenn schon Staende
   liegen; fuer die Fortsetzung von g2-b82s1 also den Befehl aus `-DryRun` mit `--resume` von Hand fahren. Kosten
   gemessen, GEBREMST: rund 34 min je Epoche. Danach Stufe 3 (g2-b84 / g2-b85, A1) und Arenen t15 / t16 gegen
   g2-b28 (Prereg par.3 bis par.5).
3. **t11 / t12 selbst nachrechnen** (`python -X utf8 tools/probes/towers_arena_block_summary.py t11 g2-b74`, ebenso
   t12 g2-b75; die Artefakte `towers_a1_t11_*`, `towers_a1_t12_*` liegen hier) und in
   `PREREG_entity_round_result_heads.md` par.10 eintragen, Kopf und Index nachziehen; t13 und t17 nach Eingang
   ebenso (Holen aus der Freigabe der zweiten Maschine nur auf ausdrueckliche Nutzer-Anweisung, nur lesend).
4. **Stand nachziehen** in `PREREG_entity_brier_minimum_teacher.md` par.9: g2-b82s1 nach Epoche 4 gestoppt
   (Wert-Brier eigener Val-Satz je Epoche 0,1849 / nicht gelesen / 0,1854 / 0,1850, Lehrer 0,18475), Resume-Befund,
   g2-b86s2 abgebrochen; dazu, dass die registrierte "Verlaengerung um eine Epoche" nicht ausfuehrbar ist
   (train.py entfernt den Resume-Stand am regulaeren Laufende).

**Versuchsplan g3 (2026-12-10, seit 2026-12-11 eigene Prereg `PREREG_entity_g3_experiment_plan.md`; nichts gebaut, nichts gelaufen):** ein Lauf ist
eine Zelle mit 2 Seeds (Nutzer 2026-12-10, auch in `CLAUDE.md`). Plan T 2^(4-1) (Fenster 26.000 / 52.000, Form-Ziel aus
der Suche, Chip-Gedaechtnis, Weight Decay 1e-4 (AdamW) als Arm gegen den Verfall des Werts, nicht gebaut; g3-b01 bis g3-b08, je s1 / s2, 16 Trainings; Arenen ungestaucht gegen g2-b87) und Plan
S 2^(4-1) auf g2-b87 VOR der Erzeugung (Stauchung, Einpass `single_pass_other_val`, Tree Reuse, Huellenprofil;
sieben gespielte Laeufe). Der Wert-Kopf-Schwerpunkt liegt in Plan S. Der Vortest V0 (g2-b88 / g2-b89, saubere
Partien) ist ZURUECKGEZOGEN: der Versatz haengt am zweiten Vorwaertspass, nicht am Rauschen
(`PREREG_entity_leaf_value_calibration.md` par.8.2). **Erzeuger von g3 sind g2-b87s1 und g2-b87s2 je zur Haelfte (Nutzer 2026-12-10,
par.11 E), jeder mit eigener Stauchung (par.9).** Chip-Gedaechtnis mit umgekehrter Beweislast: Standard ab g4, sofern es nicht verliert
(die Suche kennt die Multimenge der verdeckten Chips ohnehin, `net_mcts.rs:3099-3122`). Fit-Basis der Erzeuger-Stauchung per Regel:
Zwei-Pass-Fit nach par.9, Einpass-Fit nur, wenn die Faktoren getrennt liegen (par.8 dort). Fuenf Nutzer-Entscheide offen
(par.8 dort), keiner haelt den ersten Schritt auf.
Fensterentwurf g3 (par.13): 52.000 Partien, ALLE mit voller Suche und Policy-Ziel (Nutzer 2026-12-10); Aufteilung
g2-b87 40.000, g1-b58 8.000, Tessa 4.000 (neu erzeugt); offen Tessa-Anteil nach der Tessa-Arena, g1-b58 gegen den
Erzeuger als Sonden-Anteil, Maschinen, Namen (par.13.3), vorher Export mit Such-Momenten (par.13.4).
ERGEBNIS Fit-Partien g2-b87 (2026-12-11, je Seed und Pass-Einstellung 300 Partien, `PREREG_entity_g3_experiment_plan.md` par.9): Fit-Regel ergibt in
beiden Seeds den Zwei-Pass-Fit; Faktoren R2-R5 nahe 1 (Stauchung senkt den Fehler auf der Pruefhaelfte nicht), R1
instabil; der Versatz sitzt im Achsenabschnitt, mit Einpass R2-R5 -0,010 bis -0,024 (Intervalle ohne 0). Einpass
kostet 2,9-3,1 s je Partie gegen 4,7-5,0 s mit zwei Paessen. Stauchung des Erzeugers BLEIBT, Faktor A von Plan S ist jetzt M4 (Blattwert P(Sieg)), entschieden auf die Siegquote
(Nutzer 2026-12-11, par.5 / par.8 dort). Naechster Schritt par.9 Nr. 2 dort (Smoke Tree Reuse,
Huellenprofil, dann Plan S).
**Ast registriert 2026-12-11 (`PREREG_entity_g3_window.md` par.15; nichts gebaut, nichts gelaufen, ausserhalb von
Plan T und Plan S):** g3-b09 parametrischer Wert-Hauptkopf am gemeinsamen Netz mit Zwischenstaenden, g3-b10
Lehrerstufe ab dem Brier-Minimum nur, wenn der Wert nach der Regel par.15.3 verfaellt, g3-b11 Bloecke der
Zielquelle `d` darauf; je 2 Seeds, ein dritter bei Bedarf. Arena-Gegner OFFEN (Nutzer: kein Vergleich ueber
Generationen), dazu fuenf Punkte vor dem Bau (par.15.5: Bau des Kopfs, Export, Lehrer der `d`-Bloecke, mu, Regel).

**Preregs entflochten (2026-12-08):** die Stammdatei `PREREG_entity_g2_window.md` traegt nur noch das Fenster selbst;
was aus g2 offen ist, steht in `PREREG_entity_g3_window.md` par.11. Eigene Dateien: Brier-Minimum-Lehrer (g2-b81 bis
g2-b86), `PREREG_entity_dice_opening_class.md`, `PREREG_entity_root_win_p_blend.md`,
`PREREG_entity_g2_actor_critic.md`, `PREREG_entity_g2_input_package.md`. Hilfskopf-Frage verallgemeinert
(`PREREG_entity_aux_heads.md`, par.7 Vorschlag ohne Kennung), Tuerme-Prereg ENTSCHIEDEN. 30 Zeilen in 21 Dateien (grep "g2_window(.md)? par.5b"
ueber `tools/`, `engine/`, `train.py`, 2026-12-08) verweisen in Code und Ketten auf "g2_window par.5b" und loesen sich nur ueber die Zeiger in der Stammdatei auf.

**Freigaben und Verbote:** wie im Absatz "Freigaben und Verbote" der vorigen Uebergabe unten, dazu: die
Uebergabe-Notiz `evaluations/handover_value_head_program_20261207.md` liegt gestaged im Index und wartet auf einen
Nutzer-Entscheid (deshalb `git commit --only ... -- <Dateien>`); `tools/chains/entity_g2_b45_extra_local.ps1`,
`models/manifest_train_g2-b45*.json`, `tools/chains/entity_g2_block_arms_remote.md` und
`tools/chains/entity_g2_block_arms_report.md` gehoeren anderen Sitzungen; `PREREG_entity_net_tiling.md` und das
Netz-Tiling nicht anfassen; Wheel-Tausch nur nach Absprache, danach Anker-Invarianz; die zweite Maschine bleibt auf
Wheel `f93cfbe4` und Git-Stand `0946d3cb` bis hoechstens `128f8a61`. Naechste freie Kennungen: g3-b12 (g3-b09 bis g3-b11 = Ast par.15), g2-b91 (g2-b90s1 / s2 = gestauchte Erzeuger, Netz g2-b87sN plus Stauchung, `PREREG_entity_g3_experiment_plan.md` par.8; g2-b88 / g2-b89 = Vortest V0, zurueckgezogen und unbenutzt, `PREREG_entity_g3_experiment_plan.md` par.4), Arena-Tag t20 (t19 = Abnahme-Arena g2-b16 / S1, `PREREG_entity_net_tiling.md` par.4i-e; t18 = g2-b87 Seed 3).

**Offene Nutzer-Entscheide:** ob die g2-Stammdatei geschlossen wird (keine offene Frage steht mehr nur dort; die
Zeilen "Ohne eigene Nummer, aber Arbeit in g2" tragen noch keine Stand-Vermerke); ob die Uebergabe-Notiz vom
2026-12-07 ins Repo soll; Freigabe des Netz-Tilings; ein Arm fuer die Hilfskoepfe am gemeinsamen Netz
(`PREREG_entity_aux_heads.md` par.7); ob die Stauchung auch in der Promotions-Arena gilt
(`PREREG_entity_g3_window.md` par.9).

## 0a. VORIGE UEBERGABE 2026-12-07 vormittags (Wert-Kopf-Programm an den Tuermen; LAEUFT-Angaben dort UEBERHOLT)

**LAEUFT (Start 2026-12-07 16:51, Nutzer: *"starte g2-b65 und g2-b44"*):** Training in EINEM Terminal-Tab, der Reihe
nach `entity_g2_value_arms.ps1 -Arm b44a`, `-Arm b44b`, `-Arm b65` (je 2 Seeds, je Arm erst Training, dann
Val-Auswertung). GPU belegt; daneben ist EIN CPU-Lauf erlaubt, aber kein A1 (Speicher). Der Start mit offener Basis
und warmem 512er Kopf LAEUFT (g2-b44as1: Wert-Fusion 512/512, Start 'copy', Wert-Turm 1,5e-05, Basis 1,5e-06,
Cosine-T_max 12; Manifest `models/manifest_train_g2-b44as1_20261207_165121.json` weicht in `cli_args` vom Bezug
`manifest_train_g2-b35s1_p2row_20261205_020522.json` nur in `lr`, `name` und den zwei Basis-Knoepfen ab, env gleich).
Fertig, wenn `evaluations/artifacts/towers_val_eval_g2-b65s2.json` liegt. Nach einem Abbruch: denselben Arm mit
`-Seeds` und `-Step` neu starten (Kettenkopf), ein Zwischenstand wird mit `--resume` fortgesetzt.
**FERTIG (19:54): Arena t5 (A1 gegen ohne A1): A1 TRAEGT im Spiel, gepoolt +1,52 Punkte Margin je Partie (z +2,28,
80 Bloecke; Seed 1 +1,88 z 2,38, Seed 2 +1,17 z 1,08).** Je Runde einzeln signifikant nur R1 von Seed 1. K8a vorab:
Bloecke aendern den Zug an 13 bis 17 Prozent der Stellungen. `PREREG_entity_round_result_heads.md` par.9.1. Der
CPU-Platz neben dem Training ist frei; Arena w7 ist FERTIG (Ergebnis unten, "Kalibrierungs-Arena g2-b66 / w7").
**IM BAU (Subagent, eigener Worktree, nicht im Hauptordner):** warmer Start fuer den parametrischen Wertkopf
(Nutzer 2026-12-07: *"dann lass es bauen fuer den warmstart"*); Kennung und Registrierung stehen aus.

**FERTIG (2026-12-08, Zweitmaschine): Arena t7, g2-b68 (Urform, Basis OFFEN, A1) gegen g2-b28: OFFEN bei +0,87
Punkten Margin je Partie (SE 0,72, z +1,21, 80 Bloecke; Seed 1 +0,66, Seed 2 +1,09).** Erster Tuerme-Stand, der
gegen g2-b28 nicht verliert; gegen t6 (Basis eingefroren, -1,52) sind das +2,39 Punkte (Herleitung, ungepaart,
z rund 2,5). K8a trennt die zwei Staende nicht (0,53 / 0,48 gegen 0,51 / 0,50). Tuerme-Prereg par.10,
"ERGEBNIS t7".

**NUTZER-ENTSCHEIDE 2026-12-08 (Nacht):** g2-b45 laeuft auf der URFORM (Klasse `phase2_b45` = g2-b65 plus
Wert-Block; Tuerme-Prereg par.5c), als naechster Auftrag der zweiten Maschine nach g2-b68 / t7
(`tools/chains/entity_g2_b45_remote.md`, nur Training und Val-Auswertung). Hilfskopf-Gewichte: gelernt nach
Kendall (`PREREG_entity_aux_heads.md` par.4). g2-b63 braucht keinen neuen Cache (Tuerme-Prereg par.5c,
"GEPRUEFT 2026-12-08"); seine Rezeptklasse fehlt noch. GEBAUT und am 2026-12-08 in den
Hauptarbeitsbaum uebernommen: native Inferenz des Wert-Blocks (`engine/src/entity_infer.rs`, Kennung
`mosaic.value_block`, Fixture `engine/tests/fixtures/towers_value_block_mini.onnx`) und das gemeinsame Cache-Feld
von g2-b49 `b` / g2-b62 samt Lehrer-Ausgang (`engine/py/margin_form_teacher.py`, `tools/round_block_forms.py`,
`train.py`). Geprueft: `cargo test --release` 1.007 bestanden, 90 Python-Tests der drei betroffenen Testdateien,
Wheel neu gebaut und installiert, Anker-Drift GRUEN (1.763 Schritte,
`evaluations/artifacts/anchor_drift_live_wheel_20261208.json`). NICHT geprueft: ein echter Trainingslauf mit
Lehrer-Form. Ein echter g2-b45-Stand besteht Export und Paritaet nativ (g2-b45e1s1 Epoche 2, n = 120 Zustaende). Der Netz-Tiling-Bau
liegt weiter nur im Worktree. Arena-Wanduhr: `--parallel-blocks` ist
exklusiv gemessen und VERWORFEN (K 1: 18,98 s je Partie, K 2: 25,53 s, je 40 Partien in der Bauform von w8 Seed 1;
`PREREG_arena_concurrent_board_calls.md` par.6), w8 laeuft auf dem Bestandspfad. Das Buendeln der Blattanfragen ueber Partien ist GESCHLOSSEN (Nutzer 2026-12-08; Inferenz-Anteil 0,88,
aber ein Sammel-Faden waere langsamer als fuenf gleichzeitige Partien, par.7).

**RICHTUNGSWECHSEL 2026-12-08 (Nutzer): ALLE TUERME-AESTE ZURUECKGESTELLT, g3 wird mit dem gemeinsamen Netz
geplant** (Tuerme-Prereg par.13; betrifft g2-b45 / g2-b71 / t8, g2-b44b, g2-b46, g2-b49, g2-b56, g2-b63 / g2-b64,
Hilfskoepfe g2-b59 bis g2-b61; die Anweisung `tools/chains/entity_g2_b71_remote.md` ist zurueckgezogen).
**ABGESCHLOSSEN 2026-12-08:** die Tuerme-Prereg steht auf ENTSCHIEDEN (`PREREG_entity_shared_base_towers.md` par.14,
Nutzer: *"PREREG_entity_shared_base_towers damit sind wir durch denk ich."*): kein Tuerme-Stand schlaegt g2-b28; die
zurueckgestellten Aeste bleiben zurueckgestellt, eine Wiederaufnahme braucht Nutzer-Entscheid und neue Prereg. Weiter
laeuft das Nachtrainieren der Rundenbloecke mit seinen Derivaten am GEMEINSAMEN Netz
(`PREREG_entity_round_result_heads.md` par.10): g2-b72 weiches Ziel (VERLIERT, Arena t9: -1,69 Punkte, z -2,41, Seeds uneinig), g2-b73 / g2-b74 Lehrer-Ziel (mu 0,5 / 0,8; g2-b73 OFFEN, Arena t10: +0,40 Punkte, z +0,56),
g2-b75 bis g2-b77 parametrisch (Export-Umbau gebaut, an g2-b75s1 abgenommen: Paritaet BESTANDEN; g2-b75s1
liegt auf der Hauptmaschine), je Arena gegen g2-b28. Auftragskette der zweiten Maschine:
`tools/chains/entity_g2_block_arms_remote.md`. Lehrer g2-b28 und mu 0,5 / 0,8 sind bestaetigt. Dazu seit
2026-12-08 registriert, gebaut die Schalter `--epoch-snapshots` und `--lr-schedule-start-epoch`: g2-b81 bis g2-b85 (`PREREG_entity_brier_minimum_teacher.md`; Stand dort par.9: Stufe 1 gelaufen, Staende gewaehlt, g2-b81s1 Epoche 2 und g2-b81s2 Epoche 3, par.6; Nebenarm g2-b86 mit kleiner Lernrate NICHT BESSER, par.7; Stufe 2 laeuft mit Verlust ueber die ganze Lehrer-Verteilung, g2-b82s1_p gestartet, nur Zwischenstand, par.8), EIN gemeinsames Netz,
dessen Policy bis Epoche 8 weiterlernt, waehrend der Wert-Hauptkopf ab seinem Brier-Minimum (Zwischenstaende je
Viertel-Epoche) gegen einen Lehrer lernt; danach A1, Arenen t15 / t16 gegen g2-b28, Stauchung bedingt. Der Absatz
darunter zu g2-b45 ist damit UEBERHOLT, soweit er A1 und Arena t8 ankuendigt.

**g2-b45 TRAINIERT, A1 UND ARENA t8 ANGEWIESEN (2026-12-08):** laut Bericht der zweiten Maschine liegt g2-b45
offline auf beiden Seeds hinter dem Bezug g2-b65 (Brier R3 bis R5 0,16605 / 0,16555 gegen 0,16479 / 0,16530, Angabe
des Berichts `tools/chains/entity_g2_b45_report.md`). Naechster Auftrag der zweiten Maschine: A1 als g2-b71sN, K8a,
Arena t8 gegen g2-b28sN (`tools/chains/entity_g2_b71_remote.md`; Tuerme-Prereg par.5c, "g2-b45 NACH A1"); braucht
Engine-Commit `f93cfbe4`, Wheel-Neubau und die Gleichheitspruefung der Arena.

**BAU FUER g2-b65 UND g2-b44 FERTIG (2026-12-07 nachmittags; Nutzer: *"ja kannst bauen lassen, aber erst im
/mosaic-handover"*): Bau und Trockenlauf, KEIN Trainingsstart.** Einzelheiten und Pruefstellen: Tuerme-Prereg
par.5c, "GEBAUT 2026-12-07".
1. **Rezepte:** `models/entity_g2_b65.recipe.json` Klasse `phase2_b65` (= `phase2_row` plus `lr` 1,5e-05,
   `lr_t_max` 12 aus `common` wie bei `phase2_b42a`); `models/entity_g2_b44.recipe.json` Klassen `phase2_b44a` /
   `phase2_b44b` mit `lr` 1,5e-05 fest im Rezept (kein `-LrStage`).
2. **Kette:** `& .\tools\chains\entity_g2_value_arms.ps1 -Arm b65|b44a|b44b` (je 2 Seeds, erst Training, dann
   Val-Auswertung; mit `-DryRun` nur die Befehle). Breite 512, warmer Start und Lernrate stehen im Rezept, nicht
   auf der Kommandozeile.
3. **Abnahme gelaufen:** `python -X utf8 tools/tests/test_towers_value_arms.py` 48 gruen; `-DryRun` fuer `b65`,
   `b44a`, `b44b` druckt je Seed einen Trainingsbefehl; `python tools/check_conventions.py` gruen.
4. **Start mit offener Basis und warmem 512er Kopf:** laeuft (siehe LAEUFT). Laufzeit fuer die 512er Breite noch
   nicht gemessen (128er Bauform: 34 min je Seed allein); sie steht nach dem Lauf im Manifest.
5. **Naechster Schritt nach der Kette:** Auswertung nach der Liste unten ("AUSFUEHRBARKEIT", Schritt 3), gepaart
   gegen g2-b65sN; Ergebnis in die Tuerme-Prereg par.5c.

**Freigaben und Verbote (Nutzer, woertlich bzw. aus CLAUDE.md):** kein Push ohne Anweisung; nichts loeschen ohne
pfadgenaue Freigabe; `.claude/`, `evaluations/arena_trends.csv` und `engine/src/round_transition_deep.rs` tragen
fremde Aenderungen und werden weder geaendert noch committet; jeder Arm mit 2 Seeds; Kennungen vor der Vergabe
greppen (naechste freie g2-b88 (g2-b86 = Stufe 1 mit Lernrate 1,5e-05, `PREREG_entity_brier_minimum_teacher.md` par.7; g2-b87 = Zielquelle d, Lesung BESTAETIGT 2026-12-08, `PREREG_entity_round_result_heads.md` par.11; beide Seeds gebaut 2026-12-08, offline in R2/R3 bester Brier und weniger scharf, R4 nicht besser, Arena t17 steht aus; g2-b82/g2-b83 laufen mit Verlust ueber die ganze Lehrer-Verteilung, `PREREG_entity_brier_minimum_teacher.md` par.8); Arena-Tag t18; Wert-Tausch-Tag w12). *"warte die urform ab, weiches Ziel plus
parametrischen Kopf kannst als ast in g3 registrieren"* (erledigt, par.10).

**Offene Nutzer-Entscheide:** ob die weichen Ziele als geschlossen gelten
(g2-b57 liegt gegen den Bezug gleicher Lernrate bei +1,98, z +1,9; als Tuerme-Stand mit der Tuerme-Prereg
abgeschlossen, par.14); Verlustgewichte der Hilfskoepfe: ENTSCHIEDEN 2026-12-08, gelernt nach Kendall
(`PREREG_entity_aux_heads.md` par.4; die Tuerme-Arme dazu zurueckgestellt, par.6); Kopfform der vierten Zielquelle (Lesung BESTAETIGT 2026-12-08, g2-b87,
`PREREG_entity_round_result_heads.md` par.11).

**Eine Chronik-Datei (`night_run_*.md`) fuehrt diese Kampagne nicht;** der Verlauf steht in den Preregs.

### Stand im Einzelnen (Morgen des 2026-12-07)

**Seit 2026-12-08 ABGESCHLOSSEN:** alle Tuerme-Schritte dieses Abschnitts (Schritte 3 bis 7, "Danach, registrierte
Reihenfolge", g2-b63 / g2-b64, Hilfskoepfe) sind zurueckgestellt (Tuerme-Prereg par.13), die Tuerme-Prereg ist
ENTSCHIEDEN (par.14). Der Text darunter bleibt als Stand vom 2026-12-07.

- **Gemessen in der Nacht, je gegen g2-b28sN, 80 Bloecke (Tuerme-Prereg par.10):** g2-b55 (parametrischer Kopf plus
  parametrische Bloecke) VERLIERT -3,31 (z -4,71); g2-b57 (weiches Form-Ziel plus weiche Bloecke) VERLIERT -4,97
  (z -6,97); der BEZUG g2-b53 (Grundform 128 kalt plus A1) VERLIERT -5,67 (z -8,64). Zum Vergleich die Urform g2-b41
  (512 warm): -2,00 (z -2,55). Die Arme sind also nicht schlechter als ihr Bezug, der Bezug ist schlecht; g2-b55 liegt
  +2,36 (z +2,5, ungepaart) ueber g2-b53. Die Grundform 128 kalt ist in der Arena mit A1 nicht bestaetigt.
- **Liegt bereit:** A1 fuer g2-b53 (Grundform) und g2-b54 (kleine Lernrate), beide Seeds, Paritaet bestanden.
- **Arena t4 FERTIG (2026-12-07): g2-b54 (kleine Lernrate plus A1) VERLIERT gegen g2-b28 mit -6,95 (SE 0,73, z -9,47,
  80 Bloecke; Seeds -7,02 / -6,88).** Gegen die Bezuege (ungepaart): g2-b54 minus g2-b53 -1,28 (z -1,3), g2-b55 minus
  g2-b54 +3,64 (z +3,6), g2-b57 minus g2-b54 +1,98 (z +1,9). Der parametrische Kopf ist der einzige Arm mit klarem
  Vorsprung vor seinem Bezug (Tuerme-Prereg par.10, "ERGEBNIS g2-b54"). Es laeuft KEINE Arena mehr; CPU und GPU frei.
- **Fuer g3 vorgemerkt (Nutzer 2026-12-07):** weiches Ziel plus parametrischer Kopf, das vierte Feld des 2x2
  Kopf mal Ziel; erst nach den Urform-Laeufen g2-b65 / g2-b44, keine g2-Kennung (Tuerme-Prereg par.10,
  "FUER g3 VORGEMERKT").
- **Fortsetzen eines abgebrochenen Seeds:** liegt `<Arena-Artefakt>.partial.json`, dann
  `& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag <t3|t4> -A g2-b28s<N> -B <g2-b53|g2-b54>s<N> -Seed <N> -Resume`.
  OHNE `-Resume` verwirft `paired_gating` den Zwischenstand und beginnt bei Paar 1. Der Schalter ist gebaut und
  per Trockenlauf geprueft, ein echter Fortsetzlauf ueber diese Kette ist NICHT gelaufen.
- **AUSFUEHRBARKEIT FUER EINEN AGENTEN (Pruefung 2026-12-07, Nutzer-Auftrag: das Programm muss ohne das
  Sitzungswissen des Koordinators ausfuehrbar und auswertbar sein).** Je Schritt: Stand, Befehl, Fertig-Kriterium,
  Auswertung, Registrierung. Alles, was hier "braucht" traegt, wird NICHT eigenmaechtig entschieden.
  - **Regeln, die jeder Lauf einhaelt:** `CLAUDE.md` (Regel 0, keine Pipe, Blockgroesse 5), Skills
    `/mosaic-measurement-run` und `/mosaic-prereg`. Ketten im Terminal-Tab starten, dazu ein Waechter. Training
    (GPU) plus EIN CPU-Lauf zugleich; Training und A1 zugleich sprengen den Speicher, A1 plus Arena geht.
  - **Auswertung jeder Arena dieser Bauform (AUSFUEHRBAR):**
    `python -X utf8 tools/probes/towers_arena_block_summary.py <Tag> <Kandidat> [--base <Seite A>]`. Druckt Margin
    je Partie B minus A auf Block-Ebene je Seed und gepoolt (80 Bloecke), Runden, die Standard-Kennzahlen und das
    Urteil nach der Regel z >= 2 TRAEGT, z <= -2 VERLIERT. Gegengeprueft an t3: -5,67, SE 0,66, z -8,64.
  - **Registrierung jedes Ergebnisses:** Absatz "ERGEBNIS <Kennung>" in der Tuerme-Prereg par.10 nach dem Muster
    von "ERGEBNIS g2-b53" (Zahlen mit n, Grundmenge, Einheit; Seeds einzeln; Kennzahlen), Zeile-1-Kopf ERSETZEN,
    `python tools/generate_prereg_index.py`, diesen Abschnitt nachziehen, Laufzeit nach
    `docs/measured_runtimes.md` (GEBREMST markieren, wenn ein Training daneben lief), Konsumenten der Zahl greppen.
  - **Schritt 1 ist ERLEDIGT (Ergebnis oben); der Text bleibt als Muster fuer die naechste Arena.** Arena t4: Seed 1 liegt. Seed 2: liegt nur
    `towers_a1_t4_s2_..._fixed200.json.partial.json`, dann
    `& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t4 -A g2-b28s2 -B g2-b54s2 -Seed 2 -Resume`. Fertig, wenn
    `evaluations/artifacts/towers_a1_t4_s2_plate_points.json` liegt. Auswertung: `... t4 g2-b54`. Zu lesen ist
    ausser dem Urteil die Differenz gegen g2-b53 (-5,67), g2-b55 (-3,31), g2-b57 (-4,97), ungepaart, als Differenz
    der Arena-Margins (Tuerme-Prereg par.10, "REIHENFOLGE").
  - **Schritt 2, Arena A1 gegen ohne A1 (g2-b53 gegen g2-b38 Epoche 2, Tag t5): GELAUFEN, A1 TRAEGT (+1,52, z +2,28; Start 2026-12-07
    17:07, neben dem Training, Laufzeit GEBREMST).** Registriert in `PREREG_entity_round_result_heads.md` par.1b.
    `entity_g2_towers_a1_arena.ps1` nimmt mit `-NoBlocksSide A|B` eine Tuerme-Seite ohne Bloecke an (Suffix `_epN`
    erlaubt, Spec der Seite = `models/g2-b28sN.spec.json`, Abbruch bei ungleichen Specs oder wenn der Export doch
    Bloecke traegt). Start je Seed:
    `& .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t5 -A g2-b38s<N>_ep2 -B g2-b53s<N> -Seed <N> -NoBlocksSide A`
    (nach einem Abbruch mit `-Resume`). Fertig, wenn `evaluations/artifacts/towers_a1_t5_s2_plate_points.json` liegt.
    Auswertung: `python -X utf8 tools/probes/towers_arena_block_summary.py t5 g2-b53 --base g2-b38 --base-suffix _ep2`
    (`--base-suffix` ist neu, Default leer). Arena-Parameter wie t3 / t4 (200 Paare, @400, Blockgroesse 5, nativ,
    14 Threads, sequential); die Checkpoints beider Seiten sind laut Bau-Agent bis auf die Block-Tensoren bitgleich
    (vom Koordinator NICHT nachgeprueft; nachgeprueft sind Trockenlauf und Spec-Gleichheit beider Seeds).
  - **Schritt 3, g2-b65 und g2-b44 (Urform, 1,5e-05; eingefrorene gegen offene Basis): GEBAUT UND GESTARTET (siehe
    LAEUFT).** Entschieden in der Tuerme-Prereg par.5c, "GRUNDFORM UMGESTELLT"; Bau dort unter
    "GEBAUT 2026-12-07". `entity_g2_value_arms.ps1 -Arm b65`, `-Arm b44a`, `-Arm b44b` (Lernrate fest im Rezept):
    `-DryRun` lesen, dann `-Step train`, dann `-Step eval`.
    Entscheidungsmetrik offline: Brier R3-R5 zeilengewichtet UND `policy_val_loss`, beide gepaart gegen
    g2-b65sN; schlechtere Policy heisst "traegt nicht". UNGEPRUEFT: ein echter Start mit offener Basis und
    warmem 512er Kopf. Die Arena ist registriert: g2-b67 / g2-b68, Tags t6 / t7 (Tuerme-Prereg par.10). Nutzer 2026-12-07: t7 laeuft auch bei schlechterer Policy, die Arena entscheidet (befristet bis zur eigenen Kennzahl in g3); K8a (Zugabweichung) wuerde als Vorstufe vor t6 / t7 mitlaufen, Kandidat gegen g2-b28sN, Zusatzgroesse (PLAN, Pruefpunkte dort). Zweite Maschine (Nutzer 2026-12-07): Anweisung `tools/chains/entity_g2_b65_remote.md` fuer g2-b65 beide Seeds, A1 als g2-b67, K8a und Arena t6; vor der Arena dort eine Gleichheitspruefung gegen t3 Seed 1 (`arena_load_bytecheck.py`). Die Kette hier laeuft g2-b65 am Ende trotzdem (Maschinenvergleich).
  - **Schritt 4, g2-b63 / g2-b64 (lambda 1,0): BRAUCHT BAU.** Rezeptklasse fehlt; vor dem Lauf nachlesen, ob lambda
    im Cache-Schluessel steht (Tuerme-Prereg par.5c, "Zusatz zu g2-b44").
  - **Schritt 5, g2-b45; Schritt 6, Hilfskoepfe g2-b59 bis g2-b61; Schritt 7, g2-b49 / g2-b62: BRAUCHEN BAU bzw.
    NUTZER-ENTSCHEID** (Verlustgewichte; die Lesung der vierten Zielquelle ist seit 2026-12-08 bestaetigt, g2-b87; siehe "Offen beim Nutzer").
  - **Stand:** Schritt 2 und 3 laufen; alles Weitere braucht Bau oder Nutzer-Entscheid.
- **g2-b56 ZURUECKGESTELLT (Nutzer 2026-12-07):** der Ast auf 128 kalt macht in der Form keinen Sinn; die zweiteilige
  Logistik kommt mit dem Warmstart-Bau auf der Urform wieder (Tuerme-Prereg par.10).
- **Registriert 2026-12-07, nach der Trainingskette faellig:** Kalibrierungs-Sichtung je Runde ueber g2-b65, g2-b44a/b,
  g2-b42a, g2-b51a (`PREREG_entity_value_metric_validation.md` par.7b; dort auch die aus dem Bestand nachgelesenen
  Zahlen: Siegchance in R1 bis R3 zu extrem, `slope_p` rund 0,86).
- **Kalibrierungs-Arena g2-b66 / w7 FERTIG (2026-12-08): die Ueberkonfidenz kostet im Spiel.** g2-b35 `_p2row`
  Epoche 8 je Runde gestaucht gegen roh: gepoolt +3,42 Punkte Margin je Partie (SE 0,80, z +4,29, 80 Bloecke; Seed 1
  +2,83, Seed 2 +4,00), rund ein Fuenftel der 16,71 Punkte aus W1; Runde 1 in beiden Seeds NEGATIV. Skala und
  Huellen-Gewicht in w7 nicht getrennt (dafuer w8, naechster Punkt); Befund liegt dem Nutzer vor
  (`PREREG_entity_value_metric_validation.md` par.8.6).
- **w8 (g2-b69 gegen g2-b70, beide ohne Huelle) FERTIG (2026-12-08): die Skala traegt den Effekt.** Gepoolt +2,43
  Punkte Margin je Partie (SE 0,77, z +3,14, 80 Bloecke; Seed 1 +2,90, Seed 2 +1,96); Differenz zu w7 -0,985 bei
  SE 1,11, innerhalb 2 SE, ein Huellen-Anteil also nicht belegt (aber erst ab rund 2,2 Punkten erkennbar). Runde 1
  wieder in beiden Seeds negativ. Quelle `d` ruhte bis zu diesem Ergebnis, Entscheid beim Nutzer
  (`PREREG_entity_value_metric_validation.md` par.8.7).
- **Stauchung als Weg OFFEN (Nutzer 2026-12-08):** *"ich hab nicht gesagt dass ich nicht stauchen moechte. das sind
  ja gemessene werte und keine handgesetzten."* Die Einstufung von g2-b66 als "nur Messinstrument" ist ueberholt
  (par.7c); ob gefittete Faktoren je Runde Teil eines Rezepts werden, ist nicht entschieden, nichts gebaut.
- **w9 (g2-b28sN roh gegen g2-b78sN) ABGEBROCHEN nach 15 Paaren (Nutzer 2026-12-08), kein Ergebnis.** Stattdessen neue
  Fit-Basis (Bauform `PREREG_entity_value_metric_validation.md` par.7f; Ergebnisse und alles Weitere seit
  2026-12-08 in der eigenen Prereg `PREREG_entity_leaf_value_calibration.md`), beide Stufen in EINEM Lauf je Seed
  (Rezept `models/entity_g2_b28_calibration.recipe.json`): Stufe 1 = 1.500 Partien von g2-b28sN in Arena-Form (Dateien
  `selfplay_g2-b28sN-arenaform_*`, KEIN Fenster-Material); Stufe 2 = 2 Suchblaetter je Partie, jedes bis zum
  Partieende ausgespielt (Schalter `--leaf-sample-k`, Dateien `data/leafsample/`). **Stand 2026-12-08 Abend: beide Seeds FERTIG** (je 1.500 Partien, 3.000 Blaetter), Methodentest an g2-b28 abgeschlossen:
  Fit-Basis sind gespielte Partien in Arena-Form, die Blatt-Stichprobe braucht es dafuer nicht (Nutzer-Entscheid, par.6.6);
  Steigung R4/R5 bei 1, R2 0,74 bis 0,84; Versatz der Seite am Zug in jeder Runde
  (par.6.6); Stufe-1-Bloecke von g2-b87 treffen das Rundenergebnis auch in R1 mit Steigung 1 (par.6.7). Fit und
  Stauchungs-Arena an g2-b84 / g2-b85 ENTFALLEN (Linie g2-b81 ff. geschlossen, par.7). Ursache des Versatzes
  an g2-b28s1 gefunden (par.8.2, acht Klassen je 300 Partien): der zweite Vorwaertspass der Suche. Mit Einpass-Blattwert
  faellt der Achsenabschnitt ueber alle Runden von -0,069 auf -0,018; Gumbel-Stichprobe, Auswahlregel, Rueckgabe-Streuung,
  Startslot, Spiegel und Sparsuche tragen einzeln nicht. Was das im Spiel kostet, misst g3 (Arm vorgemerkt in `PREREG_entity_g3_window.md` par.10); Prereg ENTSCHIEDEN.
  g2-b78 und w9
  vergeben; g2-b79 / g2-b80 und w10 / w11 waren fuer Folge-Arenen vorgemerkt und werden nicht verfolgt (Kalibrierungs-Prereg par.7); unvergeben.
- **Kriterium "robust" fuer den Wert-Kopf festgelegt (Nutzer 2026-12-07):** Arena nicht schlechter als g2-b28;
  Steigung der Siegchance in R1 bis R3 nahe 1 (in R1 nur Ehrlichkeit verlangt, Brier nicht ueber 0,25); kein Einbruch
  ueber die Epochen. Zahlenschwellen OFFEN (`PREREG_entity_value_metric_validation.md` par.7d).
- **Sitzung "Kalibrierungs-Arena g2-b66 (w7)" (Nutzer 2026-12-07):** Bau, Fit, Arenen w7 und w8 erledigt
  (par.7c, par.8.6, par.8.7).
- **Offen beim Nutzer:** Verlustgewichte der Hilfskoepfe (seit 2026-12-08 ENTSCHIEDEN: Kendall, Tuerme-Arme
  zurueckgestellt; `PREREG_entity_aux_heads.md` par.4, par.6); vierte Zielquelle: ENTSCHIEDEN 2026-12-08, g2-b87 (`PREREG_entity_round_result_heads.md` par.11).
- **Danach, registrierte Reihenfolge (Tuerme-Prereg par.10, "REIHENFOLGE"):** Arena A1 gegen ohne A1 (g2-b53 gegen
  g2-b38; t5 FERTIG, A1 traegt), g2-b65 / g2-b44 (Training laeuft;
  danach A1 und Arenen t6 / t7 gegen g2-b28 als g2-b67 / g2-b68, Tuerme-Prereg par.10 "URFORM-STAENDE NACH A1"), Bau g2-b45, dann Hilfskoepfe und g2-b49 / g2-b62.
  **t6 FERTIG (Zweitmaschine, Gleichheitspruefung GLEICH): g2-b67 VERLIERT gegen g2-b28, gepoolt -1,52 Punkte
  Margin, z -2,44, 80 Bloecke; Rueckstand bei vertikalen Punkten und Spezialfeldern (Tuerme-Prereg par.10,
  "ERGEBNIS t6").** A1 zu g2-b67 und t6 werden auf der Hauptmaschine NICHT wiederholt; g2-b68 / t7 ist FERTIG (Abschnitt 0 oben).
  g2-b68 sitzt auf Stufe a (Brier R3-R5 im Mittel 0,16353 gegen 0,16470, Quellen `g2-b44as1_ep2` / `g2-b44as2_ep1`);
  Trainingskette g2-b44 / g2-b65 FERTIG (22:50). Offline am besten Stand gegen g2-b65: Brier R3-R5 a -0,0015, b -0,0004
  (besser), `policy_val_loss` a +0,054 / +0,018, b +0,006 (schlechter), Punktwerte ohne KI (Tuerme-Prereg par.10).
  A1, K8a und t7 sind auf der Zweitmaschine gelaufen (`tools/chains/entity_g2_b68_report.md`), Ergebnis in Abschnitt 0 oben.
  g2-b62 bleibt im Plan (Nutzer 2026-12-07 *"Ja, bleibt"*, `PREREG_entity_round_result_heads.md` par.9.1).
- **Neu registriert 2026-12-07:** g2-b63 / g2-b64, lambda 1,0 mit eingefrorener bzw. offener Basis, als 2x2 mit
  g2-b42a und g2-b44 (Tuerme-Prereg par.5c, "Zusatz zu g2-b44"); gelesen wird die Wechselwirkung. Naechste freie
  Kennung g2-b72 (g2-b71 = g2-b45 nach A1, g2-b66 Kalibrierungs-Arena, g2-b67 / g2-b68 Urform-Staende nach A1, g2-b69 / g2-b70 die
  huellenlosen Seiten der Arena w8 zu g2-b66, `PREREG_entity_value_metric_validation.md` par.7c).
- **g2-b44 auf die Urform umgestellt (Nutzer 2026-12-07):** Wert-Fusion 512 warm statt 128 kalt, Rezept geaendert,
  kein Lauf; Lernrate ENTSCHIEDEN 1,5e-05, Bezug ist der neue g2-b65 (Urform, Basis eingefroren, 1,5e-05; Rezept und Arm gebaut). Die W4-Arena (ohne A1) zeigte schon
  am 2026-12-06 gepoolt -2,46 (z -3,12) fuer 128 kalt gegen die Urform (Tuerme-Prereg par.5c, "GRUNDFORM UMGESTELLT").
  Der parametrische Kopf laeuft nur mit kaltem Start, auf der Urform also nicht ohne Bau.
- **Ungeprueft / liegen geblieben:** gepaarte Offline-Tests g2-b52, g2-b51a, g2-b42 gegen g2-b38;
  `checkpoint_val_eval.py` laedt parametrische Bloecke nicht; Konservierungs-Pruefung des Ankers; leeres Verzeichnis
  `evaluations/artifacts/two_proc_ofrx62ff` und zwei Manifeste abgebrochener Starts
  (`models/manifest_train_g2-b51bs2_20261206_231405.json`, `models/manifest_train_g2-b52s1_20261206_231525.json`)
  warten auf eine Loesch-Freigabe.

---

## 1. UEBERGABE (2026-12-03 spaet abends, Sitzungswechsel per /mosaic-handover; zweite Uebergabe des Tages, diesmal aus der Planungssitzung zu Weg C, lambda und den Arena-Regeln)

**Linie:** Entity-Netz unter der Gumbel-Suche, Generationen bis Tessa (`PREREG_entity_search_generations.md`, Stammdatei).
**Namen:** jedes gespeicherte Modell heisst `gN-bXX` (`docs/generation_naming.md`); Kennungen vor dem Vergeben greppen,
nie doppelt (Ast T war vergeben, Tree Reuse heisst Ast U). **g2:** Erzeuger `g1-b58`, Basisarm `g2-b01` (beide Seeds),
Armtabelle in `PREREG_entity_g2_window.md` par.5b, abgeschlossene Themen in eigenen Dateien (Verweise dort); die aus g2 noch offenen Reste (g2-b07, lambda-Nachrechnungen, Wert-Kurve, Schwarm-Pruefung, Erzeugerwahl) seit 2026-12-08 in `PREREG_entity_g3_window.md` par.11; g3-Sammelstelle ebenda.

**lambda-Sweep ohne Maske: ERGEBNIS 2026-12-04 (`PREREG_entity_g2_lambda_sweep.md` par.3 "ERGEBNIS lambda-Sweep ohne Maske").** 8 Trainings (g2-b27 /
b18 / b17 / b08, lambda 1,0 / 0,7 / 0,5 / 0,15, je 2 Seeds, 8 Epochen), Sweep 24.501 s, Auswertungskette 1.240 s.
(1) Kopplungs-Hypothese WIDERLEGT: der Brier-Anstieg vom Minimum bis zur Policy-Epoche 7 waechst in beiden Seeds
monoton mit lambda (0,15: +0,0063 / +0,0045; 0,3: +0,0078 / +0,0062; 1,0: +0,0279 / +0,0260; g2-Val-Split 40 Dateien,
gepoolt, ohne KI). (2) "Beimischung noetig" BELEGT (Tessa-Val-Satz 150 Dateien, 1,0 gegen 0,7 und 0,5 an Epoche 1 in
R3 und R4 in beiden Seeds signifikant schlechter). (3) Auswahlregel: 1,0 und 0,7 ohne Arena-Stand, 0,5 nur Seed 2
(Epoche 3), 0,15 Seed 1 Epoche 2 und Seed 2 Epoche 3; keine Epoche ab 4 besteht in irgendeinem Lauf. (4) Rundentabelle:
der Schaden hoeherer lambda ist in allen Runden gleich gerichtet, am groessten in R2 und R3, am kleinsten in R5; 0,15
ist ab Epoche 3 in R3 (spaeter R4) signifikant besser als 0,3, der untere Rand ist offen. OFFEN (Nutzer): Punkt unter
0,15; Bestaetigung der Leseregel "lambda je Runde" (trennt schlecht, Befund im Absatz). (5) Arenen der drei
Arena-Staende gegen g2-b28sN (je 200 Paare fest, 40 Bloecke, Margin B minus A in Punkten je Partie; `PREREG_entity_g2_lambda_sweep.md` par.4 "ERGEBNIS
Arenen der Sweep-Punkte"): KEIN Punkt nachweisbar verschieden. g2-b08s1 (Epoche 2) -0,49 (z -0,51), g2-b08s2 (Epoche 3)
-1,82 (z -1,93), lambda 0,15 gepoolt -1,16 (z -1,71, 80 Bloecke); g2-b17s2 (lambda 0,5, Epoche 3) +1,22 (z +1,82, ein
Seed). A1-Abnahme und Paritaet in allen drei bestanden. Wiederkehrend nur: g2-b28 holt gegen lambda 0,15 in beiden Seeds
mehr aus Vertikalen Reihen. Kette: `tools/chains/entity_g2_lambda_sweep_arena.ps1` (je Lauf rund 3.900 s).
(6) Dieselben Arenen JE RUNDE (`tools/probes/arena_round_breakdown.py`, par.5b "Dieselben drei Arenen JE RUNDE gelesen",
Diagnose): die Sweep-Punkte liegen nach R2 vorn (0,15 gepoolt +0,45, z +2,22; g2-b17s2 +1,04, z +3,46), lambda 0,15
verliert danach in R4, R5 und der Endwertung. Die beiden Epoche-3-Staende spielen sparsamer als g2-b28 (weniger
Tiling-Punkte, rund -2,5 bis -2,7 je Partie bei z um -4; weniger gezogene Kuppelplatten, Startspielersteine und
Strafe), der Epoche-2-Stand g2-b08s1 nicht; Epoche und Seed sind dabei vermengt (HERLEITUNG).
**Arbeitsregel (Nutzer 2026-12-04): Arenen werden je Runde gelesen, nicht nur als Partie-Mittel.**
g2-b30 (Akteur/Kritiker) Seed 1 GELAUFEN 2026-12-04 12:00-17:49, Kette `tools/chains/entity_g2_b30.ps1` (tract beide Seiten),
Seed 2 danach; die b25-A1-Dateien sind von der zweiten Maschine kopiert (Hash gleich). ERGEBNIS Seed 1 (2026-12-04, EIN Seed,
`PREREG_entity_g2_window.md` par.5b "ERGEBNIS Seed 1"; je Arena 200 Paare, 40 Bloecke, Margin = Punkte B minus A je
Partie): gegen g2-b28s1 (nur Policy verschieden) +0,74, z +0,98, kein Unterschied, g2-b30s1 bis R3 vorn und in R4/R5
wieder eingeholt; gegen g2-b25s1 (nur Wert verschieden) +5,30, z +5,58, Vorsprung aus R3/R4 und aus dem Legen. Kette
Seed 1 FERTIG 17:49. **Seed 2 GELAUFEN 2026-12-04 18:18-23:56** (`-Seed 2 -BoardCalls parallel`, tract,
`MOSAIC_ENTITY_NATIVE=0`, neues Wheel; daneben das g2-b31-Training auf der GPU, Laufzeiten beider GEBREMST), beide
Arenen samt Kennzahlen als Artefakte da. ERGEBNIS Seed 2: gegen g2-b28s2 +1,89 (z +2,12), gegen g2-b25s2 +6,69 (z +7,64).
**VERDIKT g2-b30 gepoolt (80 Bloecke je Arena, `PREREG_entity_g2_window.md` par.5b "ERGEBNIS Seed 2 und VERDIKT", seit 2026-12-08 `PREREG_entity_g2_actor_critic.md`): GEWINN
nach der Leseregel**, gegen g2-b28 Margin +1,31 (z +2,25), gegen g2-b25 +6,00 (z +9,27). Gegen g2-b28 knapp und zwischen
den Seeds ungleich (Seed 1 z +0,98, Vorsprung bis R3; Seed 2 z +2,12, Vorsprung ab R4); gegen g2-b25 in beiden Seeds
gleich gelagert (R3/R4, aus dem Legen). Die nach Seed 1 erwartete Richtung "Null" ist gepoolt nicht erfuellt.
**g2-b31 Training beider Seeds FERTIG 2026-12-04 23:25.** Trainings-Val (`epoch_history` der Manifeste, eigener
Val-Split, je ein Lauf): Brier in jeder Epoche ueber g2-b25 (bestes g2-b31 0,1926 / 0,1927 gegen g2-b25 0,1843 / 0,1840),
Policy gleich (Epoche 8 je 1,279 gegen 1,277 / 1,278). **ERGEBNIS g2-b31 (2026-12-05, `PREREG_entity_g2_window.md` Absatz
"g2-b31", ERGEBNIS; seit 2026-12-08 `PREREG_entity_g2_lambda_sweep.md` par.7): keine Lesung erfuellt.** Tessa-Val-Satz, gepaart gegen g2-b25 an derselben Epoche: Brier R3-R5 in
allen 8 Epochen und beiden Seeds signifikant schlechter (Epoche 7: R3 -0,0075 / -0,0052, R4 -0,0081 / -0,0070, R5
-0,0052 / -0,0057); Luecke Val minus Train an Epoche 8 groesser statt kleiner (+0,044 / +0,039 gegen +0,038 / +0,034);
keine Epoche besteht die Auswahlregel, also KEINE Arena und kein A1. Folge: g2-b35 Phase 2 mit Zeilen-Maske.
**Rollenbezogene Sonde mit Nutzungskarte GELAUFEN 2026-12-05** (`PREREG_entity_g2_window.md`, Absatz "Rollenbezogene
Auslastungssonde", ERGEBNIS; seit 2026-12-08 `PREREG_entity_capacity_probe.md` par.2; 4 Netze): keine Regel trifft zu. Halbe Breite reicht der Policy nicht (Policy-Verlust
+0,29 bis +0,32 gegen Schwelle 0,005), beim Wert liegt der Schaden bei +0,006 bis +0,008 Brier R3-R5 (Schwelle 0,002);
die Rollen teilen sich den Rumpf (Jaccard 0,41 bis 0,71) und trennen sich erst in der Fusion (0,16 bis 0,34). Die
Nutzungskarte besteht ihre eigene Gegenprobe nur in 1 bis 2 von 6 Schichten je Netz, als Zuordnung nicht belastbar.
**g2-b35 Phase 1 FERTIG, beide Seeds (2026-12-05):** der Policy-Turm ist auf dem Tessa-Val-Satz (n = 220.061
Policy-Zeilen, `policy_val_loss` gepoolt) in beiden Seeds besser als g2-b25sN Epoche 7: an Epoche 8 +0,0077
[+0,0061; +0,0092] und +0,0094 [+0,0079; +0,0110], ab Epoche 6 ohne Null im KI. Basis-Epoche fuer Phase 2: 8 in
beiden Seeds (Auslegung: Minimum auf dem Tessa-Val-Satz; das Trainings-Val sieht es bei Epoche 6). Export und
Paritaet auf trainiertem Stand bestanden. **Phase 2 FERTIG (Zeilen-Maske):** der Wert-Turm ist gegen g2-b25sN
Epoche 2 (Tessa-Val, n = 302.995 Wert-Zeilen, Brier R3-R5) in keiner Epoche besser; bester Stand Epoche 1 (Seed 1:
R3 -0,0031, R4 -0,0043, R5 -0,0071, alle signifikant; Seed 2: -0,0019, -0,0027, -0,0048, nur R5 signifikant), danach
Verfall bis rund -0,02 an Epoche 8. Nach dem Wortlaut der Leseregel knapp nicht "schlechter", also traegt Stufe 1
die Arena gegen g2-b28sN (Ergebnis unten). **Breiten-Arme gelesen (par.5b):** der Start (kalt oder warm) aendert nichts; Breite 128 (g2-b38) halbiert Verfall und Train/Val-Luecke gegen 512 in beiden Seeds, der beste Stand wird aber nicht besser und bleibt unter g2-b25 Epoche 2; keine Arena angesetzt; ENTSCHIEDEN (Nutzer 2026-12-05): die Folgearme aus par.5c und par.5d laufen auf Breite 128 kalt mit Bezug g2-b38 (g2-b48 lief noch auf 512). **Arena g2-b41 VERLOREN** (g2-b35 Phase 2 Epoche 1 plus A1 gegen g2-b28sN, je Seed 200 Paare): gepoolt -2,00 Punkte Margin (z -2,55, 80 Bloecke), Seed 1 -2,66 (z -2,50), Seed 2 -1,34 (z -1,16); verloren wird im Legen (vertikal, R4), bei weniger Strafe. **Nutzer-Richtung 2026-12-05:** die Tuerme weiter optimieren; registriert sind g2-b42 (kleinere Lernrate der Phase 2, Zwischenstaende in Epoche 1; GELESEN 2026-12-06: Stufe a 1,5e-05 hat keinen Verfall, VERLIERT aber am besten Stand die Wert-Tausch-Arena gegen g2-b38sN Epoche 2 mit -2,89 Punkten, z -4,06, 80 Bloecke, Seed 1 -1,93 / Seed 2 -3,85, bei praktisch gleichem Brier; par.5e; diese Arena lief OHNE A1, also nur Hauptkopf; Nutzer 2026-12-06: Aeste werden kuenftig MIT A1 gespielt, par.9), g2-b43 (fruehere Basis-Epoche; GELESEN 2026-12-06: traegt nicht, Wert gepaart gegen g2-b35 in keiner Runde verschieden, Policy mit Basis-Epoche 4 schlechter, keine Arena; ZUGEMACHT wie g2-b48 durch Nutzer-Entscheid 2026-12-06, ungeprueft gegen die kleine Lernrate, par.8), g2-b44 (Wert-Gradient ungedaempft in die Basis, Basis mit eigener kleinerer Lernrate; laeuft mit Stufe a aus g2-b42, Nutzer 2026-12-06), g2-b45 (eigener Rumpf-Block fuer den Wert), g2-b46 (gemeinsam lernen bis zum Wert-Minimum, dann Wert-Turm fest und Policy weiter), `PREREG_entity_shared_base_towers.md` par.5c; dazu am ZIEL des Wert-Turms g2-b47 (weiches Form-Ziel; Stufen mit fester Breite 1,0 / 3,0 Punkte und mit Breite als 0,1- / 0,25-facher Runden-Streuung, die ausgezaehlt 20,39 / 19,63 / 18,02 / 14,93 / 9,38 Punkte fuer R1 bis R5 betraegt; GELESEN 2026-12-06, traegt NICHT: am besten Stand ist gepaart gegen g2-b38sN in keiner der 24 Zellen R3 bis R5 ein Unterschied nachweisbar; die Stufen erreichen das Minimum in R4 / R5 eine Epoche frueher (an Epoche 1 in R5 in allen acht Laeufen signifikant besser, an Epoche 2 weg), der Verfall in R5 ist in allen acht Laeufen groesser, die gelernte Streuung schrumpft ueber die Epochen wie beim Bezug, Train/Val-Luecke unveraendert; die breiten Stufen `b` / `d` sind in R1 bis R4 um 0,01 bis 0,07 weniger scharf; keine Arena, keine weitere Stufe; par.5d ERGEBNIS g2-b47), g2-b48 (Runden 1 und 2 duenner; GELESEN, traegt NICHT: R1 und R2 am besten Stand in beiden Seeds signifikant schlechter, R3 bis R5 am besten Stand ohne Unterschied, Verfall R3 bis R5 in allen zwoelf Zellen groesser als bei g2-b35, Kopf in R1 frueh schaerfer; keine Wiederholung auf 128, keine Arena; par.5d ERGEBNIS) g2-b51 (parametrischer Wertkopf: der Kopf gibt Lage und Skala der Rest-Margin aus, die 111 Bereiche werden daraus gerechnet; Stufe `b` mit eigener Skala je Seite; registriert par.5e, Bau nach der g2-b47-Reihe) und g2-b49 (Form-Ziel aus Lehrer bzw. Suche; fuer `c` wird das Record-Feld gebaut: zwei Momente der Blatt-Margin bis zur Wurzel, `root_margin_mean` / `root_margin_sq_mean`, Suche, Records und Export gebaut, Wheel installiert, Anker-Drift gruen, Probe gezaehlt; offen der Korpus-Leser; der Arm selbst ist fuer g3 vorgemerkt, `PREREG_entity_g3_window.md` par.6), par.5d. Danach die
Folgearme; die Kette kennt `-Arm b40`. Der
Nutzer hat am 2026-12-04 g2-b35 und die Folgearme zur selbststaendigen Eintaktung freigegeben, Phase 2 mit 8 Epochen
(`PREREG_entity_shared_base_towers.md` par.5).
**Richtung (Nutzer-Entscheid):** Nutzer 2026-12-05 abends, auf die Frage nach dem Erzeuger von g3: *"ich wuerd gerne bei den zwei tuermen bleiben. ich denk wir bekommen das soweit hin"*. Die Tuerme bleiben die Bauform, auf die g2 hinarbeitet (UEBERHOLT 2026-12-08: Tuerme-Aeste zurueckgestellt, Tuerme-Prereg ENTSCHIEDEN, `PREREG_entity_shared_base_towers.md` par.13 und par.14; g3 mit dem gemeinsamen Netz); Bisher einziger Arena-Befund der Tuerme: g2-b41 verliert gegen g2-b28. Praezisiert am selben Abend (Nutzer, auf die Frage, ob g2-b30 als Messlatte dazugehoert): *"nein ist nicht wirklich relevant. ziel fuer g2 waere es eine konfiguration/ast zu finden der besser ist als g1-b58."* Messlatte der Generation ist damit der Erzeuger g1-b58, nicht g2-b28 oder g2-b30; der Fortschritts-Lauf gegen g1-b58 ist fuer keinen Arm mit fester Laenge gespielt. Eine Erzeuger-Abschaetzung fuer g3 steht noch aus.
**Kennzahl-Pruefung des Wert-Turms (registriert 2026-12-05, `PREREG_entity_value_metric_validation.md`):** ob ein Brier-Unterschied im Wert-Turm das Spiel bewegt, war bis W1 nicht gemessen; die Arme des Wert-Programms unterscheiden sich um rund 0,001, der Verfall betraegt 0,01 bis 0,02. Massstab ist die Wert-Tausch-Arena (zwei Staende derselben Basis, nur der Wert-Turm verschieden, Blatt `eu` ohne A1, feste 200 Paare je Seed; Kette `tools/chains/entity_g2_value_swap_arena.ps1`). Paare W1 (g2-b35sN_p2row Epoche 1 gegen 8) und W2 (gegen den Wert-Turm aus Phase 1) sind Pflicht, W3 / W4 danach; Kandidaten K1 bis K8 (Brier, Steigung, U-Brier, Log-Verlust, CRPS, Trennschaerfe, Streuung, Geschwister-Kennzahlen auf der Suche). **W1 ist ENTSCHIEDEN in Richtung des Brier (2026-12-06, par.8.3):** Epoche 8 verliert gegen Epoche 1 desselben Netzes gepoolt mit -16,71 Punkten Margin je Partie (80 Bloecke, 800 Partien, z -29,3; Seed 1 -17,29, Seed 2 -16,12), Siege 138:662; der Verlust sitzt in R2-R4 (Tiling-Punkte, Strafleiste, weniger volle Spalten: rund 0,6 bis 0,8 gegen 1,0 bis 1,1 je Partie). Der Wert-Turm bewegt das Spiel also stark, und ein Brier-Abstand von 0,013 bis 0,022 zeigt in die richtige Richtung; Groessenordnung rund 12 bis 13 Margin-Punkte je 0,01 Brier (HERLEITUNG aus einem Paar). Ob Abstaende von 0,001 sichtbar sind und welche Kennzahl neben dem Brier traegt, ist weiter offen (W2, W3 / W4, Sichtung par.7, K8). **Sichtung gelesen (2026-12-06, par.7):** ueber 176 Staende ordnen in R3 und R4 alle Kennzahlen praktisch wie der Brier (Spearman 0,89 bis 1,00); Abweichungen nur in R1, R2 und R5, vor allem bei Steigung, Breite und Abdeckung, und kein Paar im Bestand, an dem eine Kennzahl dem Brier in R2-R4 deutlich widerspricht. Kein zusaetzliches Arena-Paar; der Brier je Runde bleibt innerhalb derselben Basis die Arbeitskennzahl fuer die Richtung. Reihenfolge jetzt W4 (Aufloesung bei 0,001 bis 0,003) vor W2; warum g2-b41 trotz unauffaelliger Wert-Kennzahlen verliert, beantwortet keine dieser Kennzahlen (Kandidat K8). Nebenbefund: die erste native Tuerme-Arena (Seed 2) war mit 28,2 s je Partie nicht schneller als tract (26,7 s), beide gebremst; Vergleich auf freier Maschine steht aus. **K8a (Zugabweichung) GEBAUT 2026-12-06** (`tools/probes/value_tower_move_divergence.py`, misst ueber die Auswahl-Funktion der Arena mit Spec): je 500 Stellungen ziehen die zwei Wert-Tuerme an W1 an 0,540 / 0,580 (Seed 1 / 2) verschieden, an W4 (Brier-Abstand rund ein Zehntel) an 0,434 / 0,440, Rauschboden der Suche 0,178 / 0,200. K8a laeuft also nicht proportional zum Brier-Abstand; **W4-Arena (2026-12-06, g2-b35 Epoche 1 gegen Grundform g2-b38 Epoche 2):** gepoolt -2,46 Punkte fuer die Grundform (z -3,12, 80 Bloecke), aber Seed 1 -5,40 (z -5,03) und Seed 2 +0,47 (z +0,49); Brier-Abstand (0,001 bis 0,002) und K8a sind in beiden Seeds gleich, unterscheiden die Seeds also nicht. Bei Abstaenden dieser Groesse sagt keine Offline-Kennzahl die Margin eines Netz-Paars voraus, K8a misst Verschiedenheit und taugt nicht als Tor (par.8.4); K8b nicht gebaut. Nutzer-Entscheid 2026-12-06: die Folgearme bleiben auf 128 kalt. **W3-Arena (g2-b38 Epoche 1 gegen Epoche 8):** gepoolt -12,04 Punkte (z -18,1, 80 Bloecke), Seeds einig (-11,09 / -12,99); der Verfall kostet auch auf Breite 128 rund 12 Punkte, die Umrechnung Brier zu Margin ist je Paar verschieden (12 bis 21 Punkte je 0,01), par.8.5. Nutzer 2026-12-06: K8a bleibt Zusatzgroesse, bis sie verifiziert ist (`PREREG_entity_value_metric_validation.md` par.6).
**EXKLUSIV-REGEL NACHGEMESSEN 2026-12-05 (Nutzer-Auftrag):** dieselben 20 Partien (g2-b28s2 gegen g2-b30s2, Bloecke
1-2, 14 Threads, parallel) exklusiv und neben sechs `cargo build --release` plus GPU-Training wiederholt, beide Male
Feld fuer Feld GLEICH mit dem Originallauf; 23,8 gegen 31,4 s je Partie. Nebenlast kostet auf dieser Bauform nur
Laufzeit. Regel umgeschrieben in `CLAUDE.md` ("Messungen laufen EXKLUSIV", Stand 2026-12-05), `docs/working_rules.md`,
`docs/pitfalls.md`; Sonde `tools/probes/arena_load_bytecheck.py`. Der Skill `mosaic-measurement-run` traegt den alten
Wortlaut noch (diese Sitzung darf `.claude/` nicht aendern).
**Gleichzeitige Brett-Aufrufe GEBAUT und geprueft:** `tools/paired_gating.py --board-calls {sequential,parallel}`
(Standard `sequential` = Bestand; `parallel` teilt die Threads 7+7 auf zwei eigene Pools). Byte-Vergleich
(`tools/probes/paired_gating_board_calls_bytecheck.py`, Artefakt `evaluations/paired_gating_board_calls_bytecheck.json`):
ein Block g2-b28s1 gegen g2-b30s1 (5 Paare = 10 Partien, tract, Seed 20263101) in beiden Betriebsarten GLEICH, alle
Record-Felder. Wanduhr 316,4 s gegen 239,3 s (-24 %), CPU 1.472 s gegen 2.074 s (+41 %), beide neben dem
GPU-Training gemessen (GEBREMST, keine Planungsgroesse). Block 1 stimmt im Ergebnis mit Block 1 von Seed 1 (altes
Wheel) ueberein (7:3, Paare 2/0/3, LLR +0,525); Feld fuer Feld gegen Seed 1 NICHT verglichen. Grenze: EIN Block;
Wanduhr-Notdeckel in `round_transition.rs` koennten unter Last anders feuern (Hinweis des Subagenten, ungeprueft).
**Mit NATIVER Inferenz ist `parallel` langsamer (gemessen 2026-12-06, Nutzer-Auftrag: die langsamen festen Arenen untersuchen):** derselbe Block von 10 Partien @400, 14 Threads, neben einem GPU-Training (GEBREMST, das Verhaeltnis zaehlt): Einzelnetze g1-b58 gegen g2-b28s1 nacheinander 10,2 s je Partie (454 s CPU), parallel 12,2 s (995 s CPU); Tuerme g2-b41s1 gegen g1-b58 15,2 s (698 s CPU) gegen 20,6 s (1.722 s CPU); auch mit 3+3 und 4+4 Threads bleibt parallel langsamer (14,1 bzw. 15,0 gegen 10,1 bzw. 10,0 s). Partien in allen vier Vergleichen GLEICH. Artefakte `evaluations/artifacts/board_calls_native_*.json`. Folge: die Ketten `entity_g2_progress_arena.ps1` und `entity_g2_value_swap_arena.ps1` stehen auf `sequential`; die Fortschritts-Laeufe und W1 Seed 2 liefen noch mit `parallel` (13 bis 28 s je Partie). Ursache nicht untersucht (Maschine: 6 Kerne, 12 logische Prozessoren, ausgelesen); die Untersuchung ist als `PREREG_arena_concurrent_board_calls.md` registriert und liegt nach Nutzer-Entscheid in g3 oder spaeter.
**ABNAHME DER BAUTEN, 2026-12-04 abends (alles in dieser Sitzung ausgefuehrt, Maschine war frei):** Python-Tests 133/133
gruen (`python -m unittest` ueber test_entity_towers_net, test_entity_role_ablation_probe, test_entity_capacity_probe,
test_train_manifest_flags, test_train_recipe, test_margin_dist_head; zwei Tests selbst berichtigt: `dynamo=False` im
Export-Test, Quelltext-Pruefung der Optimierer-Zeile). `cargo test --release`: 983 bestanden, 0 fehlgeschlagen, 28
ignoriert. Wheel neu gebaut und installiert. Bitvergleich des Einzelnetz-Pfads alt gegen neu: BITGLEICH (g2-b28s1,
g2-b25s1, g1-b58, je 64 Zustaende, alle Ausgaenge; `tools/probes/native_bit_snapshot.py`, Schnappschuss
`evaluations/artifacts/native_bit_snapshot.json`). Anker-Invarianz Drift-Modus: GRUEN, 1.763 Schritte
(`frozen_verify_hv4_anchor.json`); Konservierungs-Modus nicht gelaufen. Native Paritaet des zusammengesetzten Netzes
g2-b30s1: BESTANDEN, groesste Abweichung 5,7e-5 (Policy), A1-Bloecke 0 falsch (`actor_critic_native_parity_g2-b30s1.json`).
NICHT geprueft: native Paritaet eines Tuerme-Netzes (es gibt noch keinen trainierten Stand), `towers_parity.py`,
tract-Laden eines Tuerme-Netzes, die Sonden selbst auf echten Netzen. `actor_critic_parity.py` Pruefung 5 ist auf
"nur Bericht" umgestellt (Folgearbeit 1 unten erledigt).
**LAEUFT seit 2026-12-04 18:00: g2-b31 Training beider Seeds auf der GPU** (Terminal-Tab, Kette
`tools/chains/entity_g2_b31.ps1`, Cache-Schluessel ff513b06368d bestaetigt). Folgearbeit 2 unten (Einheit `game` in
`round_block_probe.py`) ist vor dem A1 auf g2-b31 noch offen.
REGISTRIERT 2026-12-04 (Nutzer), nicht gebaut: g2-b11 (Wertkopf 32 statt 64) wechselt in die Tuerme-Bauform,
Phase 2 auf `g2-b35sN_p1`, kalt, gegen g2-b36 (`PREREG_entity_shared_base_towers.md` par.5b); der Knopf fuer die
Kopfbreite fehlt in `train.py`. Ebenso registriert, nicht gebaut, beide NACH g2-b35: g2-b12 (g2-b35 ohne
`points`-Verlust in Phase 1) und g2-b39 (zusaetzlicher `opp_points`-Kopf an der geteilten Basis, nur im Training;
selber Absatzblock par.5b "Hilfskoepfe an der geteilten Basis"). Der Zeile-1-Kopf der Prereg wird nach der Arena nachgezogen (Index-Generator ist Last). **Rundenkoepfe auf Rundenergebnis (2026-12-06):** eigene Prereg `PREREG_entity_round_result_heads.md` (Arm g2-b62, vierte Zielquelle `d`, Naht-Empfehlung: Rest vom Lehrer am Start der Folgerunde); nichts gebaut. Vorab-Auszaehlung dort par.5: Rundenmargin und Rest sind bis Runde 3 unkorreliert (n = 800 Arena-Partien), R4 gegen R5 negativ. **Hilfskoepfe `points` / `opp_points` (2026-12-06):** eigene Prereg `PREREG_entity_aux_heads.md` (Arme g2-b59 / g2-b60 / g2-b61 ausgehend von g2-b53, zweite Maschine); nichts gelaufen, Verlustgewichte offen. Reihenfolge (Nutzer): erst g2-b44 und g2-b45, dann die Hilfskopf-Arme. (Stand 2026-12-08: Verlustgewichte Kendall, Arme zurueckgestellt, Datei auf die allgemeine Frage umgewidmet; Tuerme-Prereg ENTSCHIEDEN, par.14.) **Reihenfolge ab 2026-12-07 (Tuerme-Prereg par.10, Absatz "REIHENFOLGE"):** zweite Maschine g2-b53, Arena A1 gegen ohne A1 (g2-b53 gegen g2-b38), g2-b44, g2-b45; erste Maschine Rest g2-b55 / g2-b57, g2-b54 (freigegeben, Bezug mit gleicher Lernrate, Bloecke mit `-BlockLr 0.00005`), Bau g2-b45, g2-b56 nur, wenn g2-b55 nicht verliert. **ERGEBNIS g2-b55 (2026-12-07, Arena t1):** g2-b51a mit parametrischem Kopf und parametrischen Bloecken VERLIERT gegen g2-b28, gepoolt -3,31 Margin je Partie (SE 0,70, z -4,71, 80 Bloecke; Seed 1 -3,68, Seed 2 -2,94), Rueckstand in Runde 1 und Runde 5, bei vertikalen Punkten und Spezialfeldern (Tuerme-Prereg par.10, "ERGEBNIS g2-b55"). Die Arena trennt Kopfform, Bloecke und Lernrate nicht (g2-b53, g2-b54 fehlen). g2-b56 liegt beim Nutzer zur Streichung. **ERGEBNIS g2-b57 (2026-12-07, Arena t2):** g2-b52 (weiches Form-Ziel) mit weichen Bloecken VERLIERT gegen g2-b28, gepoolt -4,97 (SE 0,71, z -6,97, 80 Bloecke; Seed 1 -5,79, Seed 2 -4,14), Rueckstand in Runde 1 und 2, bei Spezialfeldern und vertikalen Punkten. A1 fuer g2-b53 und g2-b54 ist gelaufen (Paritaet bestanden, offline in Runde 1 und 2 signifikant); ihre Arenen t3 / t4 gegen g2-b28 laufen aus `tools/chains/entity_g2_a1_arena_b53_b54_queue.ps1` und sind ueber das Teilartefakt fortsetzbar.
REGISTRIERT 2026-12-04, Code geschrieben, Unit-Tests gruen, auf echten Netzen nicht gelaufen: Nutzungskarte der Breite als Erweiterung der
rollenbezogenen Sonde (welcher Anteil der Einheiten je Schicht traegt welchen Verbraucher, je Runde und Phase; par.5b
"Nutzungskarte der Breite", Diagnose ohne Verdikt). GEPLANT danach: rollenbezogene
Auslastungssonde (par.5b "Rollenbezogene Auslastungssonde", registriert, nicht gebaut; Sonde und Karte seit 2026-12-08 in `PREREG_entity_capacity_probe.md` par.2 und par.3).
REGISTRIERT, Unit-Tests gruen, Training LAEUFT seit 18:00 (Nutzer 2026-12-04 *"Ja, b31 starten"*: beide Seeds auf der GPU nach gruenen Tests, parallel zur Arena g2-b30 Seed 2): g2-b31 (Wert-Unterstichprobe auf
Partie-Ebene) (par.5b "g2-b31", seit 2026-12-08 `PREREG_entity_g2_lambda_sweep.md` par.7). GESTRICHEN (Nutzer
2026-12-04): g2-b32, g2-b33, g2-b34 (zwei ganze Netze; Fehllesung des Koordinators, gemeint war g2-b35). g2-b30 ist nur eine untere Schranke (zusammengesetztes Netz, Lesegrenze dort). Dazu g2-b35 (EIN Netz: geteilte Basis S1 mit `points`,
Policy-Turm S2, Wert-Turm S3, ohne `opp_points`; eigene Prereg `PREREG_entity_shared_base_towers.md`): registriert, Schnitt entschieden (geteilt ist alles
vor der Fusion, je Turm eine eigene Fusion), `points` und Policy erreichen S1, der Wert-Turm liest S1 abgeklemmt und wird danach auf der eingefrorenen Basis
trainiert, Warmstart aus g1-b58 (Nutzer 2026-12-04); Bauform vollstaendig entschieden; Code geschrieben (Subagent), Unit-Tests gruen, kein Lauf (dort par.5). REGISTRIERT, Unit-Tests gruen, kein Lauf (Nutzer 2026-12-04 *"Ja mach das"*): g2-b36/b37/b38, Breite des Wert-Turms in Phase 2 (512 kalt als Kontrolle, 256, 128; dort par.5b).
IN ARBEIT (drei Subagenten, nur Code, kein Build solange die Arena laeuft; Nutzer 2026-12-04 *"ja alles bauen"*, *"bau was
eigenes als tract"*): (a) native Inferenz fuer das Akteur/Kritiker-ONNX (engine/src/entity_infer.rs, net.rs, neue Sonde
`tools/probes/actor_critic_native_parity.py`), (b) Trainingsknoepfe fuer g2-b31 (Partie-Maske) und die Tuerme
(Verlustgewichte je Rolle) samt Rezepten, (c) `tools/probes/entity_role_ablation_probe.py`. Im Fenster ohne Messlauf
(nach der g2-b30-Kette Seed 1): cargo test, Wheel-Bau, Anker-Invarianz, Python-Tests, Paritaet, die zwei Nachrechnungen
(Beimischung an Epoche 1, neue Leseregel; Stand 2026-12-08 noch offen, `PREREG_entity_g3_window.md` par.11 B) und die rollenbezogene Sonde; danach g2-b30 Seed 2 weiter ueber tract.
STAND 2026-12-04 abends: alle drei Bauauftraege kompiliert und getestet (Block "ABNAHME DER BAUTEN" oben).
Bekannte Folgearbeiten vor dem ersten Einsatz: (1) `tools/probes/actor_critic_parity.py` Pruefung 5 verlangt, dass die
native Inferenz das zusammengesetzte ONNX ABLEHNT; nach dem Wheel-Neubau laedt sie es, die g2-b30-Kette Seed 2 hielte
dort an: Pruefung vor dem Start von Seed 2 anpassen. (2) `tools/probes/round_block_probe.py` bricht bei der Einheit
`game` ab (A1 bildet die Maske nur zeilenweise nach): vor einem A1 auf g2-b31 oder einem Kritiker mit Partie-Maske
erweitern. (3) Docstring und `inferenzpfad`-Feld in `tools/export_actor_critic_onnx.py` sagen noch "nur tract".
(4) Neue Flags `--margin-value-subsample-unit`, `--policy-weight`, `--opp-points-weight`; Rezepte
`models/entity_g2_b31.recipe.json`, `models/entity_g2_towers.recipe.json` (Klassen fuer g2-b35 dort nur vorbereitet).
Mitlesepunkt der Trainings: `engine_config.num_actions` 451 im Manifest (Wheel dieser Maschine traegt S1,
g2-b25 lief auf der zweiten Maschine mit 415), das Netz wird mit `config.py` NUM_ACTIONS 415 gebaut (`train.py:2228`);
dass das Wheel im Training sonst nichts beruehrt, ist HERLEITUNG, dem Nutzer gemeldet.

**Auf der zweiten Maschine (vom Nutzer betrieben, nur lesend und nur auf Anweisung anfassen):** g2-b25 ist auf beiden
Seeds samt Folgekette durch und abgenommen, g2-b26 ebenso samt Arenen (`PREREG_entity_g2_value_head_retrain.md` par.3 "ERGEBNIS g2-b26 und 2x2").
Arena g2-b25 gegen g2-b01 dort ERLEDIGT (2026-12-04, Artefakte in `evaluations/artifacts`, `PREREG_entity_g2_carrier_mask_arena.md` par.3). Danach: Paket g2-b13 / g2-b14 mit Zwilling
g2-b29 (Anweisung `tools/chains/entity_g2_package_remote.md`; Wheel, Anker-Invarianz und 920er-Paritaet gruen; b14 auf
dem Teilfenster mit Chip-Feldern, par.5b). S1-Python-Teil (451) erst nach diesen Trainings.
**Paket g2-b13 / g2-b14 / g2-b29 FERTIG und registriert (2026-12-07, `PREREG_entity_g2_window.md` par.5b "ERGEBNIS Paket", seit 2026-12-08 `PREREG_entity_g2_input_package.md` par.2):** g2-b13 (Eingangsskalierung) offline neutral, in g2 nicht uebernommen, Standard der g3-Netze (`PREREG_entity_g3_window.md` par.8); g2-b14 (Chip-Gedaechtnis) verliert gegen den Zwilling g2-b29 (Margin -2,07, z -2,63, 80 Bloecke) und wird in g3 als eigener Ast wiederholt.

**Stand 2026-12-03 (Zahlen in den genannten Absaetzen):**
- g2-b01 beide Seeds: gegen g1-b58 nicht unterlegen, Margin +2,16 (aus fruehgestoppten Toren, nach der Leseregel
  vom 2026-12-03 nur HINWEIS auf Fortschritt, g2 par.9); Tessa-Marke H0 (g2 par.9).
- **Regel 2026-12-03:** Tor = nicht schwaecher (Fruehstopp erlaubt); Fortschritt = eigene Aussage ueber die Margin bei
  fester Laenge (KI-Untergrenze ueber 0); Arm-Vergleiche immer feste Laenge mit mitgeschriebenem SPRT
  (`docs/working_rules.md`, "Fruehstopp oder feste Laenge in der Arena"). **Fortschritts-Lauf g2-b28 gegen g1-b58 (2026-12-06, je 200 Paare fest, beide Seeds): FORTSCHRITT**, Margin Kandidat minus g1-b58 gepoolt +4,33 Punkte je Partie (SE 0,58, z +7,51, 95-%-KI +3,20 bis +5,46, 80 Bloecke; s1 +4,86, s2 +3,80), Siege 482:318; mehr volle Spalten (rund 1,08 gegen 0,85), mehr Plattenpunkte (+1,88 / +1,29), mehr Strafe, Runde 1 geht an g1-b58 (g2 par.9 "ERGEBNIS (a)"). **g2-b41 (Tuerme) gegen g1-b58: ebenfalls FORTSCHRITT**, gepoolt +2,72 (SE 0,60, z +4,56, KI +1,55 bis +3,89, 80 Bloecke; s1 +2,64, s2 +2,80), Siege 444:356; Gewinn bei Spezialfeldern und Tiling ab R4, kein klarer Spaltenvorsprung, R1 bis R2 gehen an g1-b58 (g2 par.9 "ERGEBNIS (b)").
- Dosispruefung OFFLINE: Maske faellt (Policy datenhungrig), Wert-Kurve offen, Stufe 4.000 Nutzer-Entscheid (`PREREG_entity_g2_dose_curve.md` par.7b).
  In der ARENA verliert der Stand g2-b25 (Epoche 7), g2-b28 (Epoche 2) zeigt keinen Unterschied zu g2-b01 (naechste
  Punkte); ob die Maske damit faellt, ist ein offener Nutzer-Entscheid.
- **g2-b10** (Rumpf der Policy-Epoche eingefroren, Wert-Hauptkopf samt A1 neu, `round_block_probe.py --retrain-main-head`):
  s2 gegen das A1-Netz H0 nach 50 Paaren, 56:44, Margin +0,68 (z +0,37); s1 Deckel 200 Paare ohne Entscheid, 194:206,
  Margin +0,135 (z +0,46), b10s1 unterscheidet sich vom A1-Netz nur im R5-Wert. Beide nicht signifikant; s2 NICHT
  nachgespielt (Nutzer: *"Nein, so lassen"*). Kosten: b10 ersetzt A1 und kostet je Arm rund 8-9 min mehr (1.065-1.102 s
  gegen 580-665 s). Schranke fuer die Rueckrichtung (Policy-Minimum vor Brier-Minimum: kein b10) in par.5b.
- **g2-b25 gegen g2-b01, ERGEBNIS 2026-12-04 (`PREREG_entity_g2_carrier_mask_arena.md` par.3): b25 schadet, die Traeger-Maske bleibt.** Margin b25 minus
  b01 (Punkte je Partie, feste 200 Paare je Seed, Block-SE): s1 -1,78 (z -1,84), s2 -2,60 (z -2,36), gepoolt -2,19,
  SE 0,73 (80 Bloecke), z -3,00, KI [-3,62; -0,76]. Verlust beim Legen (Tiling-Punkte b01 +2,84 / +2,35) und an der
  Strafleiste (b25 rund +1,0 / +0,9), Plattenpunkte gleich. s1-Nachspiel lief unter Nebenlast (Vermerk im Artefakt).
  Geprueft ist "ohne Maske an Policy-Epoche 7" (Brier dort schlechter); "Maske allein" siehe naechster Punkt. b25 ist
  damit durch.
- **g2-b28 gegen g2-b01, ERGEBNIS 2026-12-04 (`PREREG_entity_g2_carrier_mask_arena.md` par.4): kein Arena-Unterschied nachgewiesen.** Margin b28 minus b01
  (Punkte je Partie, feste 200 Paare je Seed, Block-SE): s1 +0,85 (z +0,97), s2 +1,19 (z +1,43), gepoolt +1,02,
  SE 0,60 (80 Bloecke), z +1,70, KI [-0,16; +2,19]. Die Maske allein (Epoche 2, Brier wie g2-b01) schadet nicht
  nachweisbar; der Verlust von b25 haengt an der spaeten Epoche (Hinweis, kein direktes Paar: b28 minus b25 je
  gemeinsamem Block +3,20, SE 1,00, z +3,19). b28 mit mehr Rundenstrafen (beide Seeds signifikant), beim Legen eher
  vorn (s1 signifikant); Plattenpunkte und `total_floor` nicht signifikant. **Masken-Entscheid ZURUECKGESTELLT (Nutzer 2026-12-04:
  *"ich kann derzeit noch nicht entscheiden ob die maske faellt. die datenlage ist nicht signifikant."*):** die Maske
  bleibt bis auf Weiteres im Rezept, der Vorbehalt in g3 par.4 steht weiter. g2-b28 bleibt Bezugspunkt und Seite A der Sweep-Arenen.
- **g2-b25** (ohne Traeger-Maske, Epoche 7): gegen g1-b58 in beiden Seeds nicht unterlegen, gepoolt Margin -0,02
  (56 Bloecke, SE 0,69); mehr Plattenpunkte, mehr Strafleiste (s2 je signifikant). Tessa s2 klar vorn (Margin
  Tessa +10,1, 20 Paare). A1 auf Epoche 7 in R1-R4 deutlich besser als der Hauptkopf (par.5b). Epochenverlauf: am
  Arena-Stand Policy-Val besser als g2-b01 (-0,06 / -0,07), Brier schlechter (+0,009 / +0,007, g2-Val-Split); ohne Maske
  ueberpasst der Wert schneller. Folge (PLAN): lambda-Sweep ohne Maske mit neuem Punkt 1,0 = g2-b27, und Arena g2-b28 (b25 Epoche 2 mit A1) gegen g2-b01 als Test "Maske allein" (beides par.5b; die Arena g2-b28 ist gespielt, Ergebnis im Punkt oben). **Auswahlregel des Arena-Stands** (par.5b, Nutzer 2026-12-03): Policy-beste
  Epoche unter denen, deren Brier (Tessa-Val, R3-R5, gepaart) nicht schlechter ist als der Bezugspunkt; offline wird nur
  ausgesiebt, jeder bestehende Sweep-Punkt geht in die Arena gegen g2-b28. Rezept und Kette des Sweeps liegen vor
  (`models/entity_g2_lambda_sweep.recipe.json`, `tools/chains/entity_g2_lambda_sweep.ps1`), nichts gestartet.
- **g2-b26** (b10-Verfahren auf b25): offline wirkungslos (s2 Fruehstopp Epoche 0, Netz = b25s2; s1 R5 n.s.).
  **2x2-Interaktion** in keinem Seed nachgewiesen: s2 -0,85 (z -0,45), s1 nach Nachspiel auf 200 Paare +1,26 (z +1,28);
  b26 gegen b25 s1 +1,39 (z +1,51). b10 hatte schon auf b01 kein Arena-Signal (par.5b). **g3 par.5:** Pflicht-Lesepunkt Paket gegen Summe der Einzeleffekte.
- **Auslastungssonde des Entity-Netzes, ERGEBNIS 2026-12-04 (`PREREG_entity_capacity_probe.md`, Diagnose ohne Verdikt ueber Spielstaerke):**
  an g2-b25s{1,2} Epoche 2 und 7 (n = 20.000 Val-Zeilen je Netz, 4.000 je Runde) zeigen Rumpf und Fusion keinen
  Hinweis auf ueberschuessige Breite (`n_pc_99` 0,58-0,94 der Einheiten an Epoche 7), Epoche 7 ist breiter als
  Epoche 2; tot sind 23-33 % der 64 Einheiten der versteckten Wertkopf-Schicht. 83 % der Parameter sitzen in
  Flach-Zweig und Fusion, 1,9 % im Attention-Rumpf. g2-b30 (Akteur/Kritiker): Arenen laufen (siehe oben).

**ERSTE AUFGABE DER NEUEN SITZUNG (Reihenfolge):**
0. **ERLEDIGT 2026-12-04 (Trainings, Auswertung, A1 und Arenen der drei Arena-Staende, Ergebnis oben).** Urspruenglicher Auftrag: **lambda-Sweep ohne Maske auf der Hauptmaschine** (Nutzer 2026-12-03: *"wir werden auf dieser maschine dem lambda
   sweep angehen"*; ein Startbefehl ist NICHT erteilt, also erst fragen). Vorlage: `PREREG_entity_g2_lambda_sweep.md` par.1, Absatz "Umstellung des
   Sweeps und Punkt 1,0", und g2 par.5b "Auswahlregel des Arena-Stands". Rezept `models/entity_g2_lambda_sweep.recipe.json`, Kette
   `tools/chains/entity_g2_lambda_sweep.ps1` (8 Trainings: g2-b27 / b18 / b17 / b08, erst Seed 1, dann Seed 2; nur
   syntaktisch geprueft, nie gelaufen). Start im Terminal-Tab mit Waechter, vorher `/mosaic-measurement-run`. Abbruch
   statt Neumerge, wenn das Log nicht `Schluessel ff513b06368d bestaetigt` zeigt (UNGEPRUEFT, ob lambda den
   Cache-Schluessel aendert). Keine gemessene Dauer auf dieser Maschine (zweite Maschine: g2-b25 2.608 s und 4.070 s).
   Danach je Punkt die Auswahlregel (Tessa-Val-Auswertung der Epochen-Checkpoints, gepaart gegen g2-b25 an der Epoche
   von g2-b28), A1, Arena gegen g2-b28. Auswertungskette gebaut, nie gelaufen:
   `tools/chains/entity_g2_lambda_sweep_select.ps1` (Auswahlregel je Punkt und Seed, Diagnose
   `tools/probes/lambda_sweep_readout.py`); A1 und Arena sind nicht gebaut; die Arenen der Sweep-Punkte gegen g2-b28
   sind freigegeben (Nutzer 2026-12-04: *"arenen kannst fahren nach eigenem ermessen der sweep punkte gegen g2-b28"*),
   Auswahl nach der Auswahlregel, Bauform wie in par.5b registriert.
   Die Kette wertet zusaetzlich g2-b25 an allen acht Epochen aus, die Diagnose baut daraus die Rundentabelle
   (Brier je Runde, Epoche und lambda, gepaart gegen 0,3 an derselben Epoche; `PREREG_entity_g2_lambda_sweep.md` par.2 "Rundentabelle des Sweeps").
   **Train/Val-Brier-Test: ERLEDIGT 2026-12-04** (`PREREG_entity_g2_lambda_sweep.md` par.5 "Train/Val-Brier-Test nach dem Sweep", Artefakt
   `evaluations/artifacts/train_val_brier_readout.json`, alle Pruefungen PASS). Beide Lesungen gestuetzt: bei lambda 1,0
   faellt der Train-Brier von Epoche 1 bis 8 um -0,056/-0,057 (KI ganz unter 0), der Val-Brier steigt um +0,032/+0,028
   (s1/s2); der Wertkopf lernt die Ausgaenge seiner Trainingspartien auswendig, keine Drift. Die Luecke Val minus Train
   an Epoche 8 waechst in beiden Seeds streng mit lambda (0,15: 0,030/0,026; 1,0: 0,097/0,094; benachbarte KI
   ueberlappen). Grundmenge je Checkpoint 82.413 Val- und 82.584 Train-Zustaende aus je 40 Dateien derselben Klasse,
   Einheit mittlerer quadratischer Fehler je Zustand. Kosten: 833 s Wanduhr fuer 80 Checkpoints auf beiden Mengen.
   Folgerungen fuer das Rezept sind nicht gezogen (Nutzer-Entscheid).
0b. **g2-b28 auf der zweiten Maschine** (b25 Epoche 2 mit A1, Arena gegen g2-b01, feste 200 Paare): Anweisung
   `tools/chains/entity_g2_b28_remote.md`, Skript `entity_g2_b28_remote.ps1`. **ERLEDIGT 2026-12-04:** A1, Paritaet
   und Arena beider Seeds gelaufen, Ergebnis oben und in `PREREG_entity_g2_carrier_mask_arena.md` par.4; Artefakte und `g2-b28sN.spec.json` sind auf die
   Hauptmaschine uebernommen (Hashes gleich), ebenso die Netze `alphazero_g2-b28sN.pth` und `_leafeu.onnx` samt
   `.ref.txt` (SHA256 gleich, unter `models/`). Die `_p_ep2`-Checkpoints liegen dort (gelistet 2026-12-04, alle 16 Epochen-Checkpoints beider
   Seeds); der Ersatz g2-b20 entfaellt. Beide `_p_ep2` liegen seit 2026-12-04 auch auf der Hauptmaschine unter
   `models/` (SHA256 gleich), als Bezugspunkt der Auswahlregel des Sweeps. Anweisungen fuer die zweite Maschine ohne `git pull`-Schritt schreiben (Nutzer 2026-12-03).
0c. **Offene Frage des Nutzers, nur angefangen:** *"gibt es sonst im repo eigentlich validierungssaetz aus alten
   generationen die keiner mehr braucht?"* Gezaehlt: in `data/` liegen 46 Val-Listen `window_v23..v35*_val.txt` (plus
   `.valfrac`-Dateien) aus der 2D-Linie neben den Listen der Entity-Linie (`window_entity_g1_k12_val.txt` = fester
   Tessa-Val-Satz, wird gebraucht; `window_entity_g1_dagger_val.txt`; sechs `window_entity_g2*_val.txt`). NICHT
   geprueft: welche Listen noch von Rezepten, Ketten oder Werkzeugen gelesen werden, ob die gelisteten `.pkl` noch
   liegen und welche Val-Caches dazugehoeren. Nichts loeschen ohne pfadgenaue Freigabe und restic-Beleg.
1. g2-b25, g2-b26, die 2x2-Diagnose und die Arena g2-b25 gegen g2-b01 ERLEDIGT (par.5b). Erledigte Arme sind in der
   Armtabelle von par.5b durchgestrichen (b01, b10, b19-b22, b25, b26).
2. (entfaellt, Arena b26 gegen b25 gelaufen)
3. Nutzer-Entscheide 2026-12-04 (g2 par.5b "Nutzer-Entscheide 2026-12-04"; seit 2026-12-08 erledigte Punkte in `PREREG_entity_g2_lambda_sweep.md` par.6, offene Nr. 2 und Nr. 5 seit 2026-12-08 in `PREREG_entity_g3_window.md` par.11 B): kein Punkt unter lambda 0,15; Leseregel
   "lambda je Runde" neu gefasst (Differenz der Differenzen, Nachrechnung steht aus); Arm g2-b31 (Wert-Unterstichprobe
   auf Partie-Ebene) registriert, Bau und Lauf freigegeben; keine Diagnose-Arena Epoche gegen Seed; "Beimischung
   noetig" an Epoche 1 nachrechnen (steht aus); pdose auf 4 Epochen gestrichen; die drei Festlegungen der Auswahlregel
   bestaetigt. ENTSCHIEDEN (Nutzer 2026-12-04): g2-b10 und g2-b26 sind durch, b10 wird KEIN Rezept-Standard, abgeloest
   durch die zwei Tuerme (g2-b35). FREIGEGEBEN, Bau nach der g2-b30-Kette Seed 1: die Paar-Arena spielt beide
   Brett-Aufrufe eines Blocks gleichzeitig, Byte-Vergleich der Records vorab. NOCH OFFEN:
   Stufe 4.000 der Wert-Kurve; harte Sperre der g2-Trainingskette ohne Audit-Artefakte. Der Fortschritts-Lauf fester Laenge
   gegen g1-b58 ist fuer g2-b28 und g2-b41 gespielt (beide Fortschritt, g2 par.9). Empfehlungen des Koordinators dazu liegen dem Nutzer vor.
4. Weitere g2-Arme nur auf Anweisung (Tabelle par.5b); die Tiling-Arme (g2-b16, g2-b23, g2-b24) laufen auf der zweiten
   Maschine (Nutzer 2026-12-04). Hilfskopf-Gewichte der Tuerme (`points`, `opp_points`): selbst eingestellt, zuerst
   Unsicherheits-Gewichtung, danach Gradientennormen (Nutzer 2026-12-04, `PREREG_entity_shared_base_towers.md` par.5b; Tuerme-Prereg seit 2026-12-08 ENTSCHIEDEN, par.14); S1-P2-Python (config 451) erst nach b13/b14 der zweiten Maschine;
   R3-Wiederaufnahme an b19-b22 steht als g3 par.2 Nr. 1 ("noch in g2").
5. Bestandsfehler, in der Vorsitzung bemerkt und NICHT behoben (vor dem Melden selbst nachpruefen):
   `tools/booked_paired_ubrier.py:232`, Kommentar `engine/src/lib.rs:2320`, "ein Kern" in `docs/working_rules.md`,
   Verweis `features.rs:1706`.

**Stand 2026-12-02 (aus der Vorgaenger-Uebergabe, NICHT neu geprueft; Erzeugung g2 und Netz-Audit sind inzwischen gelaufen, g2 par.4 und `PREREG_entity_g2_net_audit.md` par.5c):**

**OFFENE FAHRPLANPUNKTE, warten auf den Nutzer** (Nutzer 2026-12-02: *"wir machen noch keinen generationswechsel. es war
nur ein sitzungswechsel gedacht"*; keiner davon startet ohne seine Anweisung):
1. **Generationswechsel** (Fahrplan Nr. 7, Skill `/mosaic-generation-turnover`), offen: Erzeuger g1-b58 einfrieren (Modell PLUS
   Spec, sha256 ins Rezept/Manifest); neue Referenz-Probedatei mit g1-b58 (10 Partien, `--class value-deviate --games 10
   --seed 20274000 --chunk 10` wie bisher) und Teil 2 von `docs/tessa_remote_generation.md` auf g1-b58 nachziehen (Datei,
   Groesse, sha256, Referenzdatei; der Warnhinweis dort faellt dann weg); daily-Snapshot mit restic-Beleg; Loesch-
   listen (Ketten, Probe-Daten, Modelle) nur VORLEGEN, geloescht wird nur mit pfadgenauer Freigabe. Anker-Invarianz:
   seit dem letzten gruenen Lauf (`anchor_*_20261202d.json`) keine Engine-Verhaltensaenderung, nur Rust-Testpfade und ein
   Diagnose-Knopf-Default umbenannt; vor dem naechsten Wheel-Bau trotzdem `/mosaic-anchor-invariance`.
2. **Erzeugung g2** (Fahrplan Nr. 8): Rezept `models/entity_g2_generation.recipe.json` steht auf g1-b58 (Versionen
   `g1-b58-*`; Sockel policy 2.000 und Wuerfel 2.000, Schwarm value-deviate und value-excursion je 4.000, chunk 50,
   10 Threads). Start NUR auf Freigabe des Nutzers. Aufteilung (Nutzer 2026-12-02): value-deviate und value-excursion auf der
   zweiten Maschine nach `docs/tessa_remote_generation.md` Teil 2 (auf g1-b58 nachgezogen), policy und Wuerfel hier.
3. **Tessa-Dateien abnehmen**, sobald der Nutzer sie uebertragen hat: Vollstaendigkeit (400 + 400 Dateien), Manifest
   gegen `models/entity_g2_tessa.recipe.json` (`cli_args` diffen), Spiegelanteil.
4. **Netz-Audit vor dem g2-Training** (Fahrplan Nr. 9, genaue Fassung Stammdatei par.6c "Pruefkanaele"): (1)
   Eingangs-Inventur ERLEDIGT (nur Buchungsspalten klein skaliert, Ebenen-Kanaele 77/78 unnormiert); offen (2)
   Residuen-Report, (3) Zielpruefungen Z1-Z3, (4) Perspektiv-Test des Kodierers (Rust, Build nur ohne Messlauf),
   danach EIN Korrektur-Umbau (Buchung `/12`, Kanaele 77/78 als Kandidat) mit Registrierung vor dem Lauf, (5)
   Wirkungs-Inventur als Vorher-Nachher.

**Freigaben und Verbote (woertlich bzw. Projektregeln):** Generationswechsel erst auf Anweisung des Nutzers (der Sitzungswechsel
am 2026-12-02 war nur ein Sitzungswechsel, siehe oben). Erzeugung, Arenen und M-Stufen nur mit dem
Nutzer. Nie pushen ohne Anweisung; Push- und Commit-Stand stehen in keinem Dokument. Nie loeschen ohne pfadgenaue
Freigabe. Den Projektordner nie verlassen. Atomare Commits (Nutzer: *"denk an die atomaren commits"*).

**Entschieden:** g1-b58 bleibt Erzeuger von g2, kein A1-Neulauf mit dem reparierten Werkzeug (Nutzer 2026-12-02: *"b58
bleibt so. gut genug als erzeuger für g2."*; Stammdatei par.6c "Befund im A1-Werkzeug").

**Offene Nutzer-Entscheide:** harte Sperre der g2-Trainingskette ohne Audit-Artefakte (angeboten, nicht entschieden).

**Liegt schon vor (ohne Auftrag erzeugt, vor der Korrektur):** `data/probe_g2_ref/selfplay_g1-b58-value-deviate_20261202_2210_g10.pkl`
samt Manifest, genau die Referenz-Probe aus Punkt 1 (`--class value-deviate --games 10 --seed 20274000 --chunk 10`,
g1-b58, 38,3 s Wanduhr bei 10 Threads). Beim Generationswechsel weiterverwendbar; Teil 2 der Remote-Anleitung ist
noch NICHT nachgezogen.

### 1a. Tessa gegen die Entity-Linie

Quelle der Status-Spalte: die genannten Preregs. Bei jedem Ergebnis hier nachziehen.

| Bereich | Tessa (v35-b16) | Entity-Linie | Status |
| --- | --- | --- | --- |
| Netz | 2D-Faltungsnetz | Entity-Netz (Aufmerksamkeit ueber 36 Zellen), d_model 48, 2 Bloecke | gebaut (g1) |
| Inferenz | tract | eigene AVX2-Inferenz, Self-Play rund 1,5-mal schneller | gebaut |
| Wertkopf | Sieg/Niederlage (WDL) | Margin-Verteilung (Rest-Margin, 111 Bereiche), Suchwert E[u]; Rundenbloecke R1-R4 (A1); offene Rundenabrechnung im verbuchten Stand | **Erzeuger von g2: g1-b58** (Stammdatei par.6c Ergebnis) |
| Wertziel | lambda 0,7 mit root_q | lambda 0,3 Beimischung, Wert-Stichprobe q 1/4, Wertgewicht 0,2 | entschieden fuer g2; lambda auf g2-Daten nachpruefen |
| Blattwert-Kruecken | Strafleiste 0,3 + Huelle 1,0 | Strafleiste faellt mit der Buchung (gebucht ohne Strafleiste gegen g1-b54 mit 0,3: 91:119); Huelle bleibt (ohne sie -8,6 Punkte je Partie, halb so viele Spalten) | Stammdatei par.6c; Suchknoepfe par.4f |
| Punkte-Koepfe | eigene und gegnerische Punkte | fallen voraussichtlich weg | M6, nach dem Start |
| Trainingsdaten | v22-v35 mit alten Sichtfehlern | korrigierte Korpora (K1-K12); g2-Fenster 26.000 Partien mit Wertziel (6.000 Sockel, 20.000 Schwarm aus Erzeuger, Tessa, v34) | Mengen entschieden (g2-Fenster par.4); Tessa-Teil laeuft |
| Aktionsraum | 414 | 415 (K2), spaeter rund 467 fuer Netz-Tiling | 415 gebaut |
| Sims | gleichmaessig 400 | Sockel nach Knotenart 565 / 64 / 96 / 200 / 400, R5 400; Schwarm main 400, sonst gleich (`pcr_cheap_node_kinds`) | Schwarm-Stufe entschieden (Stammdatei par.6b) |
| Tiling Runde 1-4 | Loeser plus Kruecken | Netz waehlt den Abschluss (S0); Netz legt selbst (S1) | S0 Standard; S1 parallel zum g2-Training, begleitet g2 nach Abnahme (Stammdatei par.9b R3) |
| Tiling Runde 5 | Loeser ueber Top-400 (abgeschnitten) | Stufe SR5: Aufzaehlung aller Abschluesse, echter Endstand | registriert (Netz-Tiling par.4i-c, bisher g2-b50), nicht gebaut; am 2026-12-06 nach g3 verschoben (g3 par.2 Nr. 2) |
| Bonuschips | eingeloest, sobald es nicht schadet | ueber Runden gespart (S0), spaeter eigene Entscheidung (S3) | S0 Standard; S3 geplant |
| Chip-Gedaechtnis | nur gehaltene und offene Chips | verdeckte Arten und verbrauchte Chips im Netzeingang | gebaut hinter `MOSAIC_CHIP_MEMORY_FEATURES`, ab g2-Training (par.4m) |
| Blindes Ziehen | eine Welt | Zufallsknoten (K6) | in der Erzeugung (par.10.25) |
| Unsicherheit verdeckter Info | eine Welt je Zug | Zusatzwelten fuer knappe Zuege (Ast W) | Entwurf |
| Gegner stoeren | – | mit dem Margin-Kopf kein eigener Ast mehr (Nutzer 2026-12-02) | entfallen |
| Fortschrittsmarke | – | ehrliche Live-Tessa mit eigener Spec; g1 9:31, Margin -11,7 | naechste Marke mit g2 (Stammdatei par.7) |

### 1b. Handgesetzte Knoepfe der Entity-Linie

Nur was in der Linie wirkt (Linien-Spec, `knob_registry.rs` Status Aktiv, Konstanten). Bei jeder Aenderung nachziehen.

- **Kruecken im Blattwert** (sollen weg, Ast H): Huelle `envelope_search_c` 1,0 mit Profil 1,0 / 0,92 / 0,67 / 0,33 / 0,
  Form 2, Projektion 1, `special_row6_w` 1,0; Strafleiste `floor_shaping_w` 0 in der Erzeuger-Spec g2 (`models/g1-b58.spec.json`, Buchung ersetzt die Kruecke),
  `MOSAIC_FLOOR_SHAPING_OPP_BIAS` 1,0 prozessweit.
- **Such-Parameter:** Sims je Knotenart (oben); Gumbel `c_visit` 50, `c_scale` 1,0, Breite clamp(sims/16, 4, 16); S0-Budgets
  512 Abschluesse / 20.000 Schritte; K6 C = 8.
- **Streuung im Self-Play:** Weg C 1,0; argmax ab Zug 1; Startslot 0,15; Rueckgabe 0,81; Spiegel 0,5; Stichentscheid 2;
  Ausflug Weg B; Wuerfel-Klasse (eps 0,02, T 2, @600). Weg C im Sockel: Nebenwirkung gemessen 2026-12-02 (n 774
  Partien der laufenden Klasse `policy`): die abweichende Seite endet 3,84 Punkte je Partie schlechter
  [-5,27; -2,32], Siegquote 43,5 %; ein NUTZEN von Weg C im Sockel ist nicht gemessen, der Nutzer will ihn
  nachgewiesen sehen (`PREREG_entity_deviation_excursion_benefit.md`; geplante g2-Arme g2-b01 bis g2-b18: g2-Fenster par.5b). Dafuer entschieden (Nutzer 2026-12-02): 4.000 Partien ohne Weg C
  zusaetzlich, `policy-nodev` und `policy-dice-v2-r1-nodev` je 2.000 (`models/entity_g2_generation_no_deviate.recipe.json`),
  zugleich Puffer fuer die Verdopplungskurven; nicht gestartet, Start nach dem Sockel auf Freigabe.
- **Training:** Wertgewicht 0,2, Punktegewicht 0,5, lambda 0,3, q 1/4, lr 5e-5 cosine, Batch 256, Brier-Auswahl, Wertmaske der
  Wuerfelphase.

## 2. CHAMPION UND LEITER

**Champion: Tessa = `v35-b16_brierbest`** (seit 2026-10-09), Elo 1660 [1607; 1713] auf Leitersegment 2 (Anker
`hv4_anchor`@150 = 1000). Einzelheiten der Promotion: `PREREG_v35_window.md` par.22a, Chronik in `../archive/history.md`.
Artefakte `models/frozen_champions/v35-b16/` und `v34-b01/`. Die Entity-Linie hat noch keinen Champion; das erste Tor
ist "Tessa eingeholt" (Stammdatei par.7).

## 3. PREREG-BESTAND (Stand 2026-12-02)

**5 OFFEN** (Ziel rund 7): Stammdatei `entity_search_generations`, `entity_g2_window`, `entity_net_tiling` (S1 mit g2),
`entity_search_knobs` (Ast W, S, H ungemessen), `adaptive_sims` (spaetere Generationen). Am 2026-12-02 geschlossen:
`entity_value_target` und `entity_measurement_methods` (ENTSCHIEDEN), `difficulty_levels` (UEBERHOLT). Liste:
`PREREG_INDEX.md` (generiert).

## 4. VERWEISE UND LAUFZEITEN (gemessen)

| Was | Wo |
| --- | --- |
| Kostentabelle aller Laeufe | `../docs/measured_runtimes.md` |
| Tessa-Erzeugung auf der zweiten Maschine | `../docs/tessa_remote_generation.md` |
| Promotions-Checkliste | `../docs/promotion_checklist.md` |
| Chronik | `../archive/history.md` (zuletzt: "STATUS-Abschnitte vor der Neufassung vom 2026-12-02") |

Planungsgroessen (exklusiv, 10 Threads, sofern nicht vermerkt):

| Aufbau | Dauer | Quelle |
| --- | --- | --- |
| Tessa Self-Play, Schwarm value_only @100 / @200 / @400 | 2,11 / 3,07 / 4,89 s je Partie | `PREREG_entity_g2_generation_sims.md` par.4b |
| Self-Play g1 nativ @400 (Tessa-Spec) | 3,31 s je Partie | Stammdatei par.10.12 |
| Lehrer-Lauf Tessa @100 mit Lehrer @400 / @800, 100 Partien | 733 / 963 s | `PREREG_entity_g2_generation_sims.md` par.4d |
| Arena Entity @400 nativ (M3), je Partie | 8,6 s | Wertziel par.10.37 |
| Training Margin-Kopf, 4 Epochen, g1-Fenster, cuda | rund 25 min je Seed (HERLEITUNG aus den Zeitstempeln der Trainings-Manifeste lam03 s1/s2, nicht gemessen) | Wertziel par.10.35 |
| A1-Nachtraining der Bloecke, 4 Epochen, cuda | 500-515 s je Seed | Wertziel par.10.36 |
| Tor 1 je Seed, 200 Paare @400 (2D-Aera) | 7.100-7.300 s | measured_runtimes |
