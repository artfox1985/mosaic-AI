<!-- STATUS: OFFEN | Frage: Spielt g4-b19 (Hauptkopf, dessen Lage sich aus 24 Linien-Teilen plus Rest zusammensetzt, dazu 24 Rundenziele je Linie als Lernziel fuer den Rumpf) in der gepaarten Arena besser als g4-b01? | Beleg: noch keiner fuer die Spielstaerke; Bau fertig und im Kleinen belegt (par.7, par.8: ohne Knopf bitgleich, ganzer Weg bis zur Paritaet gruen). Vorpruefung par.2, Bauform par.3 und par.8, Leseregel par.5. Teile IN den Rundenbloecken sind begruendet nicht gebaut (par.4); die Rundenziele wirken ueber den Rumpf (par.8). -->
<!-- OFFEN: Training g4-b19 s2; Arena s1 und s2 gegen g4-b01 auswerten und registrieren -->
<!-- DASHBOARD: teile=spalten -->

# Prereg: Wertkopf mit Linien-Teilen (g4-b19)

## par.1 Anlass

Nutzer 2026-12-24: *"vielleicht braucht auch der wertkopf mehr ausgaenge. punkte je spalte und je reihe"*, *"weiss der
wertkopf das die meisten punkte ueber spalten und reihen kommen?"*; nach zwei Vortests *"Ja bauen"*. Die Vorgabe "keine
neuen Koepfe" ist fuer diesen Punkt vom Nutzer aufgehoben, nur fuer diesen. Entwurf der Koordination: die Lage mu des
parametrischen Hauptkopfs (`engine/py/parametric_margin.py`) wird Summe aus 24 Teilen (noch kommende Legepunkte je
Spalte und je Reihe, eigen und Gegner) plus Rest; jeder Teil lernt zusaetzlich sein eigenes Ziel.

## par.2 Vorpruefung

1. **Kopf:** die letzte Schicht des Hauptkopfs ist linear (`neural_net.py` `_apply_value_head_param`); eine Summe
   linearer Teile ist wieder linear und laesst sich in die zwei Bestandsausgaenge falten. Abnahme im Bau: gefaltetes
   Netz gegen ungefaltetes, groesste Abweichung der Logits.
2. **Daten:** Legepunkte je Zeile und Spalte sind aus den Records exakt ableitbar: 2.400 Partien aus allen Klassen des
   g4-Fensters, 77.408 Legeschritte, 0 Abweichungen vom gebuchten Punktestand (Sonde im Scratchpad, 2026-12-24); dazu
   `mismatch_steps` 0 in `PREREG_entity_line_completion_probe.md` par.8 (je 2.000 Spieler-Partien g3-Val, g4-Val).
3. **Rundenbloecke:** siehe par.4.
4. **Verlustgewicht:** keine neue Handzahl (par.3). Bilanz: Hilfsziele, die nur ueber den Gradienten wirken, koennen
   tragen (`PREREG_entity_aux_heads.md` par.7.8: ohne Punkte-Koepfe -1,83 Punkte je Partie, z -3,02, 80 Bloecke);
   selbstregelnde Gewichte sind zweimal entgleist (`PREREG_entity_value_target.md` par.10.32,
   `PREREG_entity_solver_target_head.md` par.10.1); ein gut gelerntes Hilfsziel hiess in der Arena schon einmal nichts
   (Loeser-Kopf, ebd. par.10.3). Beides aus den Preregs gelesen, nicht neu gemessen.
5. **Vortests:** `PREREG_entity_value_head_buildup.md` (nicht entschieden), `PREREG_entity_line_completion_probe.md`
   par.9 und `PREREG_entity_line_points_probe.md` par.7: der Rumpf traegt ueber Linien linear lesbar kaum mehr als eine
   Zaehltabelle; ob mehr zu holen ist, zeigt nur der Versuch. Nichts davon spricht gegen den Bau.

Bekannte Einwaende, die der Versuch mittraegt: die Ziele sind erreichte Punkte der Erzeuger-Politik, nicht erreichbare
(Lehre aus `DOSSIER_ownership_head.md`); die Teile decken die Endwertung der Platten nicht ab (die liegt im Rest);
gegen Tessa liegt das Netz bei vollen Spalten schon vorn (g3-b18s2 1,07 gegen 0,96 je Brett, 400 Bretter,
`tools/chains/entity_gap_report_g3.md` Abschnitt 2.3), der Massstab ist das Ziel aus `docs/domain_knowledge.md`
Abschnitt 7 (2 Spalten, 2 Reihen).

