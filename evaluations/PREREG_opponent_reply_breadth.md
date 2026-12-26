<!-- STATUS: ENTSCHIEDEN | Frage: Schaden uns plausible Gegnerantworten, die das Netz kaum beachtet, oefter, als g4-b01 glaubt, sodass ein breiterer Gegner im Suchbaum lohnt? | Beleg: NEIN nach der Vorstufe: nie besuchte Zuege sind widerlegt (Zb und Zr, `PREREG_route_discovery.md` par.7), der eigene Lauf entfaellt und der breitere Gegner wird nicht gebaut (par.3); "besucht, aber selten" bleibt ungemessen. -->
<!-- OFFEN: keine -->

# Gegnerantworten: ist der Gegner im Suchbaum zu eng?

## par.1 Anlass

Nutzer 2026-12-25: *"der gegner spielt dann eigentlich genauso wie unser netz. das macht meiner einschätzung nach blind für
alternative spieltaktiken. können wir den gegner etwas variabler gestalte? [...] zb die 3 besten und dann noch 3 zufallsgeszogene"*,
und auf den Vorschlag dieser Vorpruefung: *"Ja, vorregistrieren"*.

**Stand im Code (gelesen 2026-12-25, `engine/src/net_mcts/gumbel.rs`):** ab Tiefe 1 waehlt `gumbel_select_child` auf beiden Seiten nach
derselben Regel, argmax von pi'(a) - N(a)/(1+Summe N), mit pi' = softmax(ln Prior + (50 + maxN) x Q). Der Gegner spielt also nicht nur
seinen besten Zug, und `backprop_path` mittelt ueber alle Besuche. Die Verteilung ist aber spitz: 0,05 Siegchance Unterschied macht bei
maxN 5 einen Faktor exp(55 x 0,05), rund 16. Prior und Wert des Gegners sind die unseres Netzes.

**Warum nicht gleich drei beste plus drei zufaellige (HERLEITUNG):** nach dem eigenen Wertkopf ist fast jede andere Gegnerantwort besser
fuer uns als seine beste. Ein Mittel ueber gleich gewichtete Zufallszuege belohnt darum Zuege, die auf Fehler des Gegners hoffen. Ein
breiterer Gegner hilft nur dort, wo das Netz eine Antwort FALSCH einschaetzt. Genau das prueft diese Messung, vor jedem Umbau.

**Bilanz der Nachbarn:**
- `PREREG_play_time_rollouts.md` par.8.2, 8.3: Ausspielen mit dem eigenen Netz als Gegner +41 Punkte gegen sich selbst, gegen Tessa kein
  Gewinn. Beleg, dass das eigene Gegnermodell ausgenutzt werden kann.
- `PREREG_asymmetric_selfplay.md` par.7a, 7b1 (Vorgaenger-Architektur): trainierter Exploiter 46,25 Prozent gegen das Tor von 55, aelterer
  Champion als Gegner traegt nicht. Das war ein anderer Gegner in der ERZEUGUNG, nicht im Suchbaum.
- `PREREG_implicit_minimax_backup.md`: die Gegenrichtung (mehr Gewicht auf die beste Antwort), Gewinn nur gegnerspezifisch.
- `PREREG_ismcts_determinizations.md`: Budget auf mehrere Welten verteilen schadet; Breite kostet Tiefe.

## par.2 Was gemessen wird

- **Grundmenge:** Haupt-Entscheide des Nehmens in Runde 1 bis 4 mit mehr als 16 legalen Zuegen, aus den 57 Policy-Dateien von
  `data/window_entity_g4_val.txt`, hoechstens 8 je Partie, Auswahl-Seed 20261226. **Einheit:** Stellung.
- **Netz A** (waehlt und spielt) g4-b01s1 mit seiner Spec, **Netz B** (liest nur) g4-b01s2.
- **Ablauf:** Suche @400 liefert unseren Zug F. Nach F ist der Gegner am Zug (sonst, oder wenn kein Steinzug legal ist: Stellung faellt
  weg und wird gezaehlt). Eine eigene Suche @400 dort liefert seine normale Antwort **G**.
- **Vernachlaessigt und plausibel:** Stein- oder Plattenzug, der nicht G ist, nicht unter den drei Zuegen mit dem hoechsten Prior liegt und
  laut Netz A hoechstens 0,15 Siegchance unter dem besten liegt (derselbe Abstand wie in `PREREG_route_discovery.md` par.2).
- **Gb:** daraus der mit dem besten Wert von Netz A. **Gr:** daraus einer, gleichverteilt gezogen.
- Zwei Mischungen des verdeckten Bestands, alle Zweige sehen dieselben; danach spielt Netz A beide Seiten mit 100 Sims zu Ende.
- **Messgroessen** aus Sicht des Gegners, je Gb und Gr gegen G: **D** = Ausgangsdifferenz minus Erwartung von Netz B, **W** =
  Wiederholung in der anderen Mischung. Definition und CI wie `PREREG_route_discovery.md` par.3. D > 0 heisst: die Antwort schadet
  uns mehr, als das Netz glaubt.
