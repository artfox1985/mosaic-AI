<!-- STATUS: OFFEN | Frage: Ist `root_win_p` (P(Sieg) der Suche) als zerlegte Kreuzentropie ein besseres Beimischungs-Ziel des Wertkopfs als `root_q` (Folgearbeit M5, Arm g2-b09)? | Beleg: nicht gemessen, nichts gebaut (par.3); Voraussetzung erfuellt: `root_win_p` steht als P(Sieg) in den g2-Records (par.2). -->
<!-- OFFEN: nicht gemessen, nichts gebaut (par.3) -->
# Entity-Linie: Beimischung gegen `root_win_p` statt `root_q` (M5, Arm g2-b09)

## par.0 Herkunft

Ausgelagert am 2026-12-08 aus `PREREG_entity_g2_window.md` par.5b (Zeile g2-b09 der Armtabelle; Nutzer: *"schau ob du
offene themen in andere passende preregs parken kannst. wenn nicht erstell preregs."*). Eine passende OFFENE Prereg
gibt es nicht: die Frage stammt aus `PREREG_entity_value_target.md`, die ENTSCHIEDEN ist und nicht wieder geoeffnet
wird; deren Abschluss (par.11) verschiebt M5 in den Fahrplan der Stammdatei `PREREG_entity_search_generations.md`
par.6c und sagt "Ergebnisse dazu kommen in eine neue Prereg, nicht mehr hierher". In par.6c der Stammdatei steht M5
nicht als eigener Punkt (Grep nach "M5" am 2026-12-08: kein Treffer in der Stammdatei); diese Datei ist damit die
neue Prereg. Kennung g2-b09 unveraendert.

## par.1 Zeile der Armtabelle (aus `PREREG_entity_g2_window.md` par.5b)

| Arm | Was sich gegen g2-b01 aendert | Frage | Braucht vorher | Quelle |
| --- | --- | --- | --- | --- |
| g2-b09 | Beimischung als zerlegte Kreuzentropie gegen `root_win_p` (M5) | besseres Beimischungs-Ziel als `root_q`? | `root_win_p` ist P(Sieg) in den g2-Records | Wertziel-Prereg, Schluss |

"Wertziel-Prereg, Schluss" ist `PREREG_entity_value_target.md` par.11 (dort: M5 "Beimischung als zerlegte
Kreuzentropie gegen `root_win_p` statt `root_q`, sobald `root_win_p` P(Sieg) ist"). Nach der Zaehlung der Armtabelle
gilt g2-b09 als offline entscheidbar (`PREREG_entity_g2_window.md` par.5b, Absatz "Umfang").

## par.2 Voraussetzung

Das Record-Feld `root_win_p` (Besuchsmittel der unkorrigierten Blatt-P(Sieg)) ist gebaut
(`PREREG_entity_g2_window.md` par.7, "GEBAUT (2026-12-01 ...)"), und der Probe-Chunk vom 2026-12-02 zeigt es auf
allen Such-Records als P(Sieg), verschieden von `root_q` (E[u]) (`PREREG_entity_search_generations.md` Fahrplan Nr. 5).
Beides hier nur nachgelesen, nicht neu geprueft.

## par.3 Stand

Kein Lauf, nichts gebaut: in `models/` und `evaluations/artifacts/` liegt am 2026-12-08 keine Datei mit `g2-b09` im
Namen (per `ls` nachgesehen). Bezugspunkt, Leseregel und Entscheidungsmetrik werden vor dem Training registriert;
HERLEITUNG des Koordinators: seit der Armtabelle hat sich der Bezug der Linie von g2-b01 auf g2-b25 / g2-b28 verschoben (lambda-Sweep, Arenen
gegen g2-b28sN), welcher Bezug fuer g2-b09 gilt, ist offen.