## par.3 Bauform (Modul `engine/py/line_parts.py`)

- **Kopf:** die letzte lineare Schicht des Hauptkopfs behaelt ihre zwei Ausgaenge (Rest-Lage, Skala) und bekommt 24
  weitere lineare Ausgaenge aus demselben Eingang. mu = Rest + Summe(eigene 12 Teile) - Summe(Gegner 12 Teile), in
  Punkten. Die neuen Gewichte starten bei 0: mit Warmstart aus g3-b31 rechnet das Netz am Anfang wie die Quelle.
- **Ziel je Teil:** Legepunkte, die die Linie vom Zustand bis zum Partieende noch einbringt (senkrechter Lauf zur
  Spalte, waagrechter zur Rasterzeile; Einzelsteine, Spezialfliesen, Platten, Strafen bleiben im Rest). Aus den
  Records in eine Seitendatei je Trainingszeile (`tools/build_line_parts.py`); der Cache und sein Schluessel bleiben
  unberuehrt.
- **Verlust:** quadratischer Fehler je Teil, geteilt durch die Varianz seines Ziels ueber die Wertzeilen des
  Trainingssatzes (gemessen beim Bau der Seitendatei, steht in deren Begleitdatei), gemittelt ueber die 24 Teile und
  die Zeilen mit dem Zeilengewicht des Wertverlusts; in die Summe mit dem Gewicht des Wertverlusts (`value_weight`).
  Der Bestandsverlust auf der Summe bleibt unveraendert. Es kommt keine neue Zahl dazu; die Normierung ist gemessen,
  das Gewicht geerbt (Setzung: der Teil-Verlust gehoert zum Wertziel).
- **Mitgeschrieben:** Teil-Verlust je Epoche und das Verhaeltnis der Gradientennorm am Rumpfausgang (Teil-Verlust
  gegen Gesamtverlust) in Stichproben.
- **Laden und Export:** `build_model_from_checkpoint` faltet die 24 Teile in die Rest-Lage; Bloecke, Export, Paritaet
  und Engine sehen den Bestandskopf.
- **Ohne Knopf** (`--line-parts` leer) bleibt das Training bitgleich (SHA-256 der Gewichte nach einer Epoche).

## par.4 Aenderung am Entwurf: keine Teile in den Rundenbloecken

Der Entwurf sah als Stufe 2 dieselbe Zerlegung in den Rundenbloecken R1 bis R4 vor. Nicht gebaut, weil:

- die Bloecke rechnen auf dem abgekoppelten Rumpf (`neural_net.py`, `shared.detach()` vor `margin_round_heads`) und
  werden in g4 nach dem Rumpf auf eingefrorenem Netz trainiert (`tools/chains/entity_block_stages.ps1`): ein
  Teil-Verlust dort erreicht den Rumpf nicht;
- die Bloecke der g4-Zellen sind freie Verteilungen ueber die Margin-Bereiche (Ziel in Stufe 2 die gefaltete
  Verteilung, `PREREG_entity_round_result_heads.md` par.11), sie haben keine Lage, die sich zerlegen liesse.

Folge: g4-b19 ist EINE Zelle. Der Teil-Verlust formt den Rumpf; die Bloecke werden danach mit der unveraenderten
Kette auf diesem Rumpf trainiert. In R1 bis R4 wirkt der Umbau also nur ueber den Rumpf, in R5 auch ueber den
Hauptkopf. Wer die Teile in den Bloecken will, braucht parametrische Bloecke mit Gradient in den Rumpf; das waere ein
eigener Versuch.

## par.5 Zelle und Leseregel

- **g4-b19** s1 und s2: Rezeptklasse `b19` = b01 plus `line_parts` (Seitendatei des g4-Fensters), sonst alles wie
  g4-b01 (Warmstart g3-b31sN, Epochen, Lernrate, Bloecke, Export, Suchform).
- **Arena** wie die uebrigen g4-Zellen (`PREREG_entity_g4_experiment_plan.md` par.12): gepaart g4-b19 gegen g4-b01, je
  Seed 200 Paare, gepoolt 80 Bloecke, Mass Margin je Partie, z auf den Blockmitteln. Tags t126 (s1, Arena-Seed
  20261482) und t127 (s2, 20261483), Kette `tools/chains/entity_g4_cell_arena.ps1 -Cell b19`.
