<!-- STATUS: ENTSCHIEDEN | Frage: Bringt ST (die Suche rechnet das eigene Legen am Draftingende durch) am heutigen Netz g4-b20 noch Punkte, oder kann es ausgebaut werden? | Beleg: ST traegt: +1,51 Punkte je Partie, z 3,2, 800 Partien, beide Seeds einzeln ueber z 2 (par.5). Kein Ausbau; ST spielt nur in der kommenden siebten GUI-Stufe mit dem naechsten Champion (Nutzer 2026-12-31, par.6). -->
<!-- OFFEN: keine -->
# ST am g4-Netz: behalten oder ausbauen

## par.1 Stand

ST hat zwei Teile: `tiling_leaf_enumeration` (Runde 1 bis 4: alle eigenen Abschluesse, das Netz bewertet jeden, der beste zaehlt) und `tiling_leaf_round5` (Runde 5: bester eigener Endstand). Einheit: Punkte Margin je Partie.

| Messung | Effekt von ST | SE | Art | Quelle |
| --- | --- | --- | --- | --- |
| g3-b14 (t76/t77 gegen t74/t75) | +0,46 | 1,03 | ueber einen dritten Gegner, ungepaart | `PREREG_entity_net_tiling.md` par.4i-f |
| g3-b20 (t91/t92 gegen t89/t90) | rund +2,5 | rund 1,0 | ebenso | dort, Ergebnis g3-b20 |
| nur Runde 5, g3-b20 (t102/t103 gegen t91/t92) | +0,52 | 0,18 | gepaart | dort, H2 |
| g3-b31 mit gegen ohne ST (t112/t113) | -0,44 | 0,56 | direkt, gepaart, 800 Partien | `PREREG_entity_generation_cost.md` par.2c |

Alle Arenen mit ST auf nur einer Seite wurden ueber die Logzeilen von 245 Arena-Artefakten gesucht (2026-12-30). HERLEITUNG, nicht gemessen: ST half Netzen, die ihre Musterreihen nicht auf den Zellen sahen; seit
g3-b30 sehen sie sie. Der Nutzer erinnerte an die frueheren Messungen, bevor ueber den Ausbau entschieden wird.

## par.2 Warum jetzt

Champion und GUI spielen ohne ST, die Erzeugung laeuft ab g5 ohne ST. Im Code haengt an ST ein eigenes Modul samt Zaehlern, und es verteuert den Durchschnitt der Bonusplaettchen am Draftingende
(`PREREG_bonus_chip_luck_correction.md` par.6a). Nutzniesser der Messung ist der Entscheid ueber den Ausbau.

## par.3 Arena

Zelle `st` in `tools/chains/entity_g4_cell_arena.ps1`: g4-b20 Seed 1 und 2 gegen sich selbst. Seite A `models/g4-b20_st1.spec.json`, Seite B `S_envelope00.spec.json`; einziger Unterschied sind die beiden ST-Felder.
Tags t198/t199, Arena-Seeds 20261542/20261543, je 200 Paare, 400 Suchschritte, Blockgroesse 5. Lauf auf der zweiten Maschine (`tools/chains/entity_g4_st_remote.md`) mit dem Wheel 2.0.1, SHA-256 `e0443033a66e8265`,
das seinen Vergleichslauf dort bestanden hat. Danach spielt die Hauptmaschine die ersten zehn Partien von t198 nach; sie muessen Zug fuer Zug gleich sein.

## par.4 Leseregel (vor dem Lauf)

Entscheidungsgroesse: Margin A minus B, beide Seeds gepoolt, 80 Bloecke. Dazu die sechs Standard-Kennzahlen, der Unterschied je Runde und die Laufzeit.

- **z >= 2:** ST traegt am heutigen Netz. Kein Ausbau; ob der Champion ST bekommt, entscheidet der Nutzer mit den Kosten vor Augen.
- **z < 2:** kein Gewinn nachweisbar. Vorschlag: ST ganz ausbauen, Runde 5 uebernimmt der eigene Loeser (`round5_exact_leaf`). Der Nutzer entscheidet.

Aufloesung: bei einer SE um 0,5 (t194/t195) ist ein Gewinn ab rund 1,0 Punkt sichtbar. "Kein Gewinn nachweisbar" heisst also: hoechstens rund ein Punkt je Partie.

## par.5 Ergebnis (2026-12-31)

Wheel und Aufbau nach par.3, ZWEITMASCHINE, 14 Threads, Dateien mit Pruefsummen uebernommen. Einheit Punkte je Partie, A (mit ST) minus B (ohne), Bloecke zu 5 Paaren. Nachgespielt auf der HAUPTMASCHINE (2026-12-31): die ersten zehn Partien von t198
sind 10 von 10 gleich, alle Logzeilen und Endstaende; ausgenommen sind nur die beiden Zeitfelder (`enum_us`, `eval_us`) in der Zeile `[tiling_st]`.