- **Berichtet, ohne Schwelle:** Margin, alles je Runde, Zahl der plausiblen Antworten je Stellung, Anteil der Stellungen ohne eine
  solche, Prior und Besuche von Gb und Gr in der Suche des Gegners.

Die sechs Standard-Kennzahlen entfallen: die Zweige sind Eingriffe an EINER Stellung, keine zwei Spieler ueber ganze Partien.

## par.3 Vorstufe: der laufende Teil `move`

`PREREG_route_discovery.md`, Teil `move`, spielt an derselben Art Stellung von der Suche nie besuchte Zuege aus. Jede dieser Stellungen ist
aus Sicht des anderen Spielers eine Gegnerantwort; die Frage ist also fast dieselbe. Zwei Unterschiede: dort fehlt die Schwelle
"plausibel", und Zuege, die eine volle Suche besucht, der duenn besuchte Gegnerknoten im Baum aber nicht, kommen dort nicht vor.

Regel (Setzung des Koordinators, festgelegt ohne Kenntnis der Ausgaenge; der Teil lief schon, gezaehlt war nur der Fortschritt):
- **`move` Zb UND Zr WIDERLEGT:** der eigene Lauf entfaellt, der breitere Gegner wird nicht gebaut. Der Rest "besucht, aber selten" bleibt
  ungemessen und wird so benannt.
- **sonst:** Sonde bauen und fahren (par.2).

**ERGEBNIS der Vorstufe (2026-12-26): Zb UND Zr WIDERLEGT** (`PREREG_route_discovery.md` par.7, je 2.000 Stellungen): D -0,074 [-0,093; -0,054] und
-0,060 [-0,079; -0,042], W -0,029 [-0,096; +0,030] und -0,054 [-0,120; +0,007]. Nach der Regel oben entfaellt der eigene Lauf (par.2, par.4), und
der breitere Gegner wird nicht gebaut. Ungemessen bleibt der Rest "besucht, aber selten".

## par.4 Leseregel des eigenen Laufs (vor dem Lauf, Schwellen wie `PREREG_route_discovery.md` par.4, nicht gemessen), je Gb und Gr

- **BELEGT_BREIT:** D >= 0,02 und CI ganz ueber 0. **BELEGT_PERLEN** (nur wenn nicht breit): W >= 0,05 und CI ganz ueber 0.
- **WIDERLEGT:** obere CI-Grenze von D unter 0,03 UND obere CI-Grenze von W unter 0,05. **Sonst unentschieden.**

Folgen:
- **Gb oder Gr belegt:** eigener vorregistrierter Such-Arm: an der ERSTEN Gegnerantwort im Baum plausible Zuege nach Plausibilitaet gewichtet
  mitrechnen, darunter die normale Suche, Default aus. Abnahme gegen g4-b01 UND gegen die eingefrorene Tessa; ein Gewinn nur gegen
  das eigene Netz zaehlt nicht (par.1, +41 Punkte).
- **Beide widerlegt oder unentschieden:** kein Umbau, keine weitere Messung ohne Nutzer-Wort.

Vier Belegwege: ein einzelner knapper Beleg kann Zufall sein und wird als solcher benannt.

**Was die Messung NICHT sagt:**
- Ob sich UNSERE Zugwahl aendern wuerde. Ueberschaetzt das Netz alle eigenen Zuege gleich, bleibt der gewaehlte derselbe; das zeigt erst
  der Such-Arm.
- Ob ein fremder Gegner die Antwort noch besser ausnutzt: nach der Antwort spielt wieder unser Netz beide Seiten, eine Taktik, die es
  nicht weiterspielen kann, sieht hier schwaecher aus, als sie ist.

## par.5 Umfang und Kosten (HERLEITUNG, nichts gemessen)

2.000 gespielte Stellungen, je 3 Zweige x 2 Mischungen wie im Teil `move`. Dessen Tempo auf der zweiten Maschine (rund 2,2 Stellungen je
Minute bei 16 Prozessen, `tools/chains/route_discovery_remote.md`) ergibt rund 15 Stunden. Aufloesung: die Ausgangsdifferenz je Stellung
streut hoechstens rund 0,7, der SE von D liegt also bei hoechstens rund 0,016, ohne den Zuschlag fuer Stellungen aus derselben Datei. Der
Lauf kaeme nach den vier Teilen der Entdeckungs-Messung auf der zweiten Maschine.

Bau: eigener Modus auf dem Ablauf von `tools/probes/route_discovery.py` (`main` nimmt Auswahl und Stellungslauf als Parameter), in einer
eigenen Datei. Kein Engine-Umbau, kein neues Wheel.

## par.6 Stand

2026-12-25: vorregistriert.