- **Leseregel (vorab):** z >= 2 gepoolt bei gleichem Vorzeichen beider Seeds: der Umbau traegt. z <= -2: er schadet.
  Sonst: kein Nachweis, und der Arm wird nach `CLAUDE.md` ("Rueckbau gehoert zum Verdikt") zurueckgebaut.
- **Dazu berichtet:** volle Spalten und volle Reihen je Brett gegen das Ziel 2 und 2, die sechs Standard-Kennzahlen,
  Punkte je Wertungsplatte, Teil-Verlust und Gradientenanteil aus dem Training.

## par.6 Grenzen

- Eine Zelle, zwei Seeds: der Arm misst das Paket "Teile im Hauptkopf plus geerbtes Gewicht", keine Dosisreihe.
- Ein gut gelernter Teil ist kein Beleg fuer Spielstaerke; es entscheidet nur die Arena.

## par.7 Bau und Belege im Kleinen (2026-12-24)

Rauchkorpus: 14 Trainingsdateien (jede ~364. des g4-Trainingsfensters, 27.116 Zeilen) und 8 Val-Dateien, Warmstart
g3-b31s1, 1 Epoche (105 Schritte), Seed 1, GPU; alle Laufzeiten GEBREMST (neben dem laufenden g4-Training), keine
Planungsgroesse.

- **Ohne Knopf bitgleich:** SHA-256 ueber alle 69 Gewichts-Tensoren nach einer Epoche, Stand vor dem Einbau gegen Stand
  nach dem Einbau ohne `--line-parts`: beide `d02f2d0e8a56...` (gleich).
- **Ziele:** `tools/build_line_parts.py` auf dem Rauchkorpus: 27.116 Zeilen, 0 Abweichungen der Legepunkte vom gebuchten
  Punktestand, Normierung aus 26.727 Wertzeilen, 10,5 s mit 2 Workern. Vorzeichen und Sicht: Korrelation von (Summe der
  12 eigenen minus Summe der 12 Gegner-Teile) mit dem Ziel des Hauptkopfs (`margin_eff_final - margin_now`) 0,73
  (n 27.116 Zeilen).
- **Mit Knopf:** Training laeuft durch, der Checkpoint traegt `value_head.2.parts_weight` [24, 64] und `parts_bias` [24].
  Der Hauptkopf hat an dieser Stelle Breite 64, also 24 x 65 = 1.560 neue Gewichte.
- **Faltung:** gefaltetes Netz (ueber `build_model_from_checkpoint`) gegen das ungefaltete mit Teilen, 512 Zufallseingaben:
  groesste Abweichung der Margin-Logits 2,5e-5, des Werts 2,4e-7; Policy und Punktekoepfe exakt gleich.
- **Ganzer Weg:** Lehrer A1, Bloecke Stufe 1, Stufe 2, Export (`--margin-leaf-mode eu`) und native Paritaet laufen auf
  dem Rauchnetz durch; Paritaet bestanden (Toleranz 1e-3), die gespeicherten Block-Checkpoints tragen keine
  Teile-Schluessel mehr (beim Laden gefaltet).
- **Tests:** `tools/tests/test_line_parts.py` (10) und `tools/tests/test_build_line_parts.py` (3) gruen;
  `test_train_manifest_flags.py` kennt den Knopf.
- **Nicht gelaufen:** `--resume` mit Knopf (aus dem Code gelesen: der Kopf wird vor dem Laden des Zwischenstands umgebaut,
  `train.py` `setup_line_parts` vor `model.load_state_dict(_resume[...])`); die Logzeile mit dem Gradientenanteil
  (alle 500 Schritte, der Rauchlauf hat 105; durch einen Test abgedeckt). Ob die Teile etwas lernen, sagt der Rauchlauf
  nicht: nach 105 Schritten sind die Teile-Gewichte hoechstens 0,006 gross.

## par.8 Ergaenzung: Rundenziele je Linie (Nutzer 2026-12-24)

**Einwand des Nutzers:** *"Wenn es nicht in den rundenblöcken drinnen macht es nur bedingt Sinn. Die suche verwendet die
rundenblöcke. Sprich die neuen ausgänge würden dann erst in Runde 5 verwendet. Da ist es schon deutlich zu spät"*, dann
auf den Vorschlag eines zweiten Zielsatzes: *"Ja ergänzen"*.

