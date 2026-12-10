# Uebergabe-Notiz Wert-Kopf-Programm (g2, Tuerme), Stand 2026-12-07 vormittags

Ergaenzt `STATUS.md` Abschnitt 0 (das Uebergabedokument bleibt STATUS; bei Widerspruch gilt STATUS). Das hier ist
Sitzungswissen der Koordinator-Sitzung vom 2026-12-06/07, das dort NICHT steht. Zahlen ohne
Fundstelle sind aus der Sitzung erinnert und vor dem Weiterverwenden nachzupruefen (Regel 0).

## Ziel und Linie des Nutzers
- Wert-Kopf / Tuerme in g2 sauber hinbekommen, bevor g3 startet; Ziel ist ein Ast, der besser ist als g1-b58.
- Der Nutzer empfindet, dass schneller Aeste dazukommen, als abgearbeitet werden. Neue Aeste nur mit klarem
  Nutzen vorschlagen, und bei jedem Ergebnis aktiv fragen, was geschlossen werden kann.
- Er will Empfehlungen, keine Optionslisten. Fragen und Feststellungen von ihm sind KEINE Entscheide; erst ein
  ausdrueckliches Ja wird eingetragen.
- Er mag kein Minimum "irgendwo in Epoche 1": Laeufe so anlegen, dass der beste Stand aufgeloest wird (kleinere
  Lernrate), statt die Lernrate des Bezugs zu uebernehmen.

## Stand der Aeste (je mit A1 gegen g2-b28, 80 Bloecke, Margin je Partie; Tuerme-Prereg par.10)
| Ast | Kopf / Ziel | Grundform, Turm-Lernrate | Margin | z |
| --- | --- | --- | --- | --- |
| g2-b41 | frei / hart | Urform 512 warm, 5e-05 | -2,00 | -2,55 |
| g2-b55 | parametrisch / hart | 128 kalt, 1,5e-05 | -3,31 | -4,71 |
| g2-b57 | frei / weich | 128 kalt, 1,5e-05 | -4,97 | -6,97 |
| g2-b53 | frei / hart | 128 kalt, 5e-05 | -5,67 | -8,64 |
| g2-b54 | frei / hart | 128 kalt, 1,5e-05 | -6,95 | -9,47 |

Kein Ast traegt gegen g2-b28. Gegen den Bezug gleicher Lernrate (g2-b54): parametrischer Kopf +3,64 (z +3,6),
weiches Ziel +1,98 (z +1,9), kleine Lernrate gegen g2-b53 -1,28 (z -1,3).

## Erkenntnisse, die den Fahrplan tragen
1. **Der Brier sagt die Arena nicht vorher.** 128 kalt war offline vorn bzw. gleichauf und verliert im Spiel. Kein
   Ast wird mehr auf einer Offline-Lesung geschlossen oder befoerdert.
2. **Die Grundform war das Problem, nicht die Arme.** Die Arena W4 (ohne A1) zeigte schon am 2026-12-06 gepoolt
   -2,46 (z -3,12) fuer 128 kalt gegen die Urform; das wurde damals nur als Kennzahl-Pruefung gelesen. Lehre:
   jede Arena auch als Urteil ueber die GRUNDFORM lesen, auf der die Arme sitzen.
3. **Rueckstaende liegen bei allen Aesten gleich:** vertikale Punkte, Spezialfelder, Runde 1 und Runde 5 bzw.
   Runde 3 (g2-b54). Das ist ein Muster des Wert-Turms, nicht eines einzelnen Arms.
4. **A1 offline:** signifikant nur in R1 und R2 (rund -0,001 bis -0,002 Brier). Ob A1 im SPIEL traegt, ist nie
   gemessen; die Arena dafuer (g2-b53 gegen g2-b38 Epoche 2, Tag t5) ist registriert, braucht aber einen Bau.
5. **lambda mischt Ausgang gegen Suchwert, nicht Policy gegen Wert.** Die Frage, ob lambda die fehlende
   Wert-Rueckwirkung auf die Basis schwerer macht, ist als 2x2 registriert (g2-b65 / g2-b63 / g2-b44 / g2-b64).
6. **Konflikt, der als Naechstes auftaucht:** der parametrische Kopf ist der beste Arm, laeuft aber nur mit
   Kaltstart (`train.py:625`); die tragende Grundform ist warm. Kandidaten: 512 kalt (g2-b36 hat das schon
   trainiert) als Grundform fuer den parametrischen Kopf, oder ein Bau fuer den warmen Start. Noch nicht mit dem
   Nutzer besprochen.
7. **Rundenmargin ist fast unkorreliert mit dem Rest der Partie** (n = 800 Partien, Korrelation R1 -0,094 bis
   R4 -0,036; `PREREG_entity_round_result_heads.md` par.5). Die Annahme "wer vorne liegt, gewinnt eher die
   naechste Runde" war falsch und kam vom Koordinator ungemessen.

## Fahrplan (Empfehlung des Koordinators; registrierte Teile in STATUS Abschnitt 0, "AUSFUEHRBARKEIT")
1. Bau g2-b65 / g2-b44 (gebaut, Commit `7f0497bc`), dann Training je 2 Seeds auf Nutzer-Anweisung.
2. Offline-Lesung (Brier R3-R5 UND `policy_val_loss`, gepaart gegen g2-b65). Danach A1 fuer die besten Staende
   und Arena gegen g2-b28; diese Arena ist NOCH NICHT registriert und braucht neue Kennungen und Tag.
3. Bau der Arena-Seite ohne Bloecke, dann t5 (A1 gegen ohne A1). Traegt A1 nicht, g2-b56, g2-b62 und die vierte
   Zielquelle zur Zurueckstellung vorlegen.
4. g2-b63 / g2-b64 (lambda), g2-b45, Hilfskoepfe g2-b59 bis g2-b61, g2-b49 / g2-b62.
5. Fuer g3 vorgemerkt: weiches Ziel plus parametrischer Kopf.

## Betriebswissen aus dieser Sitzung
- Bausteine: Phase 1 48 min, Phase 2 34 min allein (62-85 min gebremst), A1 792 s allein bis rund 2.700 s
  gebremst, Arena 400 Partien rund 68-71 min (`docs/measured_runtimes.md`).
- Training (RSS rund 14 GB) und A1 zugleich sprengen die 34 GB; A1 plus Arena geht.
- A1 fuer Staende mit 1,5e-05: `-BlockLr 0.00005` setzen, sonst erben die Bloecke die kleine Lernrate des Rezepts.
- Waechter haben einen Deckel von 115 min; zwei Arenen nacheinander brauchen zwei Waechter oder einen zweiten Start.
- `-Resume` der Arena-Kette ist nur per Trockenlauf geprueft.
- Der pre-commit-Haken laeuft mehrere Minuten und aendert dabei `evaluations/arena_trends.csv`; diese Datei nie
  mit-committen. Commits im Hintergrund starten und vor dem naechsten Edit derselben Datei abwarten.
- Python-Heredocs: Windows-Pfade als Raw-String schreiben; ein `\t` in einem normalen String hat einen Befehl in
  STATUS verstuemmelt.
- `tools/probes/checkpoint_val_eval.py` laedt parametrische Bloecke nicht.
