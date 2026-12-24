<!-- STATUS: OFFEN | Frage: Spielt g4-b19 (Hauptkopf, dessen Lage sich aus 24 Linien-Teilen plus Rest zusammensetzt, jeder Teil mit eigenem Lernziel) in der gepaarten Arena besser als g4-b01? | Beleg: noch keiner; Vorpruefung par.2, Bauform par.3, Leseregel par.5. Stufe 2 des Entwurfs (Teile auch in den Rundenbloecken) ist begruendet nicht gebaut (par.4). -->
<!-- OFFEN: Bau und Rauchtest; Seitendatei fuer das g4-Fenster; Training g4-b19 s1 und s2 (wartet auf Nutzer-Freigabe); Arena gegen g4-b01 -->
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
  Seed 200 Paare, gepoolt 80 Bloecke, Mass Margin je Partie, z auf den Blockmitteln.
- **Leseregel (vorab):** z >= 2 gepoolt bei gleichem Vorzeichen beider Seeds: der Umbau traegt. z <= -2: er schadet.
  Sonst: kein Nachweis, und der Arm wird nach `CLAUDE.md` ("Rueckbau gehoert zum Verdikt") zurueckgebaut.
- **Dazu berichtet:** volle Spalten und volle Reihen je Brett gegen das Ziel 2 und 2, die sechs Standard-Kennzahlen,
  Punkte je Wertungsplatte, Teil-Verlust und Gradientenanteil aus dem Training.

## par.6 Grenzen

- Eine Zelle, zwei Seeds: der Arm misst das Paket "Teile im Hauptkopf plus geerbtes Gewicht", keine Dosisreihe.
- Ein gut gelernter Teil ist kein Beleg fuer Spielstaerke; es entscheidet nur die Arena.