| Tag | Partien | Siege A:B | Margin | SE | z |
| --- | --- | --- | --- | --- | --- |
| t198 (Seed 1) | 400 | 218:182 | +1,19 | 0,56 | +2,1 |
| t199 (Seed 2) | 400 | 214:186 | +1,82 | 0,76 | +2,4 |
| gepoolt | 800 (80 Bloecke) | **432:368** | **+1,51** | 0,47 | **+3,2** |

**Verdikt nach par.4: ST traegt am heutigen Netz, kein Ausbau.** Der Vorschlag vom 2026-12-30, ST auszubauen, ist damit hinfaellig. Das 95-%-Intervall reicht von rund +0,6 bis +2,4.

- **Woher der Gewinn kommt:** Saldo je Runde (A minus B) Runde 4 +1,08 (z 3,3); Runde 1 bis 3 zusammen rund +0,3, einzeln unter z 1,4; Runde 5 -0,42 (z -1,1). Nach Art: Legen +0,78 (z 2,1), Wertungsplatten +0,52
  (z 2,4), Spezialbonus +0,27 (z 3,0), Strafleiste +0,02.
- **Kennzahlen je Partie, A / B (Seed 1; Seed 2):** eigene Punkte 73,08 / 71,89; 73,61 / 71,79. Strafleiste 8,20 / 8,15; 8,03 / 8,03. Volle Spalten 1,34 / 1,29; 1,35 / 1,30. Spalten >= 4: 2,41 / 2,39; 2,44 / 2,40.
  Spalten >= 3: 3,41 / 3,46; 3,43 / 3,42. Volle Reihen 0,207 / 0,270; 0,237 / 0,205. Fuellung 18,89 / 18,88; 18,99 / 18,88. Lange Reihen vollendet 3,05 / 3,04; 3,01 / 3,04. Platten einzeln: Eckplatten +0,48 (z 2,7),
  die uebrigen sieben unter z 1,5.
- **Laufzeit (GEBREMST, uebliche Programme offen):** 4.409 / 4.551 s Wanduhr (11,0 / 11,4 s je Partie), 16.857 / 17.968 CPU-s, eine Seite mit ST. Preis auf der HAUPTMASCHINE, je 10 Partien, 8 Threads, GEBREMST: beide Seiten mit ST 503,1 CPU-s und 133,0 s
  Wanduhr, beide ohne 398,5 und 88,9, also rund ein Viertel mehr Rechenzeit und die Haelfte mehr Wanduhr (Groessenordnung, die Partien sind verschieden).

**Warum am g3-b31 nicht (-0,44, SE 0,56)?** Der Abstand der beiden Messungen ist 1,95 Punkte (SE 0,73, z 2,7), also kaum Zufall. Die Herleitung aus par.1 (ST hilft nur Netzen ohne Reihen-Info auf den Zellen) ist damit
WIDERLEGT: g4-b20 hat sie. Am Korpus liegt es nicht offensichtlich: beide Netze lernten an Partien ohne ST
(g3-Erzeugung: `PREREG_entity_generation_cost.md` par.14; g4-b20: `docs/generation_naming.md`). Der Grund ist UNGEKLAERT.

**Was das Ergebnis NICHT sagt:** nichts ueber die Erzeugung. Dort war bei gleicher Rechenzeit der Korpus ohne ST (mehr Partien) der bessere (`PREREG_entity_generation_cost.md`, "ERGEBNIS Warmstart": g4-b08 gegen g4-b01 +2,73); der Entscheid, ab g5 ohne ST zu
erzeugen, bleibt davon unberuehrt.

**Folgen, Nutzer-Entscheid:** (1) Champion und GUI mit ST: eine andere Spielform, also neue Elo-Kanten. (2) Die Arenen t196/t197 (Kuppelstapel) und t200/t201 (Durchschnitt der Plaettchen) liefen in der Form ohne ST; fuer
die Form mit ST liegt beim Durchschnitt t194/t195 vor, beim Kuppelstapel nichts.

## par.6 Entscheid (Nutzer 2026-12-31)

*"St kommt nur in stufe 7 mit der gui für den nächsten champ."* Der amtierende Champion, die heutigen sechs Stufen, die Arenen und die Erzeugung spielen ohne ST. Die siebte Stufe kommt mit dem naechsten Champion;
ihre Spielform ist eine andere als die der Elo-Kanten, ihre Zahl braucht also eigene Kanten.
