<!-- STATUS: OFFEN | Frage: Wie viel stilunabhaengiges Spielverstaendnis (Punkte machen, Gegner stoeren) steckt in den suchfreien Entity-Netzen, und traegt ein Aufbau aus Basis plus Spezialist weiter als PPO gegen sich selbst? | Beleg: vorregistriert 2026-11-28; Stufe 0 (Panel-Diagnose) vor Bau und Lauf, Leseregeln par.6; Stufen 1 und 2 nur skizziert. -->
# Basis plus Spezialist

## par.1 Anlass und Idee (Nutzer 2026-11-28)

Nach den Rollouts zur Spielzeit (+41 Punkte gegen das eigene Netz, gegen Tessa kein Gewinn,
`PREREG_play_time_rollouts.md` par.8.2/8.3) und der Kritiker-Pruefung (Nachtrainieren ordnet
fremde Partien schlechter, `PREREG_critic_pairwise_offline.md` par.7):

- *"Das ist das allgemeine Problem. Das wir lernen das eigene netz zu besiegen aber nicht
  unbedingt spielverstaendnis um sich auf andere Spielweisen anzupassen"*
- *"An sich brauchst ein basis spielverstaendnis und dann einen spezialisierten agent der darauf
  aufbaut"*
- *"Die Basis an sich hat das spielverstaendnis. Es weiss wie man Punkte macht und wie man den
  Gegner stoert. Tessa hat schon einen (von vielen) spielstilen"*
- auf den Vorschlag, als Stufe 0 eine Panel-Diagnose vorzuregistrieren: *"Ja mach das"*

**Idee:** eine **Basis**, die das Spiel selbst kann (Punkte machen und den Gegner stoeren,
unabhaengig davon, wer gegenuebersitzt), und darauf **Spezialisten** (ein Stil, ein Gegner),
die die Basis nicht ueberschreiben.

## par.2 Befund heute (geprueft 2026-11-28)

- **Die heutige Basis ist ein Stil:** `entity-g1` ist auf 4.000 Tessa-Partien angelernt
  (`PREREG_ppo_entity_training.md` par.2a), also auf einen Spielstil.
- **PPO ueberschreibt sie:** der KL-Anker zielt auf das Startnetz der Linie (`ppo_train.py:201`,
  `:748`), sein Gewicht faellt nach 25 Updates auf 0 (`kl_decay_updates: 25`,
  `models/ppo_entity.recipe.json`); im Log des Weitertrainings `KL-Gewicht 0.0000` bei einer KL zum
  Anker von rund 4,8 je Entscheidung (Update 4210-4239, Tab-Ausgabe der Kette
  `ppo_night_p3_continue.ps1`). Ob der Anker beim Fortsetzen das urspruengliche Startnetz oder den
  fortgesetzten Stand meint, ist `[UNGEPRUEFT]`.
- **Der Pool ist eine Familie:** die PPO-Gegner sind `start` und Schnappschuesse derselben Linie
  (Log: `start`, `u04174` ... `u04234`).
- **Signaturen der Selbst-Spezialisierung:** Rollouts mit dem eigenen Netz als Gegnermodell +41
  gegen das eigene Netz (n 20 Partien), gegen Tessa -8,2 statt -7,8 (n 80); Kritiker-tau auf
  Stellungen anderer Partien sinkt nach Nachtrainieren (par.7 dort).

## par.3 Stufe 0: Panel-Diagnose (vorregistriert, Bau klein)

**Frage:** Wie gross sind bei jedem Spieler die Faehigkeit, Punkte zu machen, und die Faehigkeit,
den Gegner zu druecken, und wie stark haengt das vom Gegner ab?

**Spieler:**

| Kurzname | Datei | Stil/Herkunft |
| --- | --- | --- |
| G1 | `models/alphazero_entity-g1-pv.pth` | Startnetz der PPO-Linie, Tessa nachgeahmt (Epoche 12) |
| U949 | `evaluations/artifacts/ppo_p2/ppo_u00949.pth` | P2-Endstand (Belohnung Rezept-Default) |
| U2549 | `evaluations/artifacts/ppo_p5b/ppo_u02549.pth` | P5b-Endstand, Belohnung eigene Punkte |
| U4374 | `evaluations/artifacts/ppo_k2_cont/ppo_u04374.pth` | heutiger Stand, Belohnung Margin |
| TESSA | `models/alphazero_v35-b16_brierbest.onnx`, Spec `v35-b16_brierbest.spec.json` | Netz mit Suche @400, c_puct 1,5 |
| HV4 | `models/frozen_heuristics/hv4_anchor/spec.json` | Anker-Heuristik @150, c 0,3 |
| HV3 | `models/frozen_heuristics/hv3_generator/spec.json` | Huellen-Lehrer (hv2 auf dem neuen Motor) @150, c 0,3 |

Die vier Netze spielen ohne Suche, argmax. Gespielt wird die LEBENDE Heuristik im aktuellen
Wheel (wie `PREREG_critic_excursions.md` par.3a), nicht das Artefakt-Wheel.

**Spielplan** (`tools/ppo/nosearch_match.py`, Blockgroesse 5, `--log-games`, frische Seeds,
vorher gegrept): jedes Netz gegen jedes andere Netz (6 Matches) und jedes Netz gegen HV4 und HV3
(8 Matches), je 200 Paare; jedes Netz gegen TESSA (4 Matches), je 100 Paare (Rechenlast der
Suche). Tessa und die Heuristiken spielen nicht gegeneinander (das Werkzeug setzt A als Netz).

