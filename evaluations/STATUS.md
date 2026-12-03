# Mosaic-AI – Status

**Pflegeregel:** wer einen Befund erzeugt, traegt ihn im selben Zug hier nach, prueft, ob ein anderer Abschnitt dadurch
falsch wird, und greppt nach den Konsumenten (CLAUDE.md, Rueckwaerts-Pruefung). **Kurz und aktuell (Nutzer 2026-12-02):**
hier steht nur der Stand; Herleitungen und Zahlen in den Preregs, Erledigtes in `../archive/history.md`. Prozesswissen
in `../docs/` (`generation_loop.md`, `promotion_checklist.md`, `working_rules.md`, `pitfalls.md`, `measured_runtimes.md`,
`architecture_reference.md`, `engine_manual.md`).

---

## 1. UEBERGABE (2026-12-02 spaetabends, Sitzungswechsel vor dem Generationswechsel, Nutzer-Anweisung)

**Linie:** Entity-Netz unter der Gumbel-Suche, Generationen bis Tessa (`PREREG_entity_search_generations.md`, Stammdatei).
**Namen:** jedes gespeicherte Modell heisst `g1-bXX` (`docs/generation_naming.md`, Zuordnungstabelle der Altnamen).
**Erzeuger von g2 steht fest:** `g1-b58` (lam03 mit Buchung der offenen Rundenabrechnung, A1, Blattwert E[u], Datei
`alphazero_g1-b58_leafeu.onnx`), Spec `models/g1-b58.spec.json` (Strafleiste 0, Huelle 1,0). Gegen den M3-Sieger
`g1-b54` mit Strafleiste 0,3: 91:119 ueber zwei Seeds, Block-z fuer B +2,32; U-Brier in keiner Runde schlechter
(Stammdatei par.6c Ergebnis).

**Stand 2026-12-03 nachmittags (g2 laeuft, der Rest dieses Abschnitts ist der Stand vom 2026-12-02):**
- g2-b01 beide Seeds fertig (s2 auf der zweiten Maschine; A1 in beiden abgenommen, keine Runde schlechter). Tor gegen g1-b58 GESPIEGELT (SPRT prueft
  "g1-b58 besser"): H0 in beiden Seeds = g2-b01 nicht unterlegen; gepoolt 151:129 Siege, Block-z +1,43, Margin
  +2,16 [+0,39; +3,91]. Tessa-Marke H0 in beiden Seeds. Zahlen: `PREREG_entity_g2_window.md` par.9 "Stand beider Seeds".
- **Dosispruefung ausgewertet** (`PREREG_entity_g2_window.md` par.7b ERGEBNIS, Tessa-Val 150 Dateien): Policy *nicht
  satt* und datenhungrig (Gegenprobe bestanden); Leseregel "Maske faellt" ERFUELLT (pdose2000 Policy-Val -0,069 in
  beiden Seeds, Brier R3-R5 nicht schlechter) -> ab dem naechsten Arm kein Traeger-Manifest, g2-b25 freigegeben
  (zweite Maschine, `tools/chains/entity_g2_b25_remote.md`). Wert-Kurve *offen* (letzte Verdopplung s1 signifikant
  besser in R3-R5, s2 nicht); Stufe 4.000 Nutzer-Entscheid.
- R5 x Ego 10+ gemessen: verbessert in beiden Seeds (Nebenbefund R3 x Ego 10+ schlechter, par.9).
- g2-b25s1 (zweite Maschine, Nutzer-Meldung): Policy-Minimum Epoche 7, Brier-Minimum Epoche 1 -> Kopplung greift,
  g2-b26s1 auf `g2-b25s1_p_ep7` (Anleitung Schritt 3b), b26 auf beiden Seeds; 2x2-Diagnose Maske x Wertkopf (g2 par.5b) und Paket-Lesepunkt (g3 par.5) registriert. Arena g2-b10s2 gegen g2-b01s2: H0 nach 50 Paaren, 56:44 fuer b10, Block-z +1,41, Margin +0,68 (z +0,37), schwach positiv,
  nicht signifikant (par.5b). g2-b10s1: unterscheidet sich vom A1-Netz nur im R5-Wert (offline +0,00074), Arena 200 Paare ohne
  Entscheid, 194:206, Margin +0,135 (z +0,46): kein Signal.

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
| Tessa Self-Play, Schwarm value_only @100 / @200 / @400 | 2,11 / 3,07 / 4,89 s je Partie | g2-Fenster par.4b |
| Self-Play g1 nativ @400 (Tessa-Spec) | 3,31 s je Partie | Stammdatei par.10.12 |
| Lehrer-Lauf Tessa @100 mit Lehrer @400 / @800, 100 Partien | 733 / 963 s | g2-Fenster par.4d |
| Arena Entity @400 nativ (M3), je Partie | 8,6 s | Wertziel par.10.37 |
| Training Margin-Kopf, 4 Epochen, g1-Fenster, cuda | rund 25 min je Seed (HERLEITUNG aus den Zeitstempeln der Trainings-Manifeste lam03 s1/s2, nicht gemessen) | Wertziel par.10.35 |
| A1-Nachtraining der Bloecke, 4 Epochen, cuda | 500-515 s je Seed | Wertziel par.10.36 |
| Tor 1 je Seed, 200 Paare @400 (2D-Aera) | 7.100-7.300 s | measured_runtimes |
