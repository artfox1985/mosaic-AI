<!-- STATUS: OFFEN | Frage: Macht eine 16-fach tiefere Suche in Runde 1 bei g4-b01 mehr Reihen fertig, und gewinnt sie damit Punkte? | Beleg: vorregistriert 2026-12-24 vor dem Hauptlauf (Nutzer "Ja, jetzt"); gepaarte Arena desselben Netzes, 6.400 gegen 400 Sims nur in Runde 1, 80 Bloecke; Leseregel par.4. -->
<!-- OFFEN: Arenen t130 und t131 fahren und nach par.4 auswerten -->
# Tiefere Suche in Runde 1: ist die punktarme Eroeffnung ein Suchfehler?

## par.1 Anlass

`PREREG_entity_g4_experiment_plan.md` par.12c: g4-b01 legt in Runde 1 2,2 bis 2,3 Steine und steht nach Runde 3 bei 20,8 bis 22,2 Punkten
(1.600 Arena-Bretter), Claude bei 3,5 Steinen und 34,9 Punkten (10 Bretter, 5 Seeds). Das sind Zusammenhaenge. Nutzer 2026-12-24 zum Vorschlag,
das fuer g5 vorzumerken: *"warum erst g5?"*, danach *"Ja, jetzt"*. Die Antwort soll vor der g5-Erzeugung vorliegen.

## par.2 Aufbau

Gepaarte Arena, **dasselbe Netz auf beiden Seiten**, einziger Unterschied die Sims in Runde 1:
- **A (`deepR1`):** `round_net_sims` [6400, 400, 400, 400]. **B (`uniform`):** [400, 400, 400, 400].
- Sonst die Arena-Spec von g4-b01 (Form S ohne ST). Specs: `evaluations/artifacts/r1_depth_specs/{deep_r1,uniform}.spec.json`, erzeugt aus
  `models/g4-b01s1.spec.json`.
- **Abweichung von der Arena-Form:** `node_kind_net_sims` (565/64/96/200/400) und `round_net_sims` schliessen sich aus
  (`engine/src/net_mcts/search_config.rs`, Spec-Leser). BEIDE Seiten spielen darum einheitlich 400 je Knotenart; `pcr_cheap_node_kinds` entfaellt
  mit. Die Niveaus sind deshalb nicht direkt mit t120 bis t123 vergleichbar, die Differenz A minus B ist sauber.
- **Startsetzung:** sie nimmt den Rundenwert von Runde 1 (`sim_budget.rs` `start_placement_base_sims`), ist bei A also auch 16-fach. Gemessen wird
  "Startsetzung plus Runde 1".
- Umfang: 200 Paare je Netz-Seed (g4-b01s1 t130, Arena-Seed 20261490; g4-b01s2 t131, Arena-Seed 20261491), Block 5, gepoolt 80 Bloecke, feste
  Laenge. Kette `tools/chains/entity_round1_search_depth.ps1`.

## par.3 Messgroessen (A minus B, Mittel und SE ueber Bloecke)

1. **Runde 1** (`tools/probes/arena_round_breakdown.py`, Einheit je Brett): im Drafting vollgemachte Musterreihen (Hauptgroesse), gelegte Steine,
   Rundenstrafe, Kosten gezogener Kuppelplatten, Rundensaldo.
2. **Margin je Partie** ((a_score - b_score) / 2 je Paar, wie in par.12 des g4-Plans).
3. Die sechs Standard-Kennzahlen je Seite, dazu der Rundensaldo R2 bis R5: haelt der Unterschied?

## par.4 Leseregel (vor dem Hauptlauf festgelegt)

"Mehr" heisst z >= 2 auf 80 Bloecken; Margin 2 <= |z| < 3 heisst "knapp".

| Fertige Reihen in R1 | Margin | Lesart | Folge |
| --- | --- | --- | --- |
| mehr | mehr | die Eroeffnung ist ein Suchfehler, den Tiefe behebt | Vorschlag eines Trainings-Arms in g4 (tiefere Ziele in Runde 1), Nutzer-Entscheid |
| mehr | nicht mehr | das Netz kann schneller eroeffnen, es bringt aber nichts nachweisbar | kein Arm auf fertige Reihen in Runde 1 |
| nicht mehr | mehr | Tiefe in Runde 1 hilft, aber nicht ueber fertige Reihen | Kosten je Punkt gegen gewoehnliche Partien halten, die Reihen-These faellt |
| nicht mehr | nicht mehr | Tiefe aendert nichts nachweisbar | par.5 |

Margin z <= -2 wird als eigener Befund berichtet (tiefere Suche verliert).

## par.5 Was der Lauf nicht zeigt

- Netz und tiefe Suche teilen denselben Blattwert. Haelt der Wert die punktarme Eroeffnung faelschlich fuer gut, bestaetigt die tiefe Suche das.
  "Aendert nichts" unterscheidet also nicht zwischen "die Eroeffnung ist richtig" und "der Wert irrt"; dafuer braucht es einen Eingriff von aussen
  (z. B. Partien, in denen Runde 1 von einem anderen Spieler kommt). Hier nicht registriert.
- Beide Seiten ziehen aus derselben Auslage: was A in Runde 1 nimmt, fehlt B. Die Differenz je Brett kann den Unterschied darum vergroessern;
  Niveaus beider Seiten werden mitberichtet.
- 16-fach ist ein starker Kontrast, keine Empfehlung fuer die Erzeugung.

## par.6 Stand

2026-12-24: Rauchtest 5 Paare (Seed 20269901, 267 s, 10 Threads, GEBREMST durch GPU-Training und Dateikopie), Mechanik laeuft durch;
`arena_round_breakdown.py` bricht bei EINEM Block beim Drucken ab (keine SE), bei 40 Bloecken nicht. Die Partien des Rauchtests zaehlen nicht.