**Messgroessen:**

1. **Additives Punkte-Modell:** fuer jede Partie und jede Seite
   Punkte(X gegen Y) = mu + s_X - d_Y + e,
   s = "Punkte machen", d = "Gegner druecken", Einheit Punkte je Partie, Bezugspunkt
   s(U4374) = d(U4374) = 0. Kleinste Quadrate ueber alle Partien des Plans; SE per Block-Bootstrap
   (Bloecke zu 5 Paaren je Match, 2.000 Ziehungen).
2. **Stil-Abhaengigkeit:** je Paarung (X, Y) der mittlere Rest e mit SE ueber die Bloecke; je
   Spieler die Wurzel des mittleren quadrierten Rests ueber seine Gegner. Ein grosser Rest heisst:
   wie viel X macht oder drueckt, haengt davon ab, WER gegenuebersitzt.
3. **Kritiker gegen fremde Gegner** (Bau unten): je Netz und Gegner die mittlere absolute
   Abweichung der Vorhersage von Punkte-Kopf und Gegner-Kopf vom Endstand und ihre Korrelation, je
   Runde; Einheit Punkte, Grundmenge die eigenen Entscheide des Netzes.
4. **Die sechs Standard-Kennzahlen** je Match (`tools/ppo/nosearch_standard_metrics.py`).

**Bau:** `nosearch_match.py --log-critic-a` und `--log-critic-b` (nur bei Netz-Seiten): je
Entscheid der Seite die Vorhersagen von Punkte-Kopf und Gegner-Kopf (Sicht des Ziehenden, mal
100) mit Partie, Runde und Phase; am Partieende die Endstaende dazu, ins Artefakt. Keine
Aenderung an Zugwahl oder Umgebung; Abnahme: mit Logging Partie-Logs gleich ohne Logging
(gleicher Seed, 10 Paare). Auswertung `tools/probes/panel_skill_decomposition.py`.

## par.4 Stufe 1 und 2 (skizziert, NICHT vorregistriert)

- **Stufe 1, Basis:** lernen gegen viele Spielweisen (Heuristik-Familie mit ihren Knoepfen, Tessa,
  Entity-Staende, Temperatur), Ziel eigene Punkte und Druck auf den Gegner ueber die vorhandenen
  Punkte- und Gegner-Koepfe. Wie (ueberwacht, PPO mit gemischtem Pool, beides) entscheidet Stufe 0.
- **Stufe 2, Spezialist:** auf der Basis, die erhalten bleibt (eingefrorener Rumpf oder dauerhafter
  Anker), gegen einen Zielgegner oder fuer einen Stil.
- Beide bekommen eine eigene Vorregistrierung nach Stufe 0. Grenze aus dem Bestand: keine neuen
  Koepfe ohne Nutzer-Entscheid (Notiz "Keine neuen Koepfe").

## par.5 Kosten (`[HERGELEITET]`, nicht gemessen)

Netz gegen Netz ohne Suche: 0,08 s je Partie (`ppo_k2_cont`, 1.000 Paare in 159,6 s), 6 Matches zu
400 Partien rund 3 min. Netz gegen Heuristik: u3349 100 Partien in 43,4 s
(`PREREG_critic_excursions.md` par.3a), 8 Matches zu 400 Partien rund 25 min. Netz gegen Tessa:
rund 9 s je Partie bei 40 Umgebungen (`PREREG_ppo_entity_training.md` par.9.13), 4 Matches zu
200 Partien rund 2 h. Zusammen rund 2,5 h, exklusiv.

## par.6 Leseregeln Stufe 0 (vor dem Lauf festgelegt)

Stufe 0 ist eine Diagnose; sie waehlt die Richtung von Stufe 1, sie promotet nichts.

- **Fehlt Punkte machen oder Druecken?** s(TESSA) - s(U4374) und d(TESSA) - d(U4374), je mit SE.
  Der Posten mit dem groesseren Rueckstand (Differenz der beiden um mehr als 2 SE) ist das
  Hauptziel der Basis in Stufe 1; liegen beide innerhalb 2 SE voneinander, beide gleich.
- **Selbst-Spezialisierung:** mittlerer Rest von U4374 gegen TESSA, HV4 und HV3 zusammen unter
  -2 SE, waehrend der Rest gegen die Netz-Familie ueber 0 liegt = U4374 spielt gegen Fremde
  schlechter, als seine s und d sagen; dann gehoert die Gegner-Vielfalt in Stufe 1 als Pflicht.
- **Verlauf der Linie:** s und d von G1 -> U949 -> U2549 -> U4374 beschreibend; steigt s, faellt
  aber d (oder umgekehrt), lernt PPO nur einen der beiden Posten.
- **Kritiker:** steigt die Abweichung des Kritikers gegen TESSA, HV4 und HV3 um mehr als 2 SE
  ueber die gegen die Netz-Familie, ist die Vorhersage stilgebunden; beschreibend fuer Stufe 1.

## par.7 Offene Nutzer-Entscheide

- Umfang gegen Tessa (100 Paare je Netz gesetzt; der Nutzer kann ihn vor dem Lauf aendern).
- Ob HV2 (`hv2_generator`, alte Variantennamen, eigenes Wheel) zusaetzlich ins Panel soll; HV3 ist
  derselbe Huellen-Lehrer auf dem neuen Motor (`hv3_generator/manifest.json`).

## par.8 Ergebnisse

(noch keine)
