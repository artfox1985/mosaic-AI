<!-- STATUS: OFFEN | Frage: Spielt ein Netz besser, wenn im Training die vier kleinen Fabriken zufaellig vertauscht werden? | Beleg: nichts gemessen. Zuerst die billige Vorpruefung (Werkzeug gebaut), ob das Netz heute ueberhaupt auf die Platznummer reagiert (par.4), dann ein Trainingsarm gegen g5-b01 (par.5). -->
<!-- OFFEN: Vorpruefung laufen lassen (par.4); Baustein samt Tests (par.3); Trainingsarm in g5, Nutzer-Entscheid offen (par.5) -->

# Vorregistrierung: die vier kleinen Fabriken im Training vertauschen

## par.1 Anlass

Kleiner Punkt des Fachreviews (`PREREG_net_search_design_review.md`). Nutzer 2026-12-30: *"stimmt. macht keinen unterscheid ob eine steine konfiguration in fabrik 1 oder 3
liegen"*, danach *"ja bereite das vor"*.

Dieselbe Stellung laesst sich mit 4! = 24 Nummerierungen der Fabriken aufschreiben. Fuer das Spiel ist das dieselbe Stellung, fuer das Netz sind es 24 verschiedene Eingaben:
jede Fabrik hat feste Plaetze im Flachvektor und eigene Zugnummern (par.2). Dass die Antwort gleich sein muss, kann es nur aus Beispielen lernen.

**Vorgeschichte:** Das Vertauschen der FARBEN wurde geprueft und verworfen (`archive/history.md`, "Farb-Permutation als Daten-Augmentierung"): die Kuppelplatten haben feste Farbmuster,
es entstuenden Platten, die es nicht gibt. Fuer Fabriken gilt der Einwand nicht. Eine fruehere Messung zu Fabriken wurde bei der Suche nicht gefunden (kein Beleg, dass es keine gab).

## par.2 Was mitgetauscht werden muss (am Code gelesen 2026-12-30)

| Ort | Inhalt je Fabrik | Quelle |
| --- | --- | --- |
| Flachvektor, Abschnitt 3 | 12 Werte: 5 Steinfarben, Chip da, Chip aufgedeckt, 5 Chipfarben | `features.rs`, "3. Kleine Manufakturen" |
| Flachvektor, Abschnitt 7 | 15 Werte: Mondstapel, 3 Plaetze x 5 Farben | `features.rs`, "7. Mondseite kleine Fabriken" |
| Teilzug-Block | 1 Wert: Fabrik der offenen Mondreihenfolge (Werte 127-130) | `pending_stage.rs`, Modulkopf |
| Policy-Ziel, Steinzuege | Nummer 10 + 48 x Farbe + 6 x (Reihe + 1) + Fabrik, Fabrik 0-3 | `neural_net.py::action_to_id` |
| Policy-Ziel, Bonuschip | Nummer 401 + Fabrik | ebenda |

- **Bleibt stehen:** grosse Fabrik (Index 4) und Mondaktion (Index 5), alle Brett- und Wertziele, die Mondfarben-Zuege (Farbe statt Fabrik).
- **Noch zu belegen:** dass kein weiterer Eingang die Nummer traegt. Das klaert der Test in par.3 Nr. 1, nicht das Lesen.

## par.3 Bau (geplant)

Eigener Baustein `engine/py/factory_permutation.py`; `train.py` bekaeme nur die Option, eine Vorab-Pruefung und einen Aufruf je Trainings-Batch. Je Zeile und Epoche eine zufaellige
Vertauschung aus einem eigenen Zufallsstrom. Cache und Val-Satz bleiben unveraendert. Die Inferenz und damit die Engine sind nicht betroffen.

Pflichttests:

1. Echte Stellung im JSON umnummerieren und neu kodieren ergibt denselben Vektor wie das Vertauschen im Batch, fuer alle 24 Vertauschungen und auch bei offener Mondreihenfolge.
2. Policy-Summe je Zeile bleibt gleich; Vertauschen und Zurueckvertauschen ergibt das Original.
3. Ohne die Option sind die Gewichte nach einer Epoche mit festem Seed bitgleich (SHA-256).

## par.4 Vorpruefung: reagiert das Netz heute auf die Nummer?

Werkzeug: `tools/probes/factory_permutation_probe.py`, Test `tools/tests/test_factory_permutation_probe.py`.

- **Grundmenge:** 500 Drafting-Entscheide (100 je Runde, je Runde hoechstens einer je Partie) des g4-Val-Fensters, in denen sich mindestens zwei kleine Fabriken SICHTBAR unterscheiden;
  sonst gibt es nichts zu vertauschen. Champion g4-b20s2. Einheit: eine Stellung. Keine Suche, nur das Netz.
- **Je Stellung:** alle 24 Nummerierungen. Wert = Gewinnchance, mit der die Suche ein Blatt bewertet (0 bis 1). Abstand zweier Nummerierungen, gemittelt ueber alle Paare: Betrag beim Wert,
  halbe Summe der Betragsunterschiede bei der Policy. Gleich aussehende Fabriken gelten dabei als dieselbe. Nebenbei: Spannweite des Werts, Anteil der Stellungen mit wechselndem bestem Zug.
- **Vergleichsmass:** derselbe Abstand zwischen g4-b20s2 und g4-b20s1 bei gleicher Nummerierung, gemittelt ueber die 24.
- **Leseregel:** Verhaeltnis der Mittel (Nummerierung durch Seed), 95-%-Intervall ueber Partien. Liegt die obere Grenze beim Wert UND bei der Policy unter 0,1, hat das Netz die Gleichheit
  praktisch gelernt: kein Training, Prereg geschlossen. Sonst weiter zu par.5. Das Zehntel ist eine Setzung, kein Messwert.

## par.5 Trainingsarm (Start nur nach Nutzer-Entscheid)

- **Arm:** wie g5-b01 (`PREREG_entity_g5_plan.md` par.4), einziger Unterschied das Vertauschen; 2 Seeds. Beide Zellen starten warm vom selben Netz.
- **Vergleich:** Arena gegen g5-b01, gleiche Seeds gegeneinander, je 200 Paare je Seed, Block 5, feste Laenge, @400, Champion-Form. Es entscheidet die Margin je Partie.
- **Leseregel:** wie im g5-Plan: z >= 3 wird Grundform, 2 <= z < 3 knapp und Nutzer-Entscheid, z < 2 bleibt ohne Vertauschen. Bei z < 2 wird der Knopf wieder ausgebaut.
- **Nebenbei berichtet, ohne Entscheidungsgewicht:** Val-Verluste, par.4 am neuen Netz, die sechs Standard-Kennzahlen.
- **Kosten (HERLEITUNG aus dem g5-Plan):** rund 4 h je Training, also 8 h Grafikkarte, dazu zwei Arenen zu rund 1 bis 1,2 h.
- **Erwartung (Annahme):** kleiner Gewinn, weil das Fenster gross ist und viele Nummerierungen ohnehin vorkommen. Ein Verlust waere moeglich, wenn 4 Epochen fuer die zusaetzliche Vielfalt
  nicht reichen.

## par.6 Verworfene Wege

- **Gleichheit fest ins Netz bauen** (gemeinsame Gewichte je Fabrik): sauberer, aber neue Netzform, kein Warmstart, Rechenkern der Engine muesste mit. Erst sinnvoll, wenn par.5 traegt.
- **Beim Spielen ueber Nummerierungen mitteln:** vervielfacht die Netzkosten je Stellung.
