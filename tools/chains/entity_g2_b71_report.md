# Bericht zweite Maschine: g2-b71 / t8 ABGEBROCHEN (Nutzer 2026-12-08)

Nutzer-Anweisung in der Sitzung der zweiten Maschine, 2026-12-08 vormittags: *"kannst das training abbrechen, wir
geben die zwei tuerme als erzeuger auf"*. Abgebrochen per Ctrl-C waehrend der Paritaetspruefung von Seed 1. Keine
K8a, keine Arena t8, Seed 2 nicht begonnen.

## Was bis dahin lief

- Stand per Fast-Forward auf `086077d`, Engine-Commit `f93cfbe` (`git log -1 -- engine/src`); Wheel neu gebaut und
  installiert (`mosaic_rust-1.1.0-cp314`, 09:15).
- Anker-Invarianz (Drift, `hv4_anchor`): GRUEN, 1763 Schritte Feld fuer Feld gleich
  (`evaluations/artifacts/anchor_drift_second_machine_f93cfbe4.json`).
- Gleichheitspruefung: GLEICH, 20 Partien, 125,3 s Wanduhr, 6,27 s je Partie, 14 Threads, exklusiv
  (`evaluations/artifacts/arena_load_bytecheck_second_machine_f93cfbe4.json`).
- A1 Seed 1 (`g2-b45s1_ep2` -> `g2-b71s1`, `-BlockLr 0.00005`): A1 und Export liefen durch (09:19 bis 09:28;
  `models/alphazero_g2-b71s1.pth`, `_leafeu.onnx`, `evaluations/artifacts/round_block_posttrain_g2-b71s1.json`).
  Die Paritaet wurde beim Zustaende-Sammeln abgebrochen; die Pruefpunkte aus Abschnitt 4 der Anweisung (Export-Meldung
  `mosaic.value_block=1`, Paritaet, Spec-Kopie) sind NICHT abgehakt, der Stand ist ungeprueft und nicht zu verwenden.
