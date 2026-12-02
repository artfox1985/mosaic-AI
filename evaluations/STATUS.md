# Mosaic-AI – Status

**Pflegeregel:** wer einen Befund erzeugt, traegt ihn im selben Zug hier nach, prueft, ob ein anderer Abschnitt dadurch
falsch wird, und greppt nach den Konsumenten (CLAUDE.md, Rueckwaerts-Pruefung). **Kurz und aktuell (Nutzer 2026-12-02):**
hier steht nur der Stand; Herleitungen und Zahlen in den Preregs, Erledigtes in `../archive/history.md`. Prozesswissen
in `../docs/` (`generation_loop.md`, `promotion_checklist.md`, `working_rules.md`, `pitfalls.md`, `measured_runtimes.md`,
`architecture_reference.md`, `engine_manual.md`).

---

## 1. WAS GERADE LAEUFT (Stand 2026-12-02 abends)

**Linie:** Entity-Netz unter der Gumbel-Suche, Generationen bis Tessa (`PREREG_entity_search_generations.md`, Stammdatei).
**Namen:** jedes gespeicherte Modell heisst `g1-bXX` (`docs/generation_naming.md`, Zuordnungstabelle der Altnamen).
**Erzeuger von g2 steht fest:** `g1-b58` (lam03 mit Buchung der offenen Rundenabrechnung, A1, Blattwert E[u], Datei
`alphazero_g1-b58_leafeu.onnx`), Spec `models/g1-b58.spec.json` (Strafleiste 0, Huelle 1,0). Gegen den M3-Sieger
`g1-b54` mit Strafleiste 0,3: 91:119 ueber zwei Seeds, Block-z fuer B +2,32; U-Brier in keiner Runde schlechter
(Stammdatei par.6c Ergebnis).

| Lauf | Wo | Stand |
| --- | --- | --- |
| Tessa-Schwarm fuer g2, 8.000 Partien @400 (g2-Fenster par.4) | zweite Maschine | fertig; Dateien noch nicht hier, Abnahme (Vollstaendigkeit, Manifest gegen Rezept, Spiegelanteil) nach dem Ruebertragen |

**Fahrplan bis zum g2-Self-Play** (Stammdatei par.6c): 1-6 erledigt; Buchung entschieden. Offen in dieser Reihenfolge:
(a) Sitzungswechsel (`/mosaic-handover`, Nutzer 2026-12-02); (b) Generationswechsel (Schritt 7): Erzeuger g1-b58
einfrieren, neue Referenz-Probedatei (10 Partien) und Teil 2 von `docs/tessa_remote_generation.md` auf g1-b58 (Datei,
sha256), Snapshot, Loeschlisten nur mit Freigabe; (c) Erzeugung (Schritt 8), Rezept `models/entity_g2_generation.recipe.json`
steht auf g1-b58 (12.000 Partien: 4.000 Sockel, 8.000 Schwarm). Vor dem g2-Training (Wiedervorlagen par.6c):
Eingangs-Inventur (`tools/probes/input_range_survey.py`, gebaut, nicht gelaufen), Residuen-Report, Zielpruefungen,
Skalen-Umbau der Eingaenge (Buchung `/12`) in EINEM Umbau.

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
| Tiling Runde 5 | Loeser ueber Top-400 (abgeschnitten) | eigene Stufe mit echten Endblaettern | geplant (Netz-Tiling par.4i) |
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
  Ausflug Weg B; Wuerfel-Klasse (eps 0,02, T 2, @600).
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
| Tessa Self-Play, Schwarm value_only @100 / @200 / @400 | 2,11 / 3,07 / 4,89 s je Partie | g2-Fenster par.4b |
| Self-Play g1 nativ @400 (Tessa-Spec) | 3,31 s je Partie | Stammdatei par.10.12 |
| Lehrer-Lauf Tessa @100 mit Lehrer @400 / @800, 100 Partien | 733 / 963 s | g2-Fenster par.4d |
| Arena Entity @400 nativ (M3), je Partie | 8,6 s | Wertziel par.10.37 |
| Training Margin-Kopf, 4 Epochen, g1-Fenster, cuda | rund 25 min je Seed (HERLEITUNG aus den Zeitstempeln der Trainings-Manifeste lam03 s1/s2, nicht gemessen) | Wertziel par.10.35 |
| A1-Nachtraining der Bloecke, 4 Epochen, cuda | 500-515 s je Seed | Wertziel par.10.36 |
| Tor 1 je Seed, 200 Paare @400 (2D-Aera) | 7.100-7.300 s | measured_runtimes |
