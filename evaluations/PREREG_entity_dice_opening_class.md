<!-- STATUS: OFFEN | Frage: Was bewirkt die Wuerfel-Klasse der Eroeffnung (`policy-dice-v2-r1`) im Fenster der Entity-Linie, auch fuer die Reaktion auf eine ungewohnte Eroeffnung des Gegners (Arm g2-b06)? | Beleg: nicht gemessen, nichts gebaut (par.3); registrierter Plan: gepaartes Training mit gegen ohne die Klasse, offline plus Reaktions-Arena, Arena mit Wuerfel-Seite ungeprueft (par.2). -->
<!-- OFFEN: nicht gemessen, nichts gebaut; Plan: gepaartes Training mit und ohne Klasse (par.2) -->
# Entity-Linie: Effekt der Wuerfel-Klasse der Eroeffnung (Arm g2-b06)

## par.0 Herkunft

Ausgelagert am 2026-12-08 aus `PREREG_entity_g2_window.md` par.5b (Zeile g2-b06 der Armtabelle; Nutzer: *"schau ob du
offene themen in andere passende preregs parken kannst. wenn nicht erstell preregs."*). Eine passende bestehende
Prereg gibt es nicht: `PREREG_asymmetric_selfplay.md` (Herkunft der Wuerfel-Klasse W-v2) und
`PREREG_start_position_seeding.md` sind ENTSCHIEDEN und fragen nicht nach dem Effekt der Klasse im Entity-Fenster.
Der registrierte Plan stand bis 2026-12-08 als Wiedervorlage in `PREREG_entity_search_generations.md` par.6c
("Wuerfel-Klasse: Effekt messen") und ist von dort woertlich hierher verschoben (par.2); dort bleibt ein Zeiger.

Nicht hierher verschoben: der Entscheid, die Klasse ins g2-Fenster zu nehmen, samt Zweck und Aufteilung 2.000 / 2.000
(`PREREG_entity_g2_window.md` par.8 Nr. 5); er gehoert zum Fenster. Kennung g2-b06 unveraendert.

## par.1 Zeile der Armtabelle (aus `PREREG_entity_g2_window.md` par.5b)

| Arm | Was sich gegen g2-b01 aendert | Frage | Braucht vorher | Quelle |
| --- | --- | --- | --- | --- |
| g2-b06 | ohne die Wuerfel-Klasse | Effekt der Wuerfel-Klasse, auch die Reaktion auf eine ungewohnte Eroeffnung | Arena mit Wuerfel-Seite (ungeprueft) | Stammdatei par.6c, par.8 Nr. 5 |

"Stammdatei" meint in dieser Zeile `PREREG_entity_search_generations.md`, "par.8 Nr. 5" das g2-Fenster. Nach der
Zaehlung der Armtabelle ist fuer g2-b06 eine Arena vorgesehen (`PREREG_entity_g2_window.md` par.5b, Absatz "Umfang").

## par.2 Registrierter Plan (aus `PREREG_entity_search_generations.md` par.6c)

- Wuerfel-Klasse: Effekt messen (Nutzer 2026-12-02: *"bzgl. der aufteilung muss ich den effekt wissen"*; Zweck: das
  Netz soll auf eine ungewohnte Eroeffnung des Gegners reagieren koennen, `PREREG_entity_g2_window.md` par.8 Nr. 5).
  Gepaartes Training mit gegen ohne die Wuerfel-Klasse (sonst gleiches Fenster, 2 Seeds), gemessen (a) offline
  Policy-Val und Brier auf dem festen Val-Satz ohne Wuerfelphase und (b) die Reaktion: beide Netze gegen DENSELBEN
  Gegner, der mit Wuerfel-Eroeffnung spielt, Margin je Partie (Arena-Bau mit Wuerfel-Seite zu pruefen; heute nur im
  Self-Play verdrahtet, UNGEPRUEFT fuer paired_gating). Danach Wuerfel-Anteil des Fensters festlegen; die erzeugten
  Partien lassen sich herunterschneiden.

## par.3 Stand

Kein Lauf, nichts gebaut: in `models/` und `evaluations/artifacts/` liegt am 2026-12-08 keine Datei mit `g2-b06` im
Namen (per `ls` nachgesehen). Leseregel und Entscheidungsmetrik werden vor dem Training registriert.
