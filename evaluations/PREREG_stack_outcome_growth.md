<!-- STATUS: OFFEN | Frage: Kann am Kuppelstapel die Zahl der ausprobierten Ziehungen mit den Besuchen wachsen, statt bei der gesetzten 8 zu enden? | Beleg: Regel und Bau in par.2 und par.3, gebaut und getestet (par.3a); Arena gegen Rueckschritt in par.4. -->
<!-- OFFEN: Arena t196/t197 (par.4) -->

# PREREG: Ziehungen am Kuppelstapel wachsen mit den Besuchen

## par.1 Anlass

Nutzer 2026-12-30, auf den Vorschlag "bleibt sie bei der ehrlichen Schätzung mit verdeckten Platten ... probiert sie immer mehr echte Ziehungen aus": *"setz das so um. das wir weg von handwerten kommen."*

Hoert ein Spieler auf zu ziehen, sieht er die Vorderseiten seiner gezogenen Platten. Die Suche kennt sie vorher nicht und probiert am Zufallsknoten (`stack_chance`, `PREREG_entity_search_generations.md` par.4)
bis zu 8 zufaellige Belegungen. Die 8 (`STACK_STOP_OUTCOME_CAP`) stand als "Entwurf" im Bau und wurde nie gemessen (kein Beleg gefunden). Folge: bei 10 Besuchen gibt es 8 Ziehungen mit gut je einem Besuch, bei 300
Besuchen immer noch 8.

## par.2 Regel

1. Der erste Besuch deckt nichts auf und zaehlt den Netzwert der Stellung mit verdeckten Platten, ohne neuen Netzaufruf.
2. Danach soll jede Ziehung so viele Besuche bekommen, wie es Ziehungen gibt. Bei `k` Ziehungen sind das `k * k` Besuche; erst dann kommt die naechste dazu. Also hoechstens 2 Ziehungen bei 5 Besuchen, 3 bei 10,
   8 bei 51 bis 65, 15 bei 200.
3. Zwischen vorhandenen Ziehungen geht der Besuch an die am wenigsten besuchte (sie sind gleich wahrscheinlich), nicht mehr ausgelost.
4. Der Wert des Knotens bleibt das Mittel der Ziehungen; sobald es eine gibt, ersetzt es die Schaetzung aus Nr. 1.

**Was die Regel nicht ist:** auch "Breite gleich Tiefe" ist eine Wahl, nur keine Zahl, die jemand eingestellt hat. Es ist dieselbe Regel wie in der Kombination fuer die Bonusplaettchen
(`PREREG_bonus_chip_luck_correction.md` par.7).

**Bekannte Schwaeche von Nr. 1:** geborgt ist der Wert des Entscheids "weiterziehen oder aufhoeren". Er ist fuer das Aufhoeren allein eher zu gut, denn der Spieler koennte auch weiterziehen. Das gilt nur fuer
einen einzigen Besuch.

**Nicht geaendert:** das Ziehen selbst (hoechstens drei Ausgaenge nach Typ der naechsten Platte, ohne Handwert) und die Zugliste nach dem Aufdecken.

## par.3 Bau

`net_mcts/stack_outcome_growth.rs`, ein Aufruf in `chance.rs::stack_chance_step`. Spec-Feld `stack_outcome_growth` (0 oder 1, braucht `stack_chance` 1), fehlt = bitgleich.

Vor der Arena: Rust-Tests gruen; ohne das Feld 10 Partien Zug fuer Zug wie vorher; Anker Drift und Konservierung gruen; Kosten je Partie mit und ohne Feld.

### par.3a Pruefung (2026-12-30)

Wheel 2.1.0, SHA-256 `dc501d013c1b152d`, enthaelt auch den Ausbau aus `PREREG_net_search_design_review.md` par.6. 594 Rust-Tests gruen, 6 ausgelassen; ohne das Feld 10 von 10 Partien Zug fuer Zug gleich zum Wheel davor, mit dem Feld
0 von 10; Drift `hv1_engine2` GRUEN (1.755 Schritte, ohne `moon_order_target`), Konservierung `hv1_anchor_seg2` GRUEN (1.763 Schritte). Kosten, je 10 Partien, 8 Threads, Seed 20261525, GEBREMST (Training und
Kompilieren daneben): 597,8 CPU-s mit dem Feld auf einer Seite gegen 554,0 ohne, 162,8 gegen 163,2 s Wanduhr; die Partien sind verschieden, der Unterschied ist als Groessenordnung zu lesen.

## par.4 Arena und Leseregel

**Vor dem Start umgestellt (2026-12-30):** beide Seiten spielen die Form des Champions, also OHNE ST (`S_envelope00.spec.json`); zuvor war die Bezugs-Spec mit ST eingetragen.

Zelle `stackgrow` in `tools/chains/entity_g4_cell_arena.ps1`: g4-b20 Seed 1 und 2 gegen sich selbst, Seite A mit dem Feld, Tags t196/t197, Arena-Seeds 20261540/20261541, je 200 Paare, Blockgroesse 5, sonst wie Zelle
`chipprob`. Entscheidungsgroesse: gepoolter Block-z der Margin, dazu die sechs Standard-Kennzahlen und Ziehungen je Partie.

- z <= -2: Rueckschritt, das Feld bleibt aus und wird ausgebaut.
- sonst: Vorschlag Uebernahme, der Nutzer entscheidet. Mit der Uebernahme fallen `STACK_STOP_OUTCOME_CAP` und das Feld weg, die Regel ist dann die einzige.