**Einordnung:** Die Suche liest die Teile in keiner Runde, sie werden beim Laden gefaltet (par.3). Wirken kann der Arm
nur ueber den Rumpf, auf dem danach die Rundenbloecke trainiert werden. Die Ziele aus par.3 (Punkte je Linie bis
PARTIEENDE) passen aber nur lose zu dem, was die Bloecke in Runde 1-4 vorhersagen (die Margin der laufenden Runde).
Teile in den Bloecken selbst bleiben aus den Gruenden von par.4 ungebaut: die Bloecke rechnen auf dem abgekoppelten
Rumpf, ein Lernziel dort erreicht ihn nicht, und eine Summe linearer Ausgaenge plus Rest ist wieder ein linearer Ausgang.

**Bau:** 24 weitere Ausgaenge an derselben Schicht (`value_head.2.round_weight`, `round_bias`, Start 0), NUR als
Lernziel im Rumpftraining: die Legepunkte je Linie vom Zustand bis zum Ende der LAUFENDEN RUNDE (gleiche 24 Linien,
gleiche Sicht). Sie gehen nicht in mu ein und werden beim Falten verworfen. Verlust wie die Teile (quadratischer Fehler
durch die Zielvarianz, Mittel ueber 24 Ausgaenge, gleiche Zeilen), Gewicht ebenfalls `value_weight`; der Zusatzverlust
ist also `value_weight * (Teile bis Partieende + Rundenziele)`. Das ist eine Setzung ohne Messung (zwei gleich
gewichtete Zielsaetze), keine Dosisreihe. Ziele in einer zweiten Seitendatei `<Name>_round.npy` neben der ersten
(`tools/build_line_parts.py`, `--targets round` schreibt sie allein); `--line-parts` verlangt beide.

**Die Zelle bleibt g4-b19**, jetzt als Paket "Teile der Lage plus Rundenziele"; Leseregel par.5 unveraendert. Ein
positives Ergebnis trennt die beiden Bestandteile nicht.

**Belege im Kleinen** (Rauchkorpus wie par.7, GEBREMST):

- Rundenziele: 27.116 Zeilen, 0 Abweichungen; nie groesser als das Ziel bis Partieende, in Runde 5 (4.667 Zeilen)
  gleich. Ein Legeschritt ueber eine Rundengrenze kommt nicht vor (die Abnahme zaehlt ihn als Abweichung). Die Datei
  bis Partieende ist gegenueber par.7 byte-gleich (SHA-256).
- Ohne Knopf weiter bitgleich: `d02f2d0e8a56...` (derselbe Wert wie par.7, Lauf mit dem Stand dieser Ergaenzung).
- Mit Knopf: Training laeuft durch; Faltung gegen ungefaltet groesste Abweichung der Margin-Logits 2,9e-5, des Werts
  2,4e-7.
- Ganzer Weg (A1, Stufe 1, Stufe 2, Export, native Paritaet) mit beiden Zielsaetzen: laeuft durch, Paritaet bestanden
  (Toleranz 1e-3); der Block-Checkpoint traegt weder Teile- noch Runden-Schluessel.
- Tests: `test_line_parts.py` (10), `test_build_line_parts.py` (4), `test_line_points_probe.py` (5) gruen.

## par.9 Start (nach Freigabe, nichts davon ist gelaufen)

1. Seitendateien fuer das g4-Fenster (einmal, CPU, 4 Prozesse; Dauer ungemessen, aus dem Rauchlauf hochgerechnet rund
   eine halbe Stunde fuer 5.100 Dateien). Liegt `data/line_parts_g4_52k/line_parts.npy` schon, schreibt
   `--targets round` nur die fehlende Rundendatei:
   `python -u tools/build_line_parts.py --cache data/.cache_g4_52k.h5 --file-list data/window_entity_g4_52k_train.txt --recipe models/entity_g4_train.recipe.json --class b01 --out data/line_parts_g4_52k/line_parts.npy --workers 4 --targets round`
2. Kette je Zelle wie b01: `pwsh -NoProfile -File tools/chains/entity_g4_train.ps1 -Cell b19` (ohne -Seed beide Seeds; `-Seed 1,2` kommt mit `-File` als 12 an)
   (Rezeptklasse `b19`; die Kette bricht in den Vorbedingungen ab, solange eine der beiden Seitendateien fehlt).
