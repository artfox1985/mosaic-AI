<!-- STATUS: OFFEN | Frage: Bringt ST (die Suche rechnet das eigene Legen am Draftingende durch) am heutigen Netz g4-b20 noch Punkte, oder kann es ausgebaut werden? | Beleg: half g3-b20 (rund +2,5, ungepaart), am g3-b31 kein Unterschied (-0,44, z -0,8); an einem g4-Netz nie gemessen (par.1). Arena t198/t199 vorregistriert. -->
<!-- OFFEN: Arena t198/t199 (par.3); Nachspielen der ersten zehn Partien auf der Hauptmaschine (par.3) -->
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
