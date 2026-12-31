# Laufzeiten (gemessen, nicht geschaetzt)

**Kanonischer Ort seit 2026-08-28** (aus STATUS.md entflochten, Nutzer-Hinweis:
STATUS ist kein Langzeitgedaechtnis); Herkunft der Inhalte: STATUS-Stand
2026-08-28. Wer aendert, aendert HIER -- STATUS.md verweist nur noch.

**Pflegeregel: wer eine Zeile ergaenzt, traegt GEMESSENES ein.** Geschaetzte
Restzeiten sind wertlos (drei Schaetzungen in der Nacht des 2026-08-25 lagen
daneben). Die belastbaren Zahlen stehen je Lauf im Artefakt (`laufzeit`-Block,
Pflichtfeld seit 2026-08-25, siehe `../CLAUDE.md`, Abschnitt "Laufzeiten
messen, nicht schaetzen"); diese Tabelle ist nur die Planungsgroesse, damit
eine Sitzung einen Lauf einplanen kann, ohne ihn erst zu starten.

**`threads` gehoert zu jeder Zeile**, weil dieselbe Zahl in zwei Arena-
Einstiegen Verschiedenes bedeutete. Seit dem Geradezug 2026-08-25 gilt EINE
Konvention (`self_play::thread_plan`): `0` = alle Kerne, `1` = sequenziell,
`n` = n Threads. Zeilen mit aelteren Bedeutungen sind unten ausdruecklich
markiert.

**Zwei Zeilen nennen stillgelegte Werkzeuge** (`v2_envelope_arena.py`,
`v2_teacher_arena.py`, seit B4a nicht mehr lauffaehig). Die Zahlen bleiben als
Planungsgroessen gueltig -- sie beschreiben die FORM des Laufs (Heuristik gegen
Heuristik bzw. Netz gegen Heuristik, gleiche Sims), nicht das Werkzeug.

| Aufbau | Umfang | Threads | Wanduhr |
| --- | --- | --- | --- |
| Heuristik gegen Heuristik, 150 Sims (`v2_envelope_arena.py`) | 160 Partien | 0 = alle 12 Kerne | **21,9 s** |
| dito, Rauchtest | 20 Partien | alle Kerne | **4,1 s** |
| Netz@400 gegen Heuristik@150 (`v2_teacher_arena.py`), je Partie | – | 0 = **sequenziell** (alte Bedeutung) | **12,357 s** |
| dito | – | 11 | **2,575 s** |
| dito, voller Lauf | 814 Partien | 0 = sequenziell (alte Bedeutung) | ~2 h 48 min |
| Anker-Tor (`anchor_referee_parity_probe --games 20`) | 20 Partien, doppelt (in-process + extern) | 1 | **368,8 s** = 9,22 s je Partie |
| dito | 814 Partien | 11 | ~35 min |
| Strafleisten-Tor (`floor_action_aversion_gate.py`), 240 Stellungen, sims=200 | – | – | **~7 min** |
| Heuristik-Self-Play `hv2`, 600 Basis-Sims, Netz-Labels | 200 Partien | 11 | **239 s** = 50 Partien/min |
| dito, `hv1` (Vorzug feuert nicht, Suche laeuft voll) | 200 Partien | 11 | **331 s** = 36 Partien/min |
| v22-Korpus-Erzeugung (`hv2`, Netz-Labels) | 24.000 Partien | nicht protokolliert | **8,43 h** = 47,5 Partien/min -- REKONSTRUIERT aus Manifest-Start und mtime der letzten Datei (der Lauf begann vor dem `laufzeit`-Einbau) |
| `cargo test --release --lib` (volle Suite) | 527 Tests | – | **~65 s** |
| `cargo test --release` (alle Ziele, exklusiv, 2026-08-26) | 553 Tests | – | **97,1 s** |
| Datei-Cache erstbauen (`build_cache_incremental.py`) | 120 Dateien | 6 Worker | **112,6 s** = 0,96 s je Datei |
| Split-Arm Heuristik (`v2_envelope_arena.py --tiling`) | 160 Partien | 0 = alle Kerne | **~22 s** |
| dito, Bloecke liegen schon (anderes Fenster) | 120 Dateien | 6 | **7,9 s** |
| Cache-Bau voller Korpus, parallel | 4.186.112 Zustaende | – | **36,1 min** (seriell 2,58 h, Faktor ~4,3) |
| Training auf NEUER Fenster-Zusammensetzung (v23-b05 Relabel), Datenaufbau EINKERNIG | 2.345 Dateien, 4,72 Mio Samples | 6 = `torch.get_num_threads()`, tatsaechlich **ein** Kern im Aufbau | **7,42 h gesamt, davon 4,98 h Datenaufbau** -- zum Vergleich: b02 auf STEHENDEM Fenster-Cache 32 s, b01 (baut Bloecke selbst) 3,45 h. **Vermeidbar:** Fenster-Cache mit `build_cache_incremental.py --merge-out` parallel vorbauen, dann `train.py --cache-file` (seit dc40551) |
| Orakel-Labels bauen (`build_frozen_oracle_labels.py`, 5000 Sims, 2D-Netz) | 1.144 Labels | 1 | **88,8 min** = 0,21 Labels/s |
| Frozen-Set erzeugen (400 Partien Sockel-Konfiguration, sims 100, Rauschen) | 400 Partien | 10 | **~22 min** |
| Wheel-Bau (`maturin build --release`) plus Installation | – | – | **~30 s** |
| Release-Paket (`tools/build_release.py`, PyInstaller plus ZIP; 2026-12-28, ZIP 164 MB, entpackt 260 MB) | 2 Bauten | – | **37 s** und **35 s** |
| Netz-Self-Play argmax @400 (par.3b.2/3b.6-Instrument, `self_play.py --deterministic --no-root-noise`) | 200 Partien | 11 | **~20 min** = 0,15-0,17 Partien/s (Neustart 2026-08-29: Bloecke 107-145 s je 20 Partien; Tiling-Pol-Knopf kostet dabei praktisch nichts) |
| v22-Kaltstart-Training (b01, CUDA, inkl. In-Train-Cache-Bau 2,55 h) | 17 Epochen, 3,77 Mio Samples | 6 = `torch.get_num_threads()`, KAPAZITAET; gemessene Last rund **1 Kern** (`cpu_s/wanduhr_s` 0,92-0,98 ueber b01/b02/b04/b05). Der DataLoader laeuft ohne `num_workers` im Hauptprozess (train.py:1323) -- die fruehere Angabe "6 (DataLoader)" war falsch, berichtigt 2026-08-31 | **5,43 h** gesamt = ~10 min je Epoche nach dem Datenaufbau (manifest_train_v22-b01) |
| Lehrer-Relabeling via frozen-Worker (relabel_drafts_with_teacher) | 31.190 Labels / 600 Partien | 8 Worker | **66 s** = ~5 ms je Label (Huellen-Vorzug antwortet quasi instant) |
| Lehrer-Relabeling via frozen-Worker (v23-Sockel, 200 Dateien) | 204.008 Labels / 4.000 Partien | 4 Worker | **744 s** = 3,6 ms je Label. **UNTER NEBENLAST gemessen** (lief neben dem b01-Datenaufbau) -- als Planungsgroesse nach oben abgerundet, nicht nach unten |
| DAgger-Afterburner (v22-b05: Warm-Start, 6 Epochen, 176k Samples) | 600 Partien extra-dir | CUDA | **10,6 min** (davon Datenaufbau 6,6 min) |
| DAgger-Afterburner (v22-b06: Warm-Start, 12 Epochen, 89k Samples, reines Fenster) | 600 Partien extra-dir | CUDA | **7,9 min** (davon Datenaufbau 3,7 min) |
| Netz-Self-Play b05@400 MIT Root-Noise (Sockel-Konfiguration) | 4 x 100 Partien | 11 | **8,27-8,73 s je Partie** = 4.000 Sockel-Partien rund 9,3 h. **ACHTUNG: die v23-Erzeugung fuhr @100, nicht @400** -- diese Zeile hat am 2026-09-01 eine falsche v24-Kostenschaetzung (23 h) ausgeloest, die richtigen Zeilen stehen darunter |
| v23-Erzeugung Sockel, b05@100 gesampelt mit Rauschen (`manifest_v22-b05-policy_20260831_033448.json`) | 4.000 Partien | 11 | **3,365 s je Partie** = 13.459,5 s (3,74 h) |
| v23-Erzeugung Schwarm argmax, b05@100 `--value-only --deterministic --no-root-noise` (`manifest_v22-b05-value-argmax_20260830_192533.json`) | 6.000 Partien | 11 | **3,674 s je Partie** = 22.041,4 s (6,12 h) |
| v23-Erzeugung Schwarm gesampelt, b05@100 `--value-only` (`manifest_v22-b05-value-sampled_20260831_013258.json`) | 2.000 Partien | 11 | **3,653 s je Partie** = 7.306,5 s (2,03 h); alle drei zusammen **11,9 h** |
| Netz-Self-Play b01@400 argmax (`manifest_s4states-v23b01_20260901_222208.json`, Zustandssatz Stufe 4) | 80 Partien | 11 | **14,5 s je Partie** (1.161 s), mit leichter Nebenlast (Log-Replays) gemessen |
| Netz-Self-Play b06@400 argmax, exklusiv (`manifest_tor2a-v23b06_*.json`) | 200 Partien | 11 | **6,98 s je Partie** (1.396 s) -- die 14,5 s oben waren Nebenlast |
| Gepaarte Arena Netz@400 gegen Netz@400 (`paired_arena_env_ab`, Blockgroesse 5, `--log-games`) | 80 Partien | 10 | **rund 11,4 s je Partie** (900-920 s je Lauf, 2026-09-02) |
| BatchEnv Zufallszuege (`batch_env_throughput.py`, 2026-11-23) | 1.024 Partien, 256 Umgebungen | 0 = alle Kerne | **14 s** = 269.541 Partien/h |
| BatchEnv mit Entity-Netz auf cuda, ohne Suche (dito) | 1.024 Partien | 0 = alle Kerne | **26 s** = 143.628 Partien/h (Umgebung 18 s, Netz 7 s) |
| BatchEnv-Paritaet gegen PyGame (`batch_env_parity.py --games 100`) | 100 Partien, 14.598 Zustaende | 0 = alle Kerne | **48,2 s** (cpu 61,4 s) |
| PPO-Training Entity, 256 Partien je Update (`ppo_train.py`, P1 Lauf 1, 2026-11-24) | 300 Updates, 76.800 Partien | 0 = alle Kerne, Netz cuda | **6.257 s** = 20,9 s je Update, 0,082 s je Partie (Umgebung 1.646 s, Netz 2.714 s, Update 1.860 s) |
| `nosearch_match.py --log-games` mit Loeser-Abfrage bzw. Loeser-Arm (2026-11-24) | 2.000 Partien | 0 = alle Kerne, Netz cuda | **101-104 s** = 0,05 s je Partie (ohne beides 65-70 s) |
| PPO-Training Entity, 512 Partien je Update (P1 Lauf 2, 2026-11-24) | 150 Updates, 76.800 Partien | 0 = alle Kerne, Netz cuda | **4.853 s** = 32,4 s je Update, 0,063 s je Partie (Umgebung 1.426 s, Netz 1.597 s, Update 1.801 s) |
| `nosearch_match.py --lookahead-a --lookahead-top-k 3` (P3b-k, 2026-11-24) | 2.000 Partien | 0 = alle Kerne, Netz cuda | **317,7 s** = 0,159 s je Partie (ohne Vorausschau 0,05 s; ueber alle Zuege 0,44 s im Rauchtest) |
| `nosearch_match.py --b-tessa`: PPO-Netz ohne Suche gegen Tessa @400 (Probe 2026-11-24) | 20 Partien, 20 Umgebungen | 0 = alle Kerne, Netz cuda, Tessa tract | **156 s** = 7,8 s je Partie |
| `paired_gating.py`: Entity-PPO-Netz @400 gegen Tessa @400 (Probe 2026-11-24) | 20 Partien | 10 | **520,5 s** = 26,0 s je Partie |
| PPO-Training Entity, 512 Partien je Update (P2, Fortsetzung, 2026-11-24) | 800 Updates, 409.600 Partien | 0 = alle Kerne, Netz cuda | **28.208 s** = 35,3 s je Update, 0,069 s je Partie (Umgebung 8.896 s, Netz 9.478 s, Update 9.665 s) |
| PPO-Training Entity P5 (Punkte-Belohnung mit Potential), 512 Partien je Update (Rauchtests 2026-11-25) | 40 Updates, 20.480 Partien | 0 = alle Kerne, Netz cuda | **1.559 s** = 39 s je Update (Strafe sofort, auch mit Huelle 1.558 s); mit Rundenprojektion der Engine 2.130 s (+37 %) |
| PPO-Training Entity P5 Langlauf (Strafe sofort + Huelle), 512 Partien je Update (2026-11-25) | 800 Updates, 409.600 Partien | 0 = alle Kerne, Netz cuda | **31.624 s** = 8,8 h, 39,5 s je Update |
| PPO-Training Entity P5b Verlaengerung (wie P5), 512 Partien je Update (2026-11-25) | 800 Updates, 409.600 Partien | 0 = alle Kerne, Netz cuda | **35.803 s** = 9,9 h, 44,8 s je Update, 0,087 s je Partie (langsamer als P5, Ursache nicht untersucht); Messpunkt ohne Suche 1.000 Paare 150-156 s |
| PPO-Training Entity M Margin-Belohnung (zweiter Kritiker-Kopf), 512 Partien je Update (2026-11-26) | 800 Updates, 409.600 Partien | 0 = alle Kerne, Netz cuda | **34.530,6 s** = 9,6 h, 43,2 s je Update, 0,0843 s je Partie; der Gegnerkopf kostet keine messbare Mehrzeit gegenueber P5b; Messpunkt ohne Suche 1.000 Paare 148-159 s, Wertkopf-Probe Top-3 1.000 Paare 356 s |
| PPO-Training Entity mit Ausfluegen 0,05 und Spur-Schnitt (Margin-Rezept), 512 Partien je Update (2026-11-26/27) | 800 Updates, 409.600 Partien | 0 = alle Kerne, Netz cuda | **33.667,8 s** = 9,4 h, 42,1 s je Update, 0,0822 s je Partie; Ausfluege kosten keine Mehrzeit; Messpunkt (1.000 Paare) 144-148 s, Wertkopf-Probe 366 s (`PREREG_critic_excursions.md` par.8.2) |
| Geschwister-Rollout-Sonde R1 (`tools/probes/sibling_rollout_probe.py`, u3349, Top-3, K = 8, K' = 8, 2026-11-27) | 2.000 Stellungen, 66.112 Rollouts | 0 = alle Kerne, Netz cuda | **2.050,1 s** = 34 min, 0,031 s je Rollout (Restpartie argmax), 1,03 s je Stellung (`PREREG_coupled_sibling_rollouts.md` par.8.3) |
| PPO mit Rollout-Lehrer R2 (`ppo_train.py --rollout-teacher-prob 0.0025 --rollout-teacher-k 8`, Top-3, 512 Partien je Update, 2026-11-27) | 200 Updates, 542.472 Rollouts | 0 = alle Kerne, Netz cuda | **22.901,4 s** = 6,4 h, 114,5 s je Update gegen 43,09 s reines PPO (K1, 8.617,5 s fuer 200 Updates): Faktor 2,66, davon 61 % Rollouts (`PREREG_coupled_sibling_rollouts.md` par.8.5) |
| Match ohne Suche Netz gegen Netz (`nosearch_match.py`, 1.000 Paare, 400 Umgebungen, Logs, 2026-11-27) | 2.000 Partien | 0 = alle Kerne, Netz cuda | **152,8 s**, 0,076 s je Partie (`ppo_r2_rollout/measure_rollout_vs_k1.json`) |
| Rollouts zur Spielzeit (`nosearch_match.py --rollouts-a`, Top-3, K 8, 2026-11-28): gegen das eigene Netz, 20 Umgebungen / gegen Tessa @400 mit SPRT, 40 Umgebungen | 20 Partien / 50 und 30 Partien | 0 = alle Kerne, Netz cuda | **1.300,6 s** (65,0 s je Partie, 0,037 s je Rollout) / **5.006,7 s und 2.562,8 s** (100,1 und 85,4 s je Partie) |
| PPO-Netz ohne Suche gegen Heuristik@150 (`nosearch_match.py --b-heuristic`, 2026-11-26) | 50 Paare, 100 Partien | 0 = alle Kerne, Netz cuda | **43,4 s** Wanduhr, 251,1 s CPU, 0,43 s je Partie |
| `nosearch_match.py`, argmax ohne Suche, Entity gegen Entity (dito) | 1.000 Paare = 2.000 Partien | 0 = alle Kerne, Netz cuda | **65-70 s** = 0,033 s je Partie |
| Cache-Bloecke neu bauen (`build_cache_incremental`, 2D/nortv) | 2.156 Dateien | 6 Worker | **2.280 s** inkl. Zusammenfuegen; **Zusammenfuegen allein 344 s** fuer 2.228 Dateien (Hebel 3, gegen 17.934 s einkernig in train.py) |
| Training Kaltstart 12 Epochen, b01-Rezept, Monolith-Treffer (`manifest_train_v23-b06_20260902_021224.json`) | 4,72 Mio Samples | CUDA | **8.164 s** (2,27 h), Datenaufbau 31 s |
| Training Warm-Start 12 Epochen, b03-Rezept OHNE Hilfs-Losses (v29-b06: moon 0, ownership 0, ohne opp_points/endgame), `--fast-loader`, Monolith per `--cache-file` (`manifest_train_v29-b06_20260917_013522.json`) | 4.538.842 Samples, 794 | CUDA, daneben Arena mit 10 Threads | **rund 57 min** (01:35-02:32) gegen 1,38-1,48 h bei b03/b04 mit allen Koepfen -- die Hilfskoepfe kosten ein Drittel der Trainingszeit |
| Training Warm-Start 12 Epochen, b01-Rezept, `--fast-loader`, Monolith-Treffer (v24-b03, 2026-09-06, aus den Zwischenstaenden `alphazero_v24-b03_resume.pth`) | Fenster `window_v24_b03` (Samples im End-Manifest) | CUDA, daneben Arena mit 10 Threads | **5.344 s gesamt** (1,48 h; `manifest_train_v24-b03_20260906_002718.json`: 12 Epochen, 5.331.923 Samples, Datenaufbau 67,7 s, cpu_s 28.628) = **rund 440 s je Epoche** (Zwischenstaende 438-460 s) gegen 16 min (b04, Standard-Lader neben Arena, 13.305 s gesamt) und 13,9 min (b01, Standard-Lader ohne Nachbar); Faktor rund 2,2 bei gleicher Nebenlast |
| Gepaarte Arena b05@400 gegen Heuristik@150 | 2 x 100 Partien | 10 | **3,33 s je Partie** (666 s), rund 34 s je Block von 10 |
| Glueck-Varianz-Sonde (`luck_variance_probe.py`, K = 32, 2D-Netz, 4 Uebergaenge je Partie, 2026-11-21) | 5.000 Partien / 20.000 Uebergaenge | 6 = `torch.get_num_threads()` (cpu_s/wanduhr_s 5,2) | **67,9 min** = 0,815 s je Partie |
| Tiefe-Suche-Vorpruefung (`deep_search_disagreement_probe.py`, Tessa @400 gegen @5000, 2D-Netz, 2026-11-22) | 915 Zustaende (@5000 voll, dazu 299 gesalzen), je zweimal @400 | 6 Worker-Prozesse (cpu_s/wanduhr_s 5,4) | **44,0 min** gesamt; @5000 1,59 s je Zustand, @400 0,35 s je Zustand (Wanduhr, 6 Worker) |
| dito, Zusatzarm Lehrer mit `round_transition_leaf=1` (2026-11-22) | 915 Zustaende @5000, dazu 299 gesalzen | 6 Worker-Prozesse (cpu_s/wanduhr_s 5,6) | **33,1 min** gesamt; @5000 mit Knopf 1,71 s je Zustand (gegen 1,59 ohne) |
| Netz-Aufruf mit tract 0.21, einthreadig (`engine/examples/entity_tract_smoke.rs`, 2026-11-22) | je Zustand, Batch 1 / 32 | 1 | Tessa (2D) **0,445 / 0,242 ms**; Entity T44 2 Schichten 4 Koepfe 1,60 / 1,58; ein Kopf 0,64 / 0,60; T98 6,80 / 6,80; ohne Attention 0,23 / 0,18 (untrainierte Netze, PREREG_entity_attention_architecture.md par.7a) |
| Netz-Aufruf TRAINIERTES Entity-Netz (T36, d48, Stufe 1 Seed 2), einthreadig (`entity_tract_smoke`, Modus planes, 2026-11-22) | je Zustand, Batch 1 / 32 | 1 | tract 0.23: Entity **0,548 / 0,411 ms**, `fs_2d` 0,311 / 0,266, Tessa 0,308 / 0,271; tract 0.21: Entity 1,331 / 1,192, `fs_2d` 0,290 / 0,241 (PREREG_entity_attention_architecture.md par.7c) |
| Self-Play Tessa (v35-b16) @400, Klasse policy-s400 (`entity_gen1_tessa.recipe.json`, 2026-11-22) | 4.000 Partien (400 Dateien) | 10 | Hauptlauf **5,75 s je Partie** (3.880 Partien, 22.324 s Wanduhr aus den Datei-Zeitstempeln 02:47:05 bis 08:59:09, Lauf per Hand abgebrochen, darum ohne Manifest-Laufzeit); Restlauf 8,38 s je Partie (120 Partien, 1.005 s, Manifest). Beide GEBREMST: daneben lief durchgehend ein Training auf der GPU mit CPU-gebundenem Lader |
| Training Kaltstart 12 Epochen, Entity-Stufe-1-Rezept (`entity_stage1.recipe.json`), `--fast-loader`, Monolith `.cache_58500785fe54` (2026-11-22, Seed 1) | 2.832.807 Samples | CUDA | exklusiv **rund 207 s je Epoche (`fs_2d`) / 243 s (`fs_entity`)**; neben dem Tessa-Self-Play (10 Threads CPU) rund 506 / 584 s je Epoche, gesamt 6.098 / 6.683 s (Seed 1); Seed 2 ebenfalls gebremst 5.588 s (`fs_2d`) / 9.083 s (`fs_entity`, mit Abbruch und `--resume`); Seeds 3-6 EXKLUSIV 2.250-2.431 s / 2.812-2.855 s je Lauf, rund 186 / 233 s je Epoche. Entity zu 2D 1,15-1,17; der Lader ist CPU-gebunden (PREREG_entity_attention_architecture.md par.7) |
| Netz-Aufruf Entity g1k, einthreadig (`tools/probes/entity_infer_parity_bench.py`, 2026-11-30) | je Zustand, Batch 1 / 8 / 32 | 1 | tract 0.23 **530 / 329 / 310 us**; eigene Inferenz (`MOSAIC_ENTITY_NATIVE=1`) **215 / 133 / 136 us**; ORT 1.27 CPU aus Python 481 / 218 / 193 us (PREREG_entity_search_generations.md par.10.12) |
| Self-Play @400, Klasse policy-s400, Spec v35-b16, exklusiv (`tools/probes/selfplay_cost_profile.py`, 2026-11-30) | je 150 Partien | 10 | Tessa 2D tract **4,27 s je Partie**; Entity g1k tract **5,07**; Entity g1k nativ **3,31** (par.10.12) |
| DAgger-Self-Play g1 @400 mit Tessa @400 als Lehrer, exklusiv (`self_play.py`, Flags wie Smoke par.10.14, Seed 20267900, 2026-12-01) | je 20 Partien, chunk 10 | 10 | Lehrer im Partie-Faden **14,65 s je Partie**; nachgelagert (`MOSAIC_LABEL_DEFERRED=1`) **7,62**; Vergleich g1 allein 2,96, Tessa allein 5,48. 2.000 Partien nachgelagert rund 4,2 h (Hochrechnung). Sonde im Prozess (10 Partien): 12,63 gegen 5,58 (PREREG_entity_search_generations.md par.10.15) |
| Netz laden Tessa 2D (`load_auto`, ignorierter Test `batch_plan_build_cost`, 2026-12-01) | 1 Laden | 1 | **0,064 s** mit Batch-Plaenen beim ersten Gebrauch; die frueher eager gebauten 128 Plaene kosteten zusaetzlich 2,41 s je Laden, also je Chunk und Netz (par.10.15) |
| Gepaarte Arena Entity g1k @400 gegen g1k @400, Seite A mit `node_kind_net_sims` 565/64/96/200/400 (par.10.20, `MOSAIC_ENTITY_NATIVE=1`, 2026-12-01; GPU parallel durch Fremdtraining belegt) | 115 Paare = 230 Partien | 10 | **10,42 s je Partie** (2.396,4 s Wanduhr, 10.714,6 s CPU); rund 104 s je Block von 5 Paaren; R1-Profil 50/150/700/700 dagegen 10,77 s (par.10.18) |
| Gepaarte Arena Entity g1k @400, Seite A Linien-Spec R2 plus `tiling_value_select: 1` (Netz-Tiling S0, `PREREG_entity_search_generations.md` par.10.21, `MOSAIC_ENTITY_NATIVE=1`, 2026-12-01; GPU parallel durch Fremdtraining belegt) gegen Linien-Spec R2 | 200 Paare = 400 Partien | 10 | **11,00 s je Partie** (4.398,6 s Wanduhr, 20.498,6 s CPU); rund 115 s je Block von 5 Paaren; S0 kostet je Partie rund 18 Aufzaehlungen mit im Mittel 18 Netzpaessen |
| Gepaarte Arena Entity g2-b01s2 @400 gegen g2-b10s2 @400 (gleiche Spec, `MOSAIC_ENTITY_NATIVE=1`, 2026-12-03, Maschine sonst frei; SPRT-Stopp H0) | 50 Paare = 100 Partien | 10 | **9,66 s je Partie** (966,5 s Wanduhr, 4.499,9 s CPU); rund 87-109 s je Block von 5 Paaren |
| Gepaarte Arena Entity g2-b28sN @400 gegen Sweep-Punkt @400, feste Laenge (`tools/chains/entity_g2_lambda_sweep_arena.ps1`, gleiche Spec, `MOSAIC_ENTITY_NATIVE=1`, `--log-games`, 2026-12-04, drei Laeufe nacheinander) | 200 Paare = 400 Partien | 14 | **7,90-8,02 s je Partie** (3.162 / 3.206 / 3.174 s Wanduhr, rund 14.500-14.650 s CPU); ganze Kette mit A1 (649-698 s, `round_block_probe.py`), Export, Paritaet und Kennzahlen 3.863-3.948 s |
| Gepaarte Arena Entity g2-b28s1 bzw. g2-b25s1 @400 gegen das zusammengesetzte g2-b30s1 @400 (zwei Netze je Blatt), feste Laenge, TRACT beide Seiten (`MOSAIC_ENTITY_NATIVE=0`, `tools/chains/entity_g2_b30.ps1` (geloescht 2026-12-11, Git-Historie), `--log-games`, 2026-12-04; Maschine sonst frei bis auf ein kurzes Leseskript) | 200 Paare = 400 Partien | 14 | **25,95 / 26,23 s je Partie** (10.379 / 10.493 s Wanduhr, 48.832 / 49.215 s CPU); rund 260 s je Block von 5 Paaren; ganze Kette mit beiden Arenen und Kennzahlen 12:00-17:49 |
| Dieselbe Bauform fuer Seed 2 (g2-b28s2 bzw. g2-b25s2 gegen g2-b30s2), `--board-calls parallel`, 2026-12-04 18:18-23:56, GEBREMST (GPU-Training g2-b31 daneben bis 23:25, kurze Leseskripte) | 200 Paare = 400 Partien | 14 | **25,52 / 24,94 s je Partie** (10.206,8 / 9.974,0 s Wanduhr, 84.896,5 / 84.866,3 s CPU); exklusiv nachgemessen an 20 Partien derselben Arena: 23,8 s je Partie, neben `cargo build`-Schleife plus GPU-Training 31,4 s (`arena_load_bytecheck_*.json`) |
| Gepaarte Arena Entity g2-b28sN @400 gegen das Tuerme-Netz g2-b41sN @400 (ein Netz, zwei Fusionen), feste Laenge, TRACT beide Seiten, `--board-calls parallel` (`tools/chains/entity_g2_b41_arena.ps1` (geloescht 2026-12-11, Git-Historie)), 2026-12-05 03:42-06:15 und 06:16-08:47, GEBREMST (GPU-Training der Breiten-Arme daneben, bei Seed 1 dazu A1) | 200 Paare = 400 Partien | 14 | **22,94 / 22,62 s je Partie** (9.174,7 / 9.047,9 s Wanduhr, 75.636,8 / 75.823,5 s CPU); das Training daneben lief dabei mit rund 19 statt rund 4 min je Epoche |
| Wert-Tausch-Arena W1, zwei Tuerme-Staende g2-b35sN_p2row Epoche 1 gegen 8 @400, feste Laenge, `--board-calls parallel` (`tools/chains/entity_g2_value_swap_arena.ps1` (geloescht 2026-12-11, Git-Historie)), 2026-12-05/06; Seed 1 TRACT, Seed 2 NATIV (`MOSAIC_ENTITY_NATIVE` 1), beide GEBREMST (GPU-Training g2-b47 bzw. Val-Auswertungen daneben) | 200 Paare = 400 Partien | 14 | tract **26,70 s je Partie** (10.678,7 s Wanduhr); nativ **28,25 s je Partie** (11.299,3 s Wanduhr, 80.305,4 s CPU). Der native Tuerme-Pfad war in der Arena NICHT schneller als tract; Vergleich auf freier Maschine steht aus, "nativ rund 8 s" gilt fuer Tuerme-Arenen nicht als Planungsgroesse |
| K8b-Ausspiel ab gespeicherter Drafting-Stellung (`net_playouts_from_state_json`, entfernt 2026-12-22, Git-Historie; Restpartie mit gesetztem ersten Zug, g2-b87s1 leafeu mit Spec g2-b90s1 @400 beide Seiten, nativ), 2026-12-13 | je Ausspiel ab R1 | 1 | exklusiv **19,36 s Wanduhr, 19,06 s CPU** (n = 1, ein Prozess); im Rauchtest mit 7 Prozessen GEBREMST (Training daneben) rund 1.050 s je 8 Ausspiele, also rund 130 s je Ausspiel; Skalierung ueber Prozesse ohne Last nicht gemessen |
| Wert-Tausch-Arena W4, zwei Tuerme-Staende (g2-b35sN_p2row Epoche 1 gegen g2-b38sN Epoche 2) @400, feste Laenge, NATIV, `--board-calls sequential`, 2026-12-06, GEBREMST (GPU-Training g2-b43 / g2-b42 daneben) | 200 Paare = 400 Partien | 14 | **17,25 / 16,97 s je Partie** (6.899,6 / 6.789,4 s Wanduhr, 30.982,8 / 30.877,0 s CPU); gegen 28,25 s je Partie mit `parallel` bei W1 Seed 2 |
| Wert-Tausch-Arena W3, zwei Tuerme-Staende (g2-b38sN Epoche 1 gegen Epoche 8, beide Breite 128) @400, feste Laenge, NATIV, `--board-calls sequential`, 2026-12-06, GEBREMST (GPU-Training g2-b42 daneben) | 200 Paare = 400 Partien | 14 | **12,34 / 12,77 s je Partie** (4.937,2 / 5.106,7 s Wanduhr, 22.282,8 / 22.566,3 s CPU); schneller als W4 (17,2 s), dort spielt eine Seite mit Breite 512 |
| Wert-Tausch-Arena w5, zwei Tuerme-Staende (g2-b38sN Epoche 2 gegen g2-b42asN Epoche 6 / 7, beide Breite 128) @400, feste Laenge, NATIV, `--board-calls sequential`, 2026-12-06, GEBREMST (GPU-Training g2-b51a daneben, dazu drei Commits) | 200 Paare = 400 Partien | 14 | **13,08 / 12,31 s je Partie** (5.233,3 / 4.922,3 s Wanduhr, 23.612,0 / 22.157,6 s CPU) |
| Kalibrierungs-Arena w7, derselbe Tuerme-Stand g2-b35sN_p2row Epoche 8 roh gegen g2-b66sN (Blattwert je Runde gestaucht) @400, feste Laenge, NATIV, `--board-calls sequential` (Default der Kette `tools/chains/entity_g2_value_swap_arena.ps1` (geloescht 2026-12-11, Git-Historie); im Artefakt nicht protokolliert), 2026-12-07/08; Seed 1 GEBREMST (`cargo` aus einem anderen Worktree, restic-Snapshot ab 23:19, pre-commit-Haken mehrerer Commits), Seed 2 Nebenlast nicht beobachtet (nicht als exklusiv belegt) | 200 Paare = 400 Partien | 14 | Seed 1 **24,36 s je Partie** (9.743,0 s Wanduhr, 40.337,7 s CPU, GEBREMST); Seed 2 **17,39 s je Partie** (6.956,9 s Wanduhr, 32.585,0 s CPU) |
| Kalibrierungs-Arena w8 ohne Huelle, derselbe Tuerme-Stand g2-b35sN_p2row Epoche 8 als g2-b69sN gegen g2-b70sN (beide `envelope_search_c` 0, B je Runde gestaucht) @400, feste Laenge, NATIV, `--board-calls sequential` (Default der Kette; im Artefakt nicht protokolliert), 2026-12-08; Seed 1 neben dem Ende einer Sonde gestartet (`arena_inference_share_w8_s1.json`, Ueberlappung nach Dateizeiten hoechstens Sekunden), nicht als exklusive Planungsgroesse; Seed 2 keine bekannte Nebenlast (nicht als exklusiv belegt) | 200 Paare = 400 Partien je Seed | 14 | Seed 1 **17,90 s je Partie** (7.158,8 s Wanduhr, 33.227,3 s CPU); Seed 2 **17,64 s je Partie** (7.054,9 s Wanduhr, 32.973,9 s CPU); Artefakte `value_swap_w8_s{1,2}_*` `laufzeit` |
| A1-Arena t1, gemeinsames Netz g2-b28sN gegen Tuerme-Stand g2-b55sN (parametrische Bloecke) @400, feste Laenge, NATIV, `--board-calls sequential` (`tools/chains/entity_g2_towers_a1_arena.ps1` (geloescht 2026-12-11, Git-Historie)), 2026-12-07, GEBREMST (A1 bzw. GPU-Training g2-b52 daneben) | 200 Paare = 400 Partien | 14 | **11,56 / 11,65 s je Partie** (4.625,1 / 4.661,3 s Wanduhr); A1 auf Breite 128 mit Bloecken `logistic` 2.067,8 s, 2.741,1 s GEBREMST |
| K8c, Tessa-Regret der Suchentscheidung auf vorhandenen K8a-Artefakten (`tools/probes/search_decision_regret.py`, entfernt 2026-12-21, Git-Historie), keine Suche, 2026-12-13, GEBREMST moeglich (Parallelsitzung, Last nicht geprueft) | 15 Artefakte, 500 Stellungen aus 145 Val-Dateien | 1 | **148,6 s Wanduhr**, davon 140 s Lesen der Val-Dateien (`search_decision_regret.json` `laufzeit`) |
| Diag-2, Abweichkosten von Weg C (`tools/probes/deviation_cost_distribution.py`), liest die Records der Klasse `policy` des g3-Korpus, keine Inferenz, zweite Maschine, 2026-12-20, Nebenlast nicht vermerkt | 2.200 Dateien, 22.000 Partien | 8 Leseprozesse | **260,4 s Wanduhr**, 1.708,6 s CPU, 0,012 s je Partie (`g3_deviation_cost_distribution.json` `laufzeit`); Hauptmaschine im Probelauf 0,047 s je Partie mit 2 Prozessen, GEBREMST |
| Diag-3, Paare aus Hauptpartie und Ausflug (`tools/probes/excursion_pair_cost.py`), liest die Records der Klasse `excursion` des g3-Korpus, keine Inferenz, Bootstrap 2.000, zweite Maschine, 2026-12-20, Nebenlast nicht vermerkt | 1.401 Dateien, 6.872 Paare | 8 Leseprozesse | **100,5 s Wanduhr**, 645,4 s CPU, 0,0146 s je Paar (`g3_excursion_pair_cost.json` `laufzeit`) |
| Diag-1, Netzfehler hinter einer Abweichung (`tools/probes/deviation_novelty.py`), Inferenz eines g3-b18-Netzes auf dem g3-Val-Satz (Cache `.cache_e2ee562e0f4b`), Bootstrap 2.000, Hauptmaschine, CPU, 2026-12-20, ohne Nebenlast | 100 Dateien, 197.992 Records, je Netz | 6 torch-Threads | **101,4 s Wanduhr** (g3-b18s2), 99,2 s (g3-b18s1), rund 300 s CPU, 0,0005 s je Record (`g3_deviation_novelty_g3-b18s2.json` `laufzeit`) |
| A1-Arena t2, g2-b28sN gegen Tuerme-Stand g2-b57sN (weiche Bloecke) @400, feste Laenge, NATIV, `--board-calls sequential`, 2026-12-07, GEBREMST (A1-Laeufe auf der GPU daneben) | 200 Paare = 400 Partien | 14 | **11,42 / 10,81 s je Partie** (4.569,8 / 4.324,3 s Wanduhr); A1 auf Breite 128 OHNE Nebenlast **791,9 s** (g2-b57s1), neben einer Arena 1.123,8 bis 1.294,4 s GEBREMST |
| A1-Arena t3, g2-b28sN gegen Tuerme-Stand g2-b53sN (freie Bloecke) @400, feste Laenge, NATIV, `--board-calls sequential`, 2026-12-07, GPU frei, daneben nur Commits | 200 Paare = 400 Partien | 14 | **10,22 / 10,16 s je Partie** (4.088,8 / 4.063,6 s Wanduhr) |
| A1-Arena t4, g2-b28sN gegen Tuerme-Stand g2-b54sN (freie Bloecke) @400, feste Laenge, NATIV, `--board-calls sequential`, 2026-12-07, GPU frei, daneben Commits und Auswertungen | 200 Paare = 400 Partien | 14 | **10,31 / 10,62 s je Partie** (4.123,3 / 4.249,6 s Wanduhr) |
| Zwei Paar-Arenen als zwei Prozesse gegen nacheinander (`tools/probes/arena_two_process_check.py`), Tuerme @400, nativ, `sequential`, 2026-12-06, GEBREMST (GPU-Training g2-b42b daneben) | 2 x 10 Partien | 7 je Prozess | nacheinander **17,0 s je Partie** (340,8 s), gleichzeitig **19,7 s je Partie** (393,8 s), Verhaeltnis 1,16; erster Lauf 320,5 gegen 383,5 s (1,20). Gleichzeitige Seeds lohnen nicht |
| K8a, Zugabweichung zweier Wert-Tuerme auf gespeicherten Stellungen (`tools/probes/value_tower_move_divergence.py`), @400, nativ, samt Rauschboden und Wurzelwert-Weg, 2026-12-06, GEBREMST (GPU-Training g2-b43 daneben) | 500 Stellungen (100 je Runde) | 6 Prozesse | **952 bis 1.056 s Wanduhr je Lauf** (vier Laeufe: 1.051,3 / 1.055,5 / 967,2 / 952,3 s; rund 2,1 s je Stellung; `value_move_divergence_{w1,w4}_s{1,2}.json`); das Training daneben lief dabei mit rund 10 statt rund 5 min je Epoche |
| Fortschritts-Lauf Einzelnetz g2-b28sN gegen g1-b58 @400, feste Laenge, NATIV, `--board-calls parallel` (`tools/chains/entity_g2_progress_arena.ps1`), 2026-12-06 | 200 Paare = 400 Partien | 14 | Seed 1 **16,0 s je Partie** (6.411,2 s Wanduhr, 53.846,8 s CPU), GEBREMST neben GPU-Auswertungen; Seed 2 **13,1 s je Partie** (5.241,0 s Wanduhr, 47.692,7 s CPU), in den ersten rund 3 Minuten ein Commit-Haken, sonst keine eigene Nebenlast. Deutlich ueber den 5,6 bis 8,0 s der fruehgestoppten Tore; Ursache nicht untersucht, keine Planungsgroesse |
| Fortschritts-Lauf Tuerme g2-b41sN gegen Einzelnetz g1-b58 @400, feste Laenge, NATIV, `--board-calls parallel` (`tools/chains/entity_g2_progress_arena.ps1`), 2026-12-06 | 200 Paare = 400 Partien | 14 | Seed 1 **18,8 s je Partie** (7.532,5 s Wanduhr, 68.508,6 s CPU), ohne eigene Nebenlast; Seed 2 **21,4 s je Partie** (8.567,1 s Wanduhr, 65.492,5 s CPU), GEBREMST (Bau, `cargo test`, GPU-Training daneben) |
| `--board-calls` sequential gegen parallel mit NATIVER Inferenz, derselbe Block @400 (`tools/probes/paired_gating_board_calls_bytecheck.py`), 2026-12-06, alle GEBREMST (GPU-Training g2-b43 daneben) | je 10 Partien je Betriebsart | 14 (dazu 6 und 8) | Einzelnetze: sequential **10,2 s je Partie**, parallel 12,2 (Verhaeltnis 1,20); Tuerme gegen Einzelnetz: **15,2** gegen 20,6 (1,35); Einzelnetze mit 6 Threads 10,1 gegen 14,1, mit 8 Threads 10,0 gegen 15,0. Planung: native Arenen mit `sequential` fahren |
| Tuerme g2-b35: Phase 1 (8 Epochen, 4.916.099 Zeilen, cuda, 6 Threads) / Phase 2 (nur Wert-Turm, 8 Epochen) / Val-Auswertung 9 Checkpoints (`tools/chains/entity_g2_b35.ps1` (geloescht 2026-12-11, Git-Historie)), 2026-12-05 | je Lauf | 6 | Phase 1 **2.859,7 s** (Seed 2, daneben nur eine Val-Auswertung; Seed 1 3.823,3 s GEBREMST); Phase 2 **2.062,1 / 2.033,7 s** ohne Nebenlast; Val-Auswertung **122 s** exklusiv, 239 bis 556 s gebremst; A1 auf dem Tuerme-Stand 1.068 / 2.237 s GEBREMST |
| Tuerme, Breiten-Arme g2-b36 / g2-b37 / g2-b38: Phase 2 mit kaltem Wert-Turm 512 / 256 / 128 (8 Epochen, 4.916.099 Zeilen, cuda) und ihre Auswertung (`tools/chains/entity_g2_b36_width_readout.ps1` (geloescht 2026-12-11, Git-Historie): 22 Aufrufe `checkpoint_val_eval.py`, 6 gepaart auf 150 Dateien, 16 auf je 40 Dateien), 2026-12-05 | je Lauf | 6 | Training ohne Arena daneben **2.051,7 s** (256) und **2.066,9 s** (128), also wie 512; neben der Arena g2-b41 GEBREMST 4.646 bis 9.559 s; g2-b38s2 2.392,6 s neben einem `cargo`-Lauf (GEBREMST). Auswertung gesamt **901 s** auf der GPU |
| Tuerme, g2-b48 `a` / `b` (Phase 2 mit Quote je Runde, Breite 512 warm, 8 Epochen, 4.916.099 Zeilen, cuda; Reihe `entity_g2_b35_phase2_series.ps1 (geloescht 2026-12-11, Git-Historie) -Arms b48a,b48b`) und Auswertung (`tools/chains/entity_g2_b48_readout.ps1` (geloescht 2026-12-11, Git-Historie): 14 Aufrufe `checkpoint_val_eval.py`, 6 gepaart auf 150 Dateien mit Dump, 8 auf je 40 Dateien), 2026-12-05 | je Lauf | 6 | Training **2.049,9 bis 2.085,1 s** je Lauf (ohne Arena; waehrend g2-b48as1 liefen Commits daneben), Reihe gesamt 8.747 s fuer 4 Laeufe samt eval2. Auswertung gesamt **574 s** auf der GPU, davon 308 s die 6 gepaarten Aufrufe; Dump je Checkpoint rund 57 MB |
| Tuerme, g2-b47 `a` bis `d` (Phase 2 mit weichem Form-Ziel, Breite 128 kalt, 8 Epochen, 4.916.099 Zeilen, cuda; Reihe `entity_g2_b35_phase2_series.ps1 (geloescht 2026-12-11, Git-Historie) -Arms b47a,b47b,b47c,b47d`) und Auswertung (`tools/chains/entity_g2_b47_readout.ps1` (geloescht 2026-12-11, Git-Historie): 6 gepaarte Aufrufe auf 150 Dateien mit Dump, 16 auf je 40 Dateien), 2026-12-05/06 | je Lauf | 6 | Training **2.340,7 bis 2.424,4 s** je Lauf (7 Laeufe); der achte (g2-b47ds2) **15.459,0 s** GEBREMST neben der Wert-Tausch-Arena; ganze Reihe mit Val-Auswertung je Lauf 34.888 s. Auswertung gepaart 634,6 bis 799,7 s je Aufruf, Train/Val 53 bis 336 s je Aufruf, alles GEBREMST (Arena und Sichtung daneben). Sichtung der Wert-Kennzahlen (`entity_g2_value_metric_sweep.ps1` (geloescht 2026-12-11, Git-Historie)): 22 Aufrufe zusammen 21.507 s GEBREMST, Auswertung der 176 Dumps 490 s; `value_tower_metrics.py` mit 24 Paaren auf 22 Dumps 2.827 s (1 Thread) |
| Messfalle 2026-12-01: derselbe Kostenlauf (gleicher Code, gleiche Seeds) lief im ersten Satz 2- bis 4,8-mal langsamer als 20 min spaeter, ohne erkennbare Fremdlast ueber einen Kern | je 10 Partien | 10 | Kostenvergleiche nur innerhalb eines Satzes und mit Wiederholung (par.10.15) |

**Parallelisierung ist ergebnisneutral, gemessen statt angenommen** (20 Seeds
beidseitig): Siegquote 0,450, volle Spalten 1,200 und Punkte 55,0 in BEIDEN
Faellen identisch, bei 4,8-fachem Tempo. Grund:
`PREREG_search_rng_split.md` -- jede Partie haengt an ihrem eigenen,
abgeleiteten Suchstrom.

> Hinweis 2026-10-09 (Projektabschluss): die generationsgebundenen Ketten-Skripte (`night_v34_*`, `night_v35_*`, `v34_*`, `v35_*_generate.sh`,
> `quicklook_b18_chain.sh`, `tree_reuse_arena_chain.sh`, `asym_*_chain.sh`), die diese Tabelle als Quelle nennt, sind aus dem Baum entfernt
> (`docs/closeout_deletion_inventory.md` Abschnitt 5); die Git-Historie behaelt sie. Die Zeilen bleiben als Messprotokoll.

## Generation v24, gemessen am 2026-09-07

Alle Werte aus den Artefakten der Laeufe, nicht geschaetzt. Threads wie angegeben, exklusiv.

| Aufbau | Dauer | Bemerkung |
| --- | --- | --- |
| Gepaarte Arena, 80 Partien @400, threads 10 | **rund 1.060 s** | je Richtung; ein Arm braucht zwei |
| argmax-Instrument, 200 Partien @400, threads 11 | **rund 24 min** | Tor 2a |
| Vollstaendiger Knopf-Arm (Arena beide Richtungen + zwei Instrumente) | **91 min** | K5-Kette |
| Gepaartes Gating, 170 Paare @400, threads 10 | **70 min** | rund 125 s je Block zu 5 Paaren |
| Gepaartes Gating, 200 Paare @400 (Deckel) | **67 min** | |
| Anker-Kante, festes n=150, 6 Worker | **1.282 s** | rund 21 min |
| Champion-2-Kante, SPRT-Stopp nach 75 Paaren | **1.889 s** | rund 31 min |
| Golden Probe fuers Artefakt (10 Sonden @400, einkernig) | **16 min** | |
| Voller Build: cargo test --lib + --no-run + Wheel + Install + Anker beide Modi | **rund 6 min** | 554 Tests |
| Netz-Self-Play, 10 Partien @100 Sims, threads 11 | **37,6 s** | 3,77 s je Partie -- Basis der v25-Hochrechnung |
| restic rewrite + prune + check auf 14,5 GiB | **14 s** | lokale Pack-Dateien |
| Tagesschnappschuss + check | **9 s** | |
| Aktionsprofil-Sonde, 3 Gruppen a 400 Dateien | **rund 4 min** | 1,5 Mio Entscheide |
| **v25-Sockel: 4.000 Partien @100 Sims, threads 11** | **14.426 s = 4h 00m** | 3,61 s je Partie, 659.083 Zuege, 400 Dateien |
| **Cache-Bloecke je Datei, 400 Dateien, 3 Arbeiter** | **1.126 s = 18,8 min** | NEBEN der laufenden Erzeugung, ohne Durchsatzverlust |

**Hochrechnung fuer die v25-Erzeugung** (hergeleitet aus 3,77 s je Partie, NICHT auf dieser
Groesse gemessen): rund 4,2 h je 4.000-Partien-Block, rund 3,0 h fuer die Ausflug-Haelfte
(2.000 Hauptpartien plus 2.000 kuerzere Ausfluege), zusammen etwa 11,4 h.

## Generation v25, gemessen am 2026-09-09

Alle Werte aus den Artefakten der Laeufe. Die Erzeugung lief mit Generator `v24-b07`,
threads 11; Training auf der GPU, Arenen mit threads 10 exklusiv.

| Aufbau | Dauer | Bemerkung |
| --- | --- | --- |
| **Erzeugung Traeger**, 4.000 Partien @100, threads 11 | **14.426,1 s = 4h 00m** | 3,607 s je Partie (`manifest_v24-b07-policy_20260907_194058.json`) |
| **Erzeugung Schwarm temperiert**, 4.000 Partien @100 | **12.755,9 s = 3h 33m** | 3,189 s je Partie, zweite Maschine |
| **Erzeugung Schwarm Ausflug**, 2 x 2.000 Identitaeten | **6.291,1 s + 6.665,7 s = 3h 36m** | 3,142 bzw. 3,329 s je Identitaet; zwei Laeufe, weil `--games` die Ausfluege mitzaehlt (par.19a) |
| **Training v25-b01**, 12 Epochen, 4.704.642 Samples, cuda | **5.779,6 s = 1h 36m** | 27.399,9 s CPU auf 6 Threads, davon 69 s Datenaufbau; rund 8 min je Epoche |
| Gepaartes Gating, SPRT-Stopp nach 40 Paaren, threads 10 | **1.096,2 s = 18 min** | Seed 20261020 |
| Gepaartes Gating, SPRT-Stopp nach 110 Paaren, threads 10 | **3.122,2 s = 52 min** | Seed 20261021 |
| Champion-2-Kante, SPRT-Stopp nach 35 Paaren | **736,7 s = 12 min** | |
| Anker-Kante, festes n=150, 6 Worker | **1.138,4 s = 19 min** | v24-b07 hatte 1.282 s |
| Modell-Snapshot ins restic-Repo (`snapshot_models.ps1`) | **5 s** | 147 Dateien / 581,6 MiB, davon 41 neu |
| Tagesschnappschuss plus `check` | **7 s** | 7.725 Dateien / 9,279 GiB |

**Was daraus fuer v26 folgt** (hergeleitet, nicht gemessen): die drei Erzeugungsbefehle aus
`PREREG_v26_window.md` par.7 kosten zusammen rund 11,1 h, wenn `v25-b01` so schnell zieht
wie `v24-b07`: 4,0 h fuer Nr. 1, 3,5 h fuer Nr. 2 und rund 3,5 h fuer Nr. 3 (4.000
Identitaeten zu 3,142 s). Nr. 3 laeuft diesmal in EINEM Aufruf mit `--games 4000`; in v25
waren es zwei Laeufe zu je 2.000, weil der erste nur 2.002 Identitaeten lieferte.

## Generation v26, gemessen am 2026-09-09

| Aufbau | Dauer | Bemerkung |
| --- | --- | --- |
| **Erzeugung Traeger**, 4.000 Partien @100, threads 11 | **11.077,9 s = 3h 05m** | 2,769 s je Partie (`manifest_v25-b01-policy_20260909_003156.json`), schneller als v25 (3,607), weil der Cache-Waechter seinen Rueckstand abgearbeitet hatte; berichtigt 2026-09-09, vorher standen hier 'rund 3,0 h' und '2,62 s' ohne Artefakt |
| **Erzeugung Schwarm temperiert**, 4.000 Partien | **10.161,0 s = 2h 49m** | 2,540 s je Partie (`manifest_v25-b01-value-tempc_20260909_034044.json`); berichtigt 2026-09-09, vorher stand hier der v25-Schaetzwert 'rund 3,5 h' |
| **Erzeugung Schwarm Ausflug**, 4.000 Identitaeten | **8.837,9 s = 2h 27m** | 2,21 s je Identitaet, EIN Lauf mit `--games 4000` |
| **Training v26-b01**, 12 Epochen, 4.512.977 Samples | **7.441,0 s = 2h 04m** | 34.539,8 s CPU auf 6 Threads, 30,1 s Datenaufbau; langsamer als v25 (5.780 s), weil die G-2-Sonden daneben liefen |
| Gepaartes Gating, 200 Paare @400, threads 10 | **4.281 s / 4.269 s** | rund 21,4 s je Paar |
| Gepaartes Gating, SPRT-Stopp nach 70 Paaren | **1.453 s** | |
| Anker-Kante, festes n=150, 6 Worker | **1.106 s** | |
| Champion-2-Kante gegen das ARTEFAKT, n=150, 6 Prozesse | **rund 36 min** | frozen_referee_match, inkl. Handshake und Golden-Selbsttest |
| Golden Probe fuers Artefakt (10 Sonden @400) | **rund 17 min** | |
| Korpus-Vielfaltssonde, 400 Partien einkernig | **4.234 s** | 10,6 s je Partie -- die Prereg hatte "Minuten" geschaetzt |
| Korpus-Divergenzsonde, 1.002 gepaarte Partien | **6.444 s** | |
| Modell-Snapshot ins restic-Repo | **4 s** | |
| Netz-Paritaets-Fixture (cargo test, warmes target) | **rund 10 s** | plus Gegenprobe |

**Fuer v27 folgt daraus** (hergeleitet aus den drei v26-Manifesten, 30.076,8 s): die drei
Erzeugungsbefehle kosten zusammen rund 8,4 h, die Kette danach rund 2,5 h bis zum fertigen
Training.

## Generation v27, gemessen am 2026-09-10 (Erzeugung)

Generator `v26-b01`, je 4.000 Partien @100, threads 11, Cache-Waechter mit 3 Workern daneben
(`laufzeit`-Bloecke in `data/manifest_v26-b01-*.json`):

| Aufbau | Dauer | Bemerkung |
| --- | --- | --- |
| **Erzeugung Traeger** (policy, Weg C) | **13.769,2 s = 3h 49m** | 3,442 s je Partie (v26: 2,769) |
| **Erzeugung Schwarm temperiert** | **12.574,6 s = 3h 30m** | 3,144 s je Partie (v26: 2,540) |
| **Erzeugung Schwarm Ausflug**, `--games 4000` | **10.567,7 s = 2h 56m** | 2,640 s je Identitaet, 4.003 Identitaeten, 401 Dateien (v26: 2,207) |
| **zusammen** | **36.911,5 s = 10,25 h** | 23 % langsamer als v26 (30.076,8 s) bei gleicher Konfiguration; Ursache NICHT gemessen (Kandidaten: Waechter-Last beim Blockbau der neuen Dateien, OneDrive-Sync). Fuer die Planung der naechsten Erzeugung gilt die langsamere Zahl |

## Generation v28, gemessen am 2026-09-11 (Erzeugung)

Generator `v27-b01`, je 4.000 Partien @100, threads 11, Cache-Waechter daneben, dazu die
Claude-Partien der Parallelsitzung (Nebenlast klein, aber vorhanden; `laufzeit`-Bloecke in
`data/manifest_v27-b01-*.json`):

| Aufbau | Dauer | Bemerkung |
| --- | --- | --- |
| **Erzeugung Traeger** (policy, Weg C) | **12.732,4 s = 3h 32m** | 3,183 s je Partie (v27: 3,442) |
| **Erzeugung Schwarm temperiert** | **11.632,4 s = 3h 14m** | 2,908 s je Partie (v27: 3,144) |
| **Erzeugung Schwarm Ausflug**, `--games 4000` | **11.361,3 s = 3h 09m** | 2,837 s je Identitaet, 4.005 Identitaeten, 401 Dateien (v27: 2,640) |
| **zusammen** | **35.726,1 s = 9,92 h** | 3 % schneller als v27 (36.911,5 s). Die v26-Zahl (30.076,8 s) ist KEINE Referenz derselben Maschine: Teile der v26-Erzeugung liefen ausgelagert (Nutzer 2026-09-11); die "Verlangsamung" seit v27 ist damit kein Befund. Planungsgroesse fuer diese Maschine: rund 10 h |
| Tor 2a ex post (`corpus_sanity_check.py`, 4.000 Partien) | 270,7 s | 1 Thread |
| Kette Schritte 2-6 (Manifest, G-2, Fenster, Monolith-Schluessel) | 5 s | Bloecke lagen bereits (Waechter); der erste Merge starb an 24 Bloecken mit 755 Spalten (PREREG_v28_window.md par.10), Neubau der 24 Bloecke 112 s |
| Monolith-Merge 2.800 Bloecke, 1,10 GB | 531 s = 9 min | Wiederaufnahme 10:20:16-10:29:07, mit Formen-Waechter |
| **Training v28-b01**, 12 Epochen, Fenster 2.947 Dateien, 4,43 M Zustaende | **5.156,6 s = 1,43 h** | Datenaufbau 33,5 s, fast-loader, cuda; v27: 5.116,7 s |
| **Tor 1** gepaartes Gating @400, 10 Threads, `--log-games`, Seed 20261036 (SPRT-Stopp nach 145 Paaren) | **3.979,6 s = 66 min** | 290 Partien, 13,7 s je Partie |
| **Tor 1** Replikation Seed 20261037 bis zum Deckel 200 Paare | **5.446,0 s = 91 min** | 400 Partien, 13,6 s je Partie (v27: 5.182 s) |
| Tor 2b `arena_column_probe.py` auf 290 / 400 Partie-Logs | 83 s / 108 s | 1 Thread, Replayer |
| Plattenpunkte je Kriterium (`plate_points_from_arena.py`, 400 Partien) | unter 10 s | – |
| Blockbau 2.947 Dateien unter neuem Schluessel, 6 Worker, Rust-Merkmalsbauer (`MOSAIC_FEATURES_FROM_RUST=1`) | 1.582 s = 26 min | 1,86 Bloecke je s; Python-Pfad nicht unter gleichen Bedingungen gemessen |
| Monolith-Merge 2.800 Bloecke, 1,11 GB (b02) | 551 s = 9 min | mit Formen-Waechter |
| Blockbau 2.800 Dateien unter NEUEM Schluessel `421448d12eb8` (Formel-Version, `MOSAIC_FEATURES_FROM_RUST=1`), 6 Worker, PLUS Merge (Kette `night_v29_b08_head_pair.sh`, 2026-09-17 09:34-10:07) | **1.964 s = 32,7 min** gesamt, Bloecke rund 1.100 s (2.235 nach 1.096 s) | exklusiv; erste Kette auf dem Schluessel mit Formel-Version |
| Kompilat Variante C + Stichentscheid-Knopf 2026-09-17: `cargo test --release --lib` (Build 45 s, 703 Tests 100 s) / `--no-run` / Fixture-Neubau / `maturin build --release` | 146 s / rund 60 s / 2 x 0,1 s / 72 s inkl. Fixture-Test | neben GPU-Training v29-b08 (Val-Cache-Bau einkernig) |
| Training Warm-Start 12 Epochen, b03-Rezept mit ownership-Loss 0 und ohne endgame-Kopf (v29-b08, `manifest_train_v29-b08_20260917_100659.json`), `--fast-loader`, Monolith per `--cache-file`, Val-Cache neu (147 Dateien, einkernig, rund 8 min) | 4.538.842 Samples, 794 | CUDA, GEBREMST (Kompilat 10:12-10:14 daneben) | **4.456 s = 74 min** (b06 ohne Nebenlast 57 min) |
| Tor 1 b08 gegen b03, Seeds 20261160 / 20261161, je 200 Paare mit Logs, kein Frueh-Stopp | 4.606,9 s / 4.605,4 s | 11,5 s je Partie, 10 Threads, exklusiv (Referenz fuer die 884-Kette) |
| Kostentor Variante C (884-Wheel mit Tiling-Projektion im Encoder): Champion gegen sich selbst, 2 x 20 Paare, 10 Threads, Logs | 11,84 s / 11,34 s je Partie | exklusiv; gegen 11,5 s (Tor 1 b08, altes Wheel, exklusiv) +0,6 Prozent; gegen die registrierte Referenz 13,33 s (neben GPU-Training) -13 Prozent |
| Blockbau 2.800 Dateien unter 884 (Tiling-Projektion je Record, Schluessel `790ac07353a6`), 6 Worker, plus Merge | **2.144 s = 35,7 min** | exklusiv; gegen 1.964 s unter 794 am selben Tag +9,2 Prozent |
| A/B Stichentscheid an gegen aus, Champion @400, 200 Paare mit Logs, 10 Threads | 6.183 s = 103 min | 15,5 s je Partie NEBEN GPU-Training v29-b07 (exklusiv waeren rund 11,5 s) |
| Training Warm-Start 12 Epochen, b03-Rezept 1:1 auf 884 Eingaengen (v29-b07, `manifest_train_v29-b07_20260917_145251.json`), `--fast-loader`, Monolith per `--cache-file`, Val-Cache neu | 4.538.842 Samples, 884 | CUDA, GEBREMST (A/B mit 10 Threads daneben, Commit-Hook) | **6.757 s = 113 min** |
| Tor 1 b07 (884) gegen b03 (794) auf dem 884-Wheel, Seeds 20261190 / 20261191, je 200 Paare mit Logs | 4.971,5 s / 4.794,2 s | 12,4 / 12,0 s je Partie, 10 Threads, exklusiv; gegen 11,5 s auf dem 794-Wheel +4 bis +8 Prozent (Encoder-Projektion) |
| Training Warm-Start 12 Epochen, v30-Rezept auf 884 (v29-b09: moon 0, ownership 0, ohne endgame; `manifest_train_v29-b09_20260917_200920.json`), Monolith per `--cache-file`, Val-Cache-Treffer | 4.538.842 Samples, 884 | CUDA, GEBREMST (K6-A/B 10 Threads daneben) | **4.330 s = 72 min**; Split plus Merge liegender Bloecke vorher 827 s |
| K6: Kostentor 2 x 20 Paare exklusiv / A/B Dosis 0,5 (195 Paare, SPRT-Stopp) neben GPU-Training | 11,82 / 11,98 s je Partie / 5.879 s = 98 min, 15,1 s je Partie | Kostentor auf dem 884-Wheel mit K6 gegen 11,5 s Referenz +3,5 Prozent; A/B gebremst durch das Training |
| Tor 1 b09 (884) gegen b03 (794), Seeds 20261220 / 20261221, je 200 Paare mit Logs | 4.912,1 s / 5.090,3 s | 12,3 / 12,7 s je Partie, 10 Threads, exklusiv bis auf den Commit-Hook um 21:40 |
| K6 A/B Dosis 0,25 gegen aus, Champion @400, 200 Paare mit Logs, 10 Threads | 4.925,6 s = 82 min | 12,3 s je Partie, exklusiv, 884-Wheel |
| Champion-Kanten je Kandidat (884-Wheel, exklusiv): Gating 2 x 200 Paare / Anker 150 Partien hv1_anchor_seg2@150 (damals hv4_anchor) / Champion-2 150 Partien @400 | 4.898 + 4.896 s bzw. 4.778 + 4.855 s / 1.246 bzw. 1.281 s / 2.388 bzw. 2.340 s | Summe je Kandidat rund 3,7 h; b07 01:48-05:36, b09 05:36-09:21 |
| 414/888-Wheel: Kostentor b10 gegen sich selbst 2 x 20 Paare / A/B b11 gegen b09 (175 Paare, SPRT H1) / Self-Play-Probe 20 Partien @100 mit neuen Knoten | 17,1 und 15,3 s je Partie / 5.040 s = 14,4 s je Partie / 79,6 s = 3,98 s je Partie | exklusiv; gegen 12,0 s (884-Wheel) +35 Prozent; Probe gegen v28-Erzeugung 3,18 s je Partie +25 Prozent |
| **Training v28-b02** (Variante B, 755), 12 Epochen | **5.262,3 s = 1,46 h** | GEBREMST (cargo test des Pre-push-Hakens um Epoche 6/7); b01 5.156,6 s |
| Tor 1 b02 gegen b01, Seeds 20261038 / 20261039, je 200 Paare mit Logs | 5.562,5 s / 4.773,3 s | 13,9 bzw. 11,9 s je Partie, 10 Threads; der zweite Lauf ohne Nebenlast |
| Block-Ziehungs-Diagnostik (`dome_stack_known_block_draw_probe.py`, 400 Partien) | 105 s / 129 s | 1 Thread, Replayer |
| K3-D-Bau: `cargo test --release --lib` (576 Tests) / Wheel / Anker-Drift | 80 s Tests, 26 s Wheel-Bau, rund 25 s Drift | Vollast nur beim Bauen |
| Ablation b03: Monolith 2.546 Bloecke / Training 3,88 M Zustaende / Tor 1 (80 + 35 Paare) | 7 min / 4.322 s / 1.994 s + 868 s | Nebenlast: Claude-Partien der Parallelsitzung |
| Ablation b04: Monolith 2.403 Bloecke / Training 3,60 M Zustaende / Tor 1 (60 + 115 Paare) | 6 min / 4.511 s / 1.581 s + 2.922 s | dito |
| Code-Abschluss Stufe 1: Tests (585) / Paritaets-Fixture / Wheel / Drift | 80 s / 14 s / 26 s / 17 s | – |
| Anker-Kante Segment 2 (hv1_anchor_seg2, `frozen_referee_match.py`, n=150, 6 Worker), 3 Kanten | **1.441 / 1.491 / 1.489 s** | 9,6-9,9 s je Partie; Artefakte `anchor_v2_arena_<name>.json` |
| Nachbar-Kante Segment 2 v28-b02 gegen v27-b01 (paired_gating, 10 Threads, Logs), SPRT nach 115 Paaren | **3.243 s** | 14,1 s je Partie |
| Knopf-Bau 2026-09-12: Lib-Tests (601) / no-run / Wheel+pip / Drift / Konservierung / Sonden-Rauchtest | 84 s / 33 s / 34 s / 19 s / 12 s / 18,7 s | `tools/night_v28_knob_build.sh` |
| Replikation Nachbar-Kante Seed 20261046, 200 Paare bis zum Deckel, 10 Threads, Logs | **5.449 s** | 13,6 s je Partie |
| Spaltensonde / Plattenpunkte je Kante (230 bzw. 400 Partien, Replay) | 49 s + 1 s / 108 s + 1 s | einkernig |
| Champion-2-Kante gegen Artefakt v26-b01 (Cross-Aera, 150 Partien, 6 Prozesse) | **2.516 s** | 16,8 s je Partie |
| sigma/Prior-Balance (300 Zustaende @400) / Platt v3 / Platt v1 | 787 s / 12 s / 9 s | |
| Paritaets-Fixture schreiben + Gegenprobe (je cargo test, warm) | 2 x ~14 s + Bau ~32 s | ein Schreiblauf scheiterte an einer OneDrive-Dateisperre (os error 32), Wiederholung gruen |
| Abnahme Variante B 2026-09-17 (`MOSAIC_ROUND_TRANSITION_LEAF`): `--no-run` / `maturin build --release` / `pip install` / Lib-Suite 673 Tests / Anker-Drift / Anker-Konservierung | 56 s / 28 s / 3 s / 108,4 s (78,1 s Testzeit) / 22,4 s / 16,6 s | warmes `target`; zweites Wheel mit dem Diagnose-Export 26 s + 1 s, Drift 22,8 s, Konservierung 16,4 s |
| R5-Kalibrierung (`r5_value_calibration.py`, Kennlinie 233 + 24 Zustaende x 6 Kombinationen @400, 1 Thread) | **854,9 s** (14 min 15 s) | 2026-09-21 am Champion `v31-b01`; 6,15 s je Zustand-Kombination-Paar. Hochrechnung aus einem Kleinlauf lag 30 Prozent zu tief -- ein Kennlinienpunkt ist billiger als ein Messpaar |
| R4b-Kalibrierung (`r4_value_calibration.py`, 72 Zustaende x 16 Refills @400, 1 Thread) | **2.693,7 s** (44 min 55 s) | 2026-09-21 am Champion `v31-b01`; 37,4 s je Zustand. Vorab am Rauchtest hochgerechnet: 2x3 = 22 s, 2x16 = 77 s -> 2,12 s je Suche, Schaetzung 41 min, tatsaechlich 45 -- 10 Prozent zu tief |
| Tiling-Cache-Trefferquote (`tiling_cache_hit_rate_measurement`, `-- --ignored`) / `cargo bench --bench clone_cost` | rund 100 s (in der Lib-Suite) / 16 s | 2026-09-21: plain 96,9 Prozent Treffer (47.372 Aufrufe, 1.446 verschiedene Braetter), endaware 77,9 Prozent; `gamestate_clone_midgame` **4,61 us** (vorher als 6,12 us im Werkzeug verdrahtet) |
| Torlauf eines Rust-Buendels 2026-09-21 (par.8i): `--no-run` / Lib-Suite 700 Tests / `maturin build --release` / `pip install` / Anker-Drift / Werkzeug-Tests 171 / Konventions-Check | 60 s / 99,3 s / 32,4 s / ~3 s / ~22 s / 1,2 s / ~4 s | warmes `target`; `--no-run` faellt von 86 s auf 60 s, nachdem neun `engine/examples/` entfernt sind -- der pre-push kompiliert sie bei JEDEM Push mit |
| Sichttor Variante B (`round_transition_leaf_sight_gate.py`), 300 Blatt-Zustaende Runde 3/4 | **41,1 s** (CPU 40,4 s) | 1 Thread, 0,137 s je Zustand; Loeser plus EINE Neubefuellung je Zustand |
| Paritaetssonde Rust gegen Python (`feature_parity_rust_python.py`, 4 Partien + 3 Korpusdateien) | 14,0 s | 1 Thread; Stand 2026-09-17 ROT in der Korpus-Population (Kanal 76), Befund aelter als der Variante-B-Bau |
| Einfrieren v28-b02: venv 24 s / Golden Probe (10 Sonden @400, einkernig) **1.450 s** / Referee-Selbsttest 2 Partien 78 s | | `tools/night_v28_freeze.sh` |
| Ueberraschungs-Kante v24-b05 gegen v24-b04 (paired_gating, SPRT H0 nach 100 Paaren, 10 Threads, Logs) | **2.731 s** | 13,7 s je Partie |
| C2 argmax-Instrument (self_play.py 200 Partien @400 deterministisch, 11 Threads) plus corpus_sanity_check | **~2.050 s + 12 s je Lauf** (4 Laeufe 07:31-09:49) | 10,3 s je Partie |
| Orakel-Bruecke Such-Variante (oracle_metrics --search-sims 400, frozen_v3, 1.144 Zustaende, einkernig) | **343-371 s je Einstellung** | 0,33 s je Zustand |
| Dritter Seed Nachbar-Kante, 200 Paare bis zum Deckel, Fruehstopp aus, 10 Threads, Logs | **5.405 s** | 13,5 s je Partie |
| Startkuppel Stufe 0 (arena_match Heuristik, 9 Slots x 60 Partien x 2 Sims-Stufen, threads 0) | **430 s** fuer 1.080 Partien | 0,40 s je Partie |
| argmax-Instrument je Knopf (Jokerfeld / K3-D, 200 Partien @400) | 41 min (gebremst, neben Push-Build) / 36 min | |
| Such-Start A/B (paired_gating, SPRT H0 nach 95 Paaren, 10 Threads, Logs) | **2.977 s** | 15,7 s je Partie (Such-Start kostet je Partie eine Suche mehr) |
| Such-Start A/B Wiederholung (SPRT H0 nach 85 Paaren) / Spaltensonde Replay 170 Partien / Plattenpunkte | **2.545 s** / 48 s / < 5 s | 15,0 s je Partie |
| Sprosse Netz@100 gegen Heuristik-Artefakt (Referee, 50 Partien, 6 Prozesse) / Netz@100 gegen Netz@400 live (paired_gating, 30 Paare, 10 Threads, Logs) | 155-167 s / 497 s | 3,2 s / 8,3 s je Partie |
| Champion v28-b02@100 gegen @400 (paired_gating, 15 Paare, Logs) / Spaltensonde Replay 30 Partien | 256 s / 6 s | 8,5 s je Partie |
| Netz@25 gegen Heuristik-Artefakt @150 (Referee, 50 Partien) / Netz@25 gegen Netz@100 live (paired_gating, 50 Paare) | 73-92 s / 294 s | 1,6 s / 2,9 s je Partie |
| Heuristik-Artefakt @600 gegen @150 (Referee, 150 Partien, 6 Prozesse) / Netz@25 gegen Heuristik @600 (150 Partien) | 111 s / 254 s | 0,7 s / 1,7 s je Partie |
| Sprossen-Kanten (frozen_referee_match, 50 Partien, 6 Prozesse) | Netz gegen Netz-Artefakt 917-963 s; Heuristik gegen Heuristik 53 s; Netz gegen Heuristik 365-464 s | je Block |
| Treppe 2026-09-13: Netz@100 gegen Heuristik-Artefakt @600 (Referee, 3 x 50 Partien, 6 Prozesse) | 166 / 164 / 151 s | 3,2 s je Partie; `rung_v22b05s100_vs_hv4s600_b*.json` |
| Treppe 2026-09-13: Netz@400 gegen Heuristik-Artefakt @600 (Referee, 3 x 50 Partien, 6 Prozesse) | 389 / 421 / 413 s | 8,2 s je Partie; `rung_v22b05s400_vs_hv4s600_b*.json` |
| Treppe 2026-09-13: Netz@25 gegen Netz@100 live (paired_gating, 75 Paare bis zum Deckel, 10 Threads, Logs) | **423 s** | 2,8 s je Partie; `paired_gating_v22-b05_s25_vs_s100_seed53_full.json` |
| Treppe 2026-09-13: Netz@100 gegen Netz@400 live (paired_gating, 75 Paare bis zum Deckel, 10 Threads, Logs) | **1.062 s** | 7,1 s je Partie; `paired_gating_v22-b05_s100_vs_s400_seed54_full.json` |
| hv2-Gegenprobe Startkuppel (9 Slots x 20 Referee-Partien, 6 Prozesse) | **219 s** | 1,2 s je Partie |
| hv3: Bau-Tore (629 Tests 85 s, Wheel, Drift, Konservierung) / Einfrieren mit Golden Probe / venv+Konservierung / 2 Heuristik-Kanten a 150 | 4 min / 30 s / 30 s / je ~2 min | `tools/night_hv3_freeze_edges.sh` |
| Such-Start Huellen-Diagnose (2 x 100 Partien @400 argmax) | 37 min / 30 min | |
| Platte/Rotation-Sonde Startkuppel (netzfrei, hv1, 200 Seeds x 2 Arme x Paarungen @25 und @400 = 800 Partien, alle Kerne) | **322 s** | 0,40 s je Partie |

## Generation v27, gemessen am 2026-09-10 (Abnahmen und Promotion)

| Aufbau | Dauer | Bemerkung |
| --- | --- | --- |
| **Training v27-b01**, 12 Epochen, Fenster 2.947 Dateien | **5.116,7 s = 1h 25m** | 25.933 s CPU, Datenaufbau 35,4 s; Maschine sonst frei |
| Kette Schritte 1-6 (4 Trägerkennzahlen, Manifeste, Fenster, Monolith) | **rund 31 min** | Bloecke lagen vom Waechter vollstaendig vor |
| Gepaartes Gating 200 Paare @400, threads 10, MIT `--log-games` | **5.181,5 s / 5.189,7 s** | 13,0 s je Partie; ohne Logs 10,7 s (v26). Artefakt 9,8 MB |
| Gepaartes Gating, SPRT-Stopp nach 45 Paaren, mit Logs | **1.139,5 s** | |
| Spaltensonde auf 400 Partie-Logs | **83 s** einkernig | |
| Anker-Kante, festes n=150, 6 Worker | **1.333,3 s** | 8,9 s je Partie |
| Champion-2-Kante gegen das Artefakt v25-b01, n=150, 6 Prozesse | **2.578 s = 43 min** | inkl. Handshake und Golden-Selbsttest |
| sigma/Prior-Kalibrierung, 300 Zustaende @400 | **rund 13 min** | |
| Platt-Fit, 1.440 Zustaende | **rund 10 s** je Set | |
| Golden Probe fuers Artefakt (10 Sonden @400) | **rund 23 min** | 14:53-15:16 |
| Referee-Selbsttest, 2 Echtpartien | **67 s** | |
| Paritaets-Fixture (cargo test, warmes target) | **rund 12 s** je Lauf | plus 43 s Kompilat |
| Anker-Drift-Pruefung nach Wheel-Bau | **rund 25 s** | 1.763 Schritte |
| A/B-Kante ueber den Referee, gleiches Netz, Live gegen Artefakt, n=150, 6 Prozesse | **2.515 s / 2.621 s** | rund 17 s je Partie |
| Orakel-Replay einer Partie, 98 Entscheidungen @400 (exakter Zustand) | **rund 290 s** | je Lauf |
| Null-Klammer-Sonde Stufe 0, 4.000 Partien plus 30 Logs, einkernig | **283 s** (360 s unter Fremdlast) | |
| Wheel-Bau plus Install | **rund 30 s** (warmes target) | |

## Sims-Kurve am Champion v28-b02, gemessen am 2026-09-13 (`PREREG_search_depth_column_optimum.md` par.8e)

| Aufbau | Dauer | Anmerkung |
| --- | --- | --- |
| Teil A, gepaarte Arena v28-b02@100 gegen @400, 75 Paare, threads 10, mit `--log-games` | **1.121,1 s** | 7,474 s je Partie, 150 Partien, Seed 20261055 |
| Teil A, dasselbe mit @200 gegen @400 | **1.385,9 s** | 9,239 s je Partie, Seed 20261056 |
| Teil A, dasselbe mit @600 gegen @400 | **2.363,8 s** | 15,758 s je Partie, Seed 20261057 |
| Teil B, argmax-Self-Play @100, 200 Partien, threads 11 | **791,2 s** | **3,956 s je Partie**, 35.348 Zuege |
| Teil B, argmax-Self-Play @200 | **1.047,3 s** | **5,237 s je Partie**, 35.296 Zuege |
| Teil B, argmax-Self-Play @400 | **1.492,9 s** | **7,464 s je Partie**, 35.537 Zuege |
| Teil B, argmax-Self-Play @600 | **2.112,5 s** | **10,563 s je Partie**, 35.403 Zuege |

Die Teil-B-Zeilen sind die Kostenbasis fuer den Zuschnitt eines Sockels von 4.000 Partien:
@100 4,40 h, @200 5,82 h, @400 8,29 h, @600 11,74 h (Multiplikation der gemessenen Sekunden je
Partie, auf dieser Groesse selbst nicht gemessen). **Falle:** der `laufzeit`-Block IM Artefakt
`depth_curve_<S>_v28b02.json` misst den Auswertungslauf von `corpus_sanity_check.py` (10-11 s,
threads 1, `s_je_partie` null), NICHT die Erzeugung; die Erzeugungsdauer steht in
`data/manifest_depth<S>-v28b02_*.json`.


## Encoder-Abschnitt 16 und die Nacht-Werkzeuge, gemessen am 2026-09-13/14

**ACHTUNG, alle Zahlen dieses Abschnitts sind GEBREMST:** sie wurden waehrend der laufenden
v29-Erzeugung genommen (Offenlegung in `evaluations/STATUS.md` Abschnitt 1). Als Planungsgroesse
taugen sie deshalb nur als Obergrenze.

| Lauf | Dauer | Bemerkung |
| --- | --- | --- |
| `cargo test --release --lib` (641 Tests, Abschnitt 16 gebaut) | **149,6 s** bis **194,2 s** | dreimal gefahren NEBEN DER ERZEUGUNG; die Streuung ist die Nebenlast |
| dieselbe Suite neben einem GPU-Training statt neben der Erzeugung | **100,3 s** | der Vergleich zeigt, was die Erzeugung gekostet hat: rund die Haelfte |
| Kompilieren allein (warmes target, nach Encoder-Aenderung) | **76 s** bis **83 s** | – |
| Feature-Golden-Fixture neu schreiben (`MOSAIC_UPDATE_FEATURE_FIXTURE=1`) | **0,05 s** Test plus 83 s Bau | 130 Zeilen |
| Netz-Paritaets-Fixture neu schreiben (3 Partien, 8 Sims) | **29,8 s** Test, 33,2 s gesamt | Champion v28-b02 |
| `cargo test --release --no-run` (alle Ziele) | rund **80 s** | Beispiele und Benchmarks |
| `dead_unit_probe.py`, 3 Modelle x 24 Zustaende | **1,5 s** | voller Satz (1.800) ungemessen |
| `corpus_behaviour_audit.py`, 10 Partien aus einer Datei | **0,5 s** bis **1,1 s** | rund 0,05 s je Partie |
| `corpus_behaviour_audit.py`, 2.500 Partien aus 228 Dateien | rund **2 min** | single-threaded, nur Lesen |

**Zwei Stolperfallen, beide mit Wiederholung geloest** (Muster `pitfalls.md`): zweimal brach
`cargo test` mit `LNK1104: cannot open file ... .exe` ab, weil der Testlaeufer des VORIGEN Laufs
die Datei noch hielt. Kein Testfehler, kein Schaden -- aber wer die Laeufe hintereinander
startet, muss das Ende des vorigen abwarten, nicht nur seinen Exit-Code.

## Counterfactual-Ranking-Sonde (Stufe 0), gemessen am 2026-09-17, exklusiv

`tools/probes/counterfactual_tiling_ranking.py`, registrierte Einstellungen
**sims 400 / M 6 / max-cands 4**, 1 Thread, ONNX-Sitzung einmal gebaut. Die beiden Runden
kosten VERSCHIEDEN viel, und zwar um den Faktor 3,7: in R4 antwortet nach der Neubefuellung
der Runde-5-Alpha-Beta-Loeser, der die Sim-Zahl nicht liest, in R1-R3 laeuft die Baumsuche
wirklich. Eine Zahl auf die andere Runde hochzurechnen geht deshalb schief.

| Lauf | Umfang | Wanduhr | s je Stellung | Artefakt |
| --- | --- | --- | --- | --- |
| Kostenmessung R4 | 3 Stellungen, 8 Paare | 9,4 s | **3,132** | `counterfactual_ranking_cost_probe.json` |
| Kostenmessung R3 | 3 Stellungen, 18 Paare | 35,1 s | **11,708** | `counterfactual_ranking_cost_probe_r3.json` |
| Volllauf R4 (400 Fensterdateien, Deckel 2 je Datei) | 800 Stellungen, 3.744 Paare | **2.644,5 s** (44 min), CPU 2.596,6 s | **3,306** | `counterfactual_ranking_r4.json` |
| Volllauf R3 (150 von 400 Dateien gebraucht) | 300 Stellungen, 1.461 Paare | **3.283,3 s** (55 min), CPU 3.229,7 s | **10,944** | `counterfactual_ranking_r3.json` |

**Planungsgroesse:** rund 3,3 s je R4-Stellung und rund 11,7 s je R3-Stellung; das Angebot des
v29-Fensters ist bei `--max-per-file 2` ueber 400 Dateien auf rund 800 Stellungen je Runde
begrenzt (in R4 gemessen: 800 aus 1.106 gescannten, der Rest ist eindeutig).

## Generation v30, gemessen ab 2026-09-18 (Erzeugung)

Generator `v29-b11` (888 Eingaenge, 414 Aktionen, Vertragshash `6ef829e564c58bd5`), je 4.000
Partien @100, threads 11, Cache-Waechter mit 3 Arbeitern daneben, Spec
`models/v30_generation.spec.json`, `MOSAIC_STACK_DRAW_RESEARCH=1`.

**Namensfalle beim Bezug** (beim Nachtragen am 2026-09-18 fast falsch etikettiert): Dateien und
Manifeste heissen nach dem GENERATOR, nicht nach der Generation. `manifest_v27-b01-policy_*`
traegt die v28-Erzeugung, `manifest_v28-b02-policy_*` die v29-Erzeugung, `manifest_v29-b11-*`
diese hier. Wer "gegen v28" schreibt, muss sagen, welche der beiden Zahlen er meint.

| Aufbau | Dauer | Bemerkung |
| --- | --- | --- |
| **Erzeugung Traeger** (policy, Seed 20260930) | **18.984,2 s = 5h 16m** | 4,746 s je Partie, n = 4.000 Partien, 790.970 Zuege, 400 Dateien (`manifest_v29-b11-policy_20260918_145006.json`); `cpu_s` nicht messbar, `os.times()` fuehrt auf dieser Plattform keine Kinderzeiten |
| **Erzeugung Schwarm temperiert** (value-tempc, Seed 20260931) | **16.183,5 s = 4h 30m** | 4,046 s je Partie, n = 4.000 Partien, 792.342 Zuege, 400 Dateien (`manifest_v29-b11-value-tempc_20260918_201044.json`); 14,8 Prozent billiger als der Traeger, wie in v28 (dort 8,6 Prozent) |
| **Erzeugung Schwarm Ausflug** (value-excursion, Seed 20260932) | **14.744,0 s = 4h 06m** | 3,680 s je Identitaet, n = 4.006 Identitaeten, 699.929 Zuege, 401 Dateien (`manifest_v29-b11-value-excursion_20260919_004031.json`) |
| **zusammen** | **49.911,7 s = 13,86 h** | 2026-09-18 14:50 bis 2026-09-19 04:46, durchgehend mit Cache-Waechter (3 Arbeiter) daneben. Gegen v28 (35.726,1 s = 9,92 h) **+39,7 Prozent**; die Planungsannahme war 10,5-14 h (`PREREG_v30_window.md` par.7), getroffen am oberen Rand |

**Kette danach** (Tor 0, Fenster, Monolith, Training; die Erzeugungssumme oben bleibt davon unberuehrt):

| Aufbau | Dauer | Bemerkung |
| --- | --- | --- |
| Blockbau fuers Fenster (2.947 Dateien) NACH einem mitlaufenden Cache-Waechter | **4 s** | der Waechter hatte alle Bloecke vorgebaut; die Kette fand nichts mehr zu tun |
| Monolith-Merge 2.800 Bloecke unter 888 | **611 s = 10 min** | Schluessel `ec851c536ffd`, Stempel geprueft |
| **Training v30-b01 KALTSTART**, 12 Epochen, 4,89 Mio Samples, 888/414 | **3.652,4 s = 1,01 h** | cuda, fast-loader, `cpu_s` 18.257,2 bei 6 Threads, Datenaufbau 39,7 s. **ANNAHME war 2,3-2,6 h** (aus v23-b06, 714 Eingaenge) -- die alte Kaltstart-Zahl taugt als Bezug NICHT mehr |

**Kostenvergleich je Partie, Grundmenge jeweils die Policy-Klasse einer vollen Erzeugung mit
4.000 Partien @100 und threads 11, Einheit Sekunden je Partie:**

| Erzeugung | Generator | s je Partie | gegen v30 |
| --- | --- | --- | --- |
| v28 | `v27-b01` | 3,183 | v30 ist **+49,1 Prozent** teurer |
| v29 | `v28-b02` | 3,943 | v30 ist **+20,4 Prozent** teurer |
| **v30** | **`v29-b11`** | **4,746** | – |

Die 20-Partien-Stichprobe der Abnahme-Kette hatte 3,98 s je Partie und daraus +25 Prozent gegen
die v28-Erzeugung geschaetzt (`PREREG_minimal_strength_core.md` 10.17). Auf voller Strecke liegt
der Aufschlag gegen dieselbe Bezugslinie bei +49,1 Prozent, gegen die naeherliegende v29-Linie
bei +20,4 Prozent. **Beide Lesarten liegen ueber der 15-Prozent-Schwelle**, an der STATUS
Abschnitt 6 Punkt 2 die v31-Wiedervorlage des Budget-Knopfs fuer die Hilfsknoten faellig macht;
die Wahl der Bezugslinie aendert den Entscheid also nicht.

### Nachtrag 2026-09-19: die Kette nach dem Kaltstart-Training

Alle Zahlen aus den Artefakten des Laufs, nicht geschaetzt. **GEBREMST** heisst: eine zweite
Last lief daneben (GPU-Training neben CPU-Arena ist erlaubt, `working_rules.md`), die Zahl ist
mit einer exklusiven nicht vergleichbar.

| Aufbau | Dauer | Bemerkung |
| --- | --- | --- |
| **Training v30-b02 WARMSTART**, 12 Epochen, 4.894.809 Samples, 888/414 | **5.573,2 s = 1,55 h** (GEBREMST) | `manifest_train_v30-b02_20260919_082507.json`; `cpu_s` 20.901,0, 6 Threads, cuda, fast-loader, Datenaufbau 98,9 s; lief neben der b01-Arena |
| Tor 1 `v30-b01` Seed 20261300, 200 Paare @400 | **5.719,1 s = 95 min** | 14,298 s je Partie, 10 Threads, `cpu_s` 24.826,5; exklusiv |
| Tor 1 `v30-b01` Seed 20261301 | **7.467,6 s = 124 min** (GEBREMST) | 18,669 s je Partie, 10 Threads, `cpu_s` 29.895,2; b02-Training auf der GPU daneben, also +30,6 Prozent gegen denselben Aufbau exklusiv |
| Tor 1 `v30-b02` Seed 20261300 | **6.940,2 s = 116 min** (GEBREMST) | 17,35 s je Partie, 10 Threads, `cpu_s` 28.800,4 |
| Tor 1 `v30-b02` Seed 20261301, SPRT-Stopp nach 170 Paaren | **4.808,3 s = 80 min** | 14,142 s je Partie, 10 Threads, `cpu_s` 20.964,3; exklusiv, 340 statt 400 Partien |
| Anker-Kante `v30-b02` gegen `hv1_anchor_seg2`, **n = 50** | **429,5 s** | 8.290 Schritte, 0,0518 s je Schritt; neue Groesse der Promotionsliste seit 2026-09-19 (vorher n = 150 mit 1.246-1.281 s) |
| Champion-2-Kante `v30-b02` gegen `v28-b02`, n = 150 | **2.489,1 s = 41,5 min** | 24.667 Schritte, 0,1009 s je Schritt; Wiederholungslauf nach vier Worker-Abstuerzen durch `cargo`-Nebenlast |
| Spaltensonde (Tor 2b) je Seed | 81-103 s | auf der verzerrten Teilmenge, siehe Generationsbericht |
| Netz-Gesundheit komplett (Spaltennormen, tote Einheiten, offline, Platt fuer drei Modelle) | rund 30 min | |
| Aufraeumen Gruppe A samt Toren | 40 min | `--no-run` 55,9 s, 702 Lib-Tests, Wheel, Fixture, Anker-Drift, 141 Werkzeug-Tests |

**Planungsgroesse fuer Tor 1 unter 888/414:** rund 95 min je Seed exklusiv (14,3 s je Partie),
rund 116-124 min gebremst. Die alte ANNAHME "105-110 min aus dem Kostentor +35 Prozent" liegt
dazwischen und ist damit ersetzt.

**Zwei Luecken, benannt statt stillschweigend:** die beiden Referee-Kanten (Anker, Champion-2)
tragen KEINEN `laufzeit`-Block mit `wanduhr_s`/`cpu_s`/`threads`/`s_je_partie`, sondern nur
`elapsed_s`/`total_steps`/`s_per_step`. Ohne `threads` sind sie streng genommen nicht
vergleichbar (CLAUDE.md, "Laufzeiten messen, nicht schaetzen"). Und fuer die Promotion nach
Checkliste gibt es in dieser Generation keine Gesamtdauer im Baum; die 38 min stammen aus v29.

## Generation v31, gemessen ab 2026-09-19 (Erzeugung)

Generator `v30-b02` (888/414, Vertragshash `6ef829e564c58bd5`), je 4.000 Partien @100, threads 11,
Spec `models/v30_generation.spec.json`, `MOSAIC_STACK_DRAW_RESEARCH=1`, **neu: Rueckgabe-Streuung
`--return-order-random-p 0.81`** als CLI-Flag. Der Cache-Waechter lief ab 22:35 daneben, also NICHT
waehrend der ersten zwei Stunden der Sockel-Klasse.

| Aufbau | Dauer | Bemerkung |
| --- | --- | --- |
| **Erzeugung Traeger** (policy, Seed 20260934) | **16.944,3 s = 4h42** | 4,236 s je Partie, n = 4.000 Partien, 790.914 Zuege, 400 Dateien |
| **Erzeugung Schwarm temperiert** (value-tempc, Seed 20260935) | **18.399,2 s = 5h07** | 4,600 s je Partie, n = 4.000 Partien, 792.163 Zuege, 400 Dateien |
| **Erzeugung Schwarm Ausflug** (value-excursion, Seed 20260936) | **17.434,6 s = 4h50** | 4,353 s je Identitaet, n = 4.005 Identitaeten, 699.406 Zuege, 401 Dateien |
| **zusammen** | **52.778,1 s = 14,66 h** | 2026-09-19 20:23:47 bis 2026-09-20 11:04. Gegen v30 (49.911,7 s = 13,86 h) **+5,7 Prozent** |

**Der Vorzeichenwechsel zwischen den Klassen ist NICHT erklaert und ausdruecklich offen.** Je Zug
gerechnet (die belastbarere Groesse, weil sie die Partielaenge herausrechnet):

| Klasse | ms je Zug v30 | ms je Zug v31 | Differenz | Zuege je Partie |
| --- | --- | --- | --- | --- |
| Sockel | 24,00 | **21,42** | **-10,7 %** | 197,7 gegen 197,7 |
| Schwarm temperiert | 20,42 | **23,23** | **+13,7 %** | 198,1 gegen 198,0 |
| Schwarm Ausflug | 21,06 | **24,93** | **+18,4 %** | 174,7 gegen 174,6 |

Die Partielaenge ist auf ein Zehntel Zug gleich, der Unterschied sitzt also in den Kosten eines
einzelnen Zuges. **Zwei Erklaerungen sind geprueft und ausgeschlossen:** der Cache-Waechter nicht,
weil die SCHNELLERE Klasse mit seiner geschaeftigsten Phase ueberlappte (er startete 22:35 mitten
in der Sockel-Klasse, mit 190 Dateien Rueckstand); `policy_mass_cutoff` nicht, weil er bei aktiver
Gumbel-Suche ueberall ausgesetzt ist (`net_mcts.rs:3552`, `skip_cutoff = parent.is_none() ||
USE_GUMBEL_SEARCH`). Was es entscheiden wuerde, ist die Zahl der je Entscheidung expandierten
Knoten; die steht in den Records und kostet nur eine Sonde, keine Partie.

**Planungsgroesse fuer eine Erzeugung unter 888/414 mit den acht Suchknoten:** rund 14 bis 15 h
fuer 3 x 4.000 Partien @100 bei threads 11.

## Generation v32, gemessen am 2026-09-23 (Kette nach der Erzeugung)

`tools/night_v32_chain.sh`, exklusiv, Exit 0. Wanduhr **07:27:56 bis 13:02:02 = 5 h 34 min**.
Maschine: dieselbe wie v31 (10 Threads in den Arenen, 6 Worker im Cache-Bau, CUDA im Training).

| Schritt | Dauer | Anmerkung |
| --- | --- | --- |
| Tor 0, zwei Schwarm-Klassen (`corpus_sanity_check`) | 8 min 49 s | 07:28:07 - 07:36:56, je Klasse rund 4,5 min |
| Traegermanifest, G-2-Auswahl, Fensterliste | < 1 s | 2.947 Dateien, reine Dateiarbeit |
| **Blockbau 1.201 neue Dateien**, 6 Worker | **662,6 s = 11 min** | 2.947 Dateien abgedeckt, 2.404 lagen schon. Gegen v31 (4 s) NICHT vergleichbar: dort hatte ein Cache-Waechter waehrend der Erzeugung vorgebaut, hier lief keiner |
| Split + **Monolith-Merge** 2.800 Bloecke | **611 s = 10 min** | 1,42 GB, Schluessel `1587a92e5739`, Stempel geprueft. v31 auf derselben Blockzahl: ebenfalls 611 s |
| **Training `v32-b01`** warm, 12 Epochen, `--fast-loader`, Monolith per `--cache-file` | **3.784 s = 63 min** | 07:58:16 - 09:01:20, 5.330.401 Zustaende. v31 warm auf 5.211.996 Zustaenden: 58 min. **Kein sauberer Vergleich** -- andere Nebenlastlage, nicht gegeneinander kontrolliert |
| **Tor 1, Seed 20261500** (200 Paare @400, 10 Threads, `--log-games`) | **7.188 s = 2 h 00** | 09:01:21 - 11:01:09; rund 180 s je Block zu 5 Paaren, 18,0 s je Partie |
| Tor 2b + Plattenpunkte je Seed | < 30 s | liest den Endzustand aus dem Artefakt, kein Replay |
| **Tor 1, Seed 20261501** | **rund 2 h 00** | 11:01:09 - 13:02:02 einschliesslich der Sonden |

**Planungsgroesse fuer eine Kette nach der Erzeugung** (Fenster steht nicht vorgebaut,
2.947 Dateien, ein Arm warm, Tor 1 mit zwei Seeds a 200 Paaren): **rund 5,5 h**. Davon sind
4 h reines Tor 1 -- wer nur das Fenster und den Arm braucht, ist nach **1,5 h** durch.

**Der Posten, an dem man spart, wenn man will:** laesst man waehrend der Erzeugung einen
Cache-Waechter mitlaufen, faellt der Blockbau von 11 min auf Sekunden (v31-Beleg, Z.345).
Der Waechter kostet dafuer waehrend der Erzeugung Kerne -- bei v32 lief keiner, und die
Erzeugung war ohnehin durch Nebenlast verunreinigt.

## Huellen-Sonde (`PREREG_geometric_envelope.md` par.14), gemessen am 2026-09-23, exklusiv

`tools/hull_probe_par14.sh`: dasselbe Netz beidseits, nur die Spec getauscht
(`envelope_search_c` 1,0 gegen 0,0), 400 Sims, 10 Threads, zwei Seeds a 200 Paaren,
`--log-games`. **13:15:57 bis 17:09:22 = 3 h 53 min**, Exit 0.

| Abschnitt | Dauer | je Block (5 Paare) |
| --- | --- | --- |
| Seed 20261280 | 7.172 s = 1 h 59,5 | rund 179 s |
| Seed 20261281 | 6.830 s = 1 h 53,8 | rund 171 s |

**Die Vorab-Schaetzung war gut:** par.14 rechnete mit rund 3,5 h aus dem Praezedenzlauf
`tiebreak_on_vs_off` (15,46 s je Partie), gemessen wurden 3 h 53 = **17,5 s je Partie**, also
13 Prozent teurer. Beide Arme laufen mit Netzsuche; der huellenfreie Arm ist nicht billiger,
der Term kostet praktisch nichts (er ist ein `tanh` auf dem fertigen Blattwert).

**Planungsgroesse fuer eine Spec-A/B-Sonde am Champion** (dasselbe Netz, ein Feld Unterschied,
zwei Seeds a 200 Paaren @400, 10 Threads): **rund 4 h**. Ein Seed allein: 2 h.

## Promotion v32-b01 und GUI-Tor, gemessen am 2026-09-25, exklusiv

Alle Zahlen aus dem `laufzeit`-Block bzw. `elapsed_s` des jeweiligen Artefakts, ausser wo die
Quelle genannt ist.

| Lauf | Umfang | Threads/Worker | Wanduhr | Quelle |
| --- | --- | --- | --- | --- |
| Anker-Kante (frozen_referee_match) | 50 Partien, Worker @150 | 6 Worker | **418,6 s** | `elapsed_s` |
| Champion-2-Kante (frozen_referee_match) | 150 Partien @400 | 6 Worker | **2.377,5 s** (15,85 s je Partie) | `laufzeit` |
| R4-Kalibrierung | 72 Zustaende x 16 Refills @400 | 1 | **2.756,1 s** (38,3 s je Zustand) | `laufzeit` |
| R4b-Zonensonde | 72 Zustaende | 1 | **42,5 s** | `laufzeit` |
| R5-Kalibrierung | 139 Paare | 1 | **877,7 s** (6,31 s je Paar) | `laufzeit` |
| sigma/Prior (gumbel_scale_calibration) | 300 Zustaende @400 | 1 | **707,5 s** | Harness-Zeitstempel, von Hand nachgetragen |
| Golden Probe des Artefakts | 40 Partien, 10 Sonden @400 | 1 | **1.109 s** | Konsolenausgabe |
| `cargo test --release --no-run` nach Engine-Aenderung | Lib, examples, benches | alle | **53 s** | Konsolenausgabe |
| Lib-Tests `cargo test --release` | 693 Tests | alle | **81 s** | Konsolenausgabe |
| pre-push-Haken, voller Zweig | 693 Tests | alle | **94 s** (Budget laut Kopf < 90 s) | Konsolenausgabe |

**Planungsgroesse Promotion komplett** (die drei Kanten ausser Tor 1, alle Pflicht-Diagnostiken
samt R4/R4b/R5, Einfrieren): rund **2,3 h** reine Rechenzeit (8.289 s), sequenziell. Den groessten Posten
tragen R4 (46 min) und die Champion-2-Kante (40 min).


## Generation v33, Erzeugung und Pflichtpruefungen, gemessen am 2026-09-25/26, exklusiv

| Lauf | Umfang | Threads | Wanduhr | Quelle |
| --- | --- | --- | --- | --- |
| Erzeugung Sockel `v32-b01-policy` | 4.000 Partien | 11 | **16.577,0 s** (4,14 s je Partie) | Manifest `laufzeit` |
| Erzeugung Schwarm a `value-tempc-nohull` | 4.000 Partien | 11 | **16.436,1 s** (4,11 s) | Manifest |
| Erzeugung Schwarm b `value-excursion` | 4.000 Partien | 11 | **13.753,9 s** (3,43 s; v32: 4,36 s, Ursache ungeklaert) | Manifest |
| Wiedervorlage `count_new_nodes_in_corpus.py` | je 10 Dateien | 1 | **7-10 s** je Klasse | Konsolenausgabe |
| Tor 2a `corpus_sanity_check.py` | 400 Dateien, 4.000 Partien | 1 | **278,7 s** | Konsolenausgabe |
| Vielfaltssonde, zwei Arme | je 4.000 Partien | 1 | **4.482,8 s** (!) | Artefakt; teurer als erwartet, vor dem naechsten Einsatz `--n` verkleinern |
| Bewerter-Vortests Stufe 1 | 60 Dateien, 86.190 Zustaende | 11 | **495,2 s** (Extraktion 330,6 s) | Artefakt `laufzeit` |

## Generationswechsel v33 -> v34, gemessen am 2026-10-01, exklusiv (Wheel 1.1.0, 1a9e4bac...)

| Lauf | Umfang | Threads | Wanduhr | Quelle |
| --- | --- | --- | --- | --- |
| Anker-Drift / -Konservierung `hv1_anchor_seg2` | je 1.763 Schritte | 11 | **23,0 s** / unter 30 s | Artefakt `laufzeit` / Konsole |
| R5-Kalibriersonde (`cargo test` aus dem Cache) | 117 Runde-5-Entscheidungen, 3 Arme | 1 | **24,3 s** | Testausgabe, `PREREG_r5_net_vs_solver.md` par.6b |
| Smoke v34-Rezept | je 20 Partien | 11 | **50,9 / 52,2 / 37,9 s** (policy / wegc / Ausflug) | Manifest `laufzeit` |
| Kostentor Erzeugung, Sockel, E1 an | je 100 Partien | 11 | **244,6 s** (Loeser R5, 2,446 s je Partie) / **272,7 s** (Netz R5, 2,727 s) | Manifest, `PREREG_v34_window.md` par.8a |
| Offline-Pruefung v33-Kontrolle (zwei Koepfe) | 60 Dateien, 67.302 Zustaende | 11 | **164,1 s** (cpu 1.200,3 s) | Artefakt `laufzeit` |
| Golden Probe Generator-Artefakt @400 | 40 Partien, 10 Sonden | 1 | **1.311 s** | Konsole |
| Referee-Selbsttest Artefakt | Handshake, 10 Sonden, 2 Partien | 1 | rund 1 min (nicht gemessen) | Konsole |
| restic daily plus check | 6.830 Dateien, 5,4 GiB | -- | **9 s**; `verify_backup.ps1` 27 s | Konsole |

Planungszahl v34-Erzeugung (HERLEITUNG aus v33 12,99 h, E1 -39,4 %, R5-Netz +11,5 %): rund 8,8 h.

## v34-Erzeugung und Abnahmen, gemessen am 2026-10-01, exklusiv

| Lauf | Umfang | Threads | Wanduhr | Quelle |
| --- | --- | --- | --- | --- |
| Erzeugung Sockel `v33-b01-policy` (E1 an, R5 per Netz) | 4.000 Partien | 11 | **9.472,7 s** (2,37 s je Partie) | Manifest `laufzeit` |
| Erzeugung `v33-b01-value-wegc` | 4.000 Partien | 11 | **9.474,3 s** (2,37 s) | Manifest |
| Erzeugung `v33-b01-value-excursion` (KL-Abzweig) | 4.000 Partien | 11 | **7.335,7 s** (1,83 s) | Manifest |
| Erzeugung gesamt | 12.000 Partien | 11 | **7,30 h** (v33: 12,99 h) | Summe |
| Tor 0 / Tor 2a `corpus_sanity_check.py` | je 400 Dateien | 1 | 282,4 / 280,1 / 232,1 s | Artefakt `laufzeit` |
| Spiegelknopf-Abnahme | 1.200 Dateien | 1 | **698,0 s** | Artefakt `laufzeit` |
| KL-Abnahme Ausflug | 2.000 + 67.094 Records | 11 | **382,5 s** (cpu 860 s) | Artefakt `laufzeit` |

## v35-Fenster, Training und Tor 1, gemessen am 2026-10-04 (`tools/night_v35_chain.sh`)

| Lauf | Umfang | Threads | Wanduhr | Quelle |
| --- | --- | --- | --- | --- |
| Erzeugung Sockel `v34-b01-policy` (@400, Modus 2) | 1.000 Partien | 11 | **6.207,6 s** (6,21 s je Partie) | Manifest `laufzeit` (PREREG_v35_window par.10a) |
| Erzeugung `v34-b01-policy-s100` (@100, Modus 2) | 1.000 Partien | 11 | **3.177,6 s** (3,18 s) | Manifest |
| Erzeugung `v34-b01-policy-dice-v2-r1` (W-v2, Platzsuche 600) | 2.000 Partien | 11 | **6.415,0 s** (3,21 s) | Manifest |
| Erzeugung Schwarm `value-deviate` / `value-excursion` (R5 @400) | je 4.000 Partien | 11 | **10.027,9 s** (2,51 s) / **6.887,9 s** (1,72 s) | Manifest (par.9) |
| Cache-Bloecke neu (`build_cache_incremental.py`, 2D/nortv, Wertmaske) | 1.200 Dateien | 6 Worker | **953,5 s** (0,79 s je Datei) | Kettenausgabe |
| Split plus Monolith-Merge aus liegenden Bloecken | 1.080 Dateien, 2.025.784 Zustaende | 6 | **165 s** (Merge 154 s) | Kettenausgabe |
| **Training v35-b01**, Warmstart, 12 Epochen, fast-loader, cuda | 2.025.784 Samples | 6 | **2.198,0 s** = 37 min (cpu 9.871 s, Datenaufbau 17 s) | `manifest_train_v35-b01_20261004_200022.json` |
| Tor 1 gepaartes Gating @400, 200 Paare, `--log-games`, GEBREMST (Nutzer-Spiel mit rund 17 % Last daneben) | 400 Partien | 10 | **9.509,9 s** (23,8 s je Partie; exklusiv 13,6 s, Z. 174) | Artefakt `laufzeit` |
| Offline-Auswertung 3 Checkpoints auf Val-Satz (`checkpoint_val_eval.py`, cuda) | 3 x 224.893 Zustaende, 120 Dateien | 6 | **83,5 s** | Artefakt `laufzeit` |
| Gewichts-Gesundheit (`checkpoint_weight_health.py`) | 3 Checkpoints | 1 | **2,9 s** | Artefakt `laufzeit` |
| Erzeugung `v34-b01-policy-s400` (@400, Modus 2) fuer v35-b02, MIT Cache-Waechter (3 Worker) daneben, 2026-10-05 | 1.000 Partien, 198.662 Zuege | 11 | **6.921,1 s** (6,92 s je Partie; ohne Waechter 6,21 s, Zeile oben) | Manifest `laufzeit` (`manifest_v34-b01-policy-s400_20261005_002123.json`) |
| Erzeugung `v34-b01-policy-dice-v2-r1-s400` (W-v2, @400, Modus 2) fuer v35-b02, Waechter daneben | 2.000 Partien, 396.050 Zuege | 11 | **13.828,8 s** (6,91 s je Partie; W-v2 mit Platzsuche 600 war 3,21 s) | Manifest `laufzeit` (`..._021649.json`) |
| Erzeugung `v34-b01-value-deviate-s400` (Schwarm Weg C, value-only, @400, Modus 2) fuer v35-b02, Waechter daneben | 4.000 Partien, 795.640 Zuege | 11 | **26.550,2 s** = 7,4 h (6,64 s je Partie; R5@400-Form war 2,51 s) | Manifest `laufzeit` (`..._060724.json`) |
| Erzeugung `v34-b01-value-excursion-s400` (Schwarm Ausflug, value-only, @400, Modus 2) fuer v35-b02, Waechter daneben | 4.000 Partien, 673.860 Zuege | 11 | **20.804,7 s** = 5,8 h (5,20 s je Partie; R5@400-Form war 1,72 s) | Manifest `laufzeit` (`..._133000.json`) |
| **Erzeugung v35-b02 gesamt** (vier Klassen @400, Modus 2, 11.000 Partien, Cache-Waechter 3 Worker daneben) | 11.000 Partien, 2.064.212 Zuege | 11 | **68.104,8 s** = 18,9 h (Kette 00:21 bis 19:16:48; par.12-Spanne 14-25 h haelt) | Summe der vier Manifeste |
| **Training v35-b02**, Warmstart, 12 Epochen, fast-loader, cuda, exklusiv | 2.037.090 Samples | 6 | **1.676,8 s** = 28 min (cpu 7.851 s, Datenaufbau 15,9 s) | `manifest_train_v35-b02_20261005_195355.json` |
| Tor 1 gepaartes Gating @400 fuer v35-b02, 3 Seeds (200 + 200 + 125 Paare, dritter mit SPRT-Stopp), `--log-games` | 1.050 Partien | 10 | **18.629 s** = 5,2 h (17,5 bis 18,0 s je Partie; Nebenlast ungeprueft) | Artefakte `laufzeit` |
| Offline-Vergleich 3 Checkpoints auf dem b02-Val-Satz (`checkpoint_val_eval.py`, cuda) | 3 x 225.789 Zustaende, 120 Dateien | 6 | **32,6 s** | Artefakt `laufzeit` |
| Entity g2 Train/Val-Brier-Test (`entity_g2_train_val_brier.ps1` (geloescht 2026-12-11, Git-Historie), 20 Aufrufe `checkpoint_val_eval.py`, cuda, exklusiv) | 80 Checkpoints x 2 Mengen zu je 40 Dateien (rund 82.500 Zustaende) | 6 | **833 s** Kette (0,128 s je Datei x Checkpoint; einmaliger Cache-Bau 40 Dateien 172,8 s) | `train_val_brier_readout.json` `laufzeit` |
| **Kette `night_v35_b02_chain.sh` gesamt** (Smokes, Erzeugung, Abnahmen, Fenster, Training, Tor 1 drei Seeds) | | | **25,2 h** (00:21 bis 01:32:32) | Kettenausgabe |
| Netzarm auf liegendem Fenster mit neuem Cache-Schluessel (Bloecke 1.200 Dateien + Merge + Training 12 Epochen + Tor 1 ein Seed) | 1 Arm | 6 / cuda / 10 | **rund 2,5 h** (Bloecke+Merge rund 20 min, Training 1.675-1.691 s, Seed 7.100-7.300 s) | Arm-Kette b03/b05/b06, Kettenausgabe |
| Netzarm ohne Blockbau (b02-Monolith, Training + Tor 1 ein Seed) | 1 Arm | cuda / 10 | **rund 2,3 h** (Training 1.358 s, Seed 7.095 s) | Arm b07 |
| EMA-Training (`--weight-average ema`, Zusatz-Validierung je Epoche, BN-Neuschaetzung 7.957 Batches) | 12 Epochen | cuda | **1.461,0 s** gegen 1.357,9 s ohne (+7,6 %) | Manifeste b08 / b07 |
| **Arm-Kette `night_v35_arms_chain.sh` gesamt** (b03, b05, b06, b04 mit drei Seeds, b07, b08) | 6 Arme, 13 Gating-Seeds | | **24,9 h** (06:45 bis 07:38) | Kettenausgabe |
| Arm v35-b10 (Schwarm als Policy-Traeger: Traeger-Manifest 1.200, Merge neuer Schluessel, Training 12 Epochen, Tor 1 zwei Seeds mit SPRT-Stopp nach 150 bzw. 195 Paaren) | 2.037.090 Samples; 300 + 390 Partien | 6 / cuda / 10 | Training **1.714,1 s**; Gating **5.202,1 s** (17,34 s je Partie) und **6.878,4 s** (17,64 s je Partie) | `manifest_train_v35-b10_20261007_073340.json`, Artefakte `laufzeit` |
| Erzeugung `v34-b01-policy-s400-vol` fuer v35-b09 (@400, Modus 2, OHNE Waechter), Hauptlauf vom Neustart gekillt | 3.890 Partien (389 Dateien) | 11 | **rund 21.968 s** = 6,1 h, 5,65 s je Partie (HERLEITUNG aus Dateistempeln 11:26:33 bis 17:32:41; Manifest ohne `laufzeit`) | Dateistempel `selfplay_v34-b01-policy-s400-vol_20261007_*.pkl` |
| Erzeugungs-Rest derselben Klasse per Chunk-Seed (`--games 110 --seed 20263889`), exklusiv | 110 Partien, 21.874 Zuege | 11 | **1.016,6 s** (9,24 s je Partie; kleiner Lauf, Grund fuer den Aufschlag gegen 5,65 s ungeprueft) | Manifest `laufzeit` (`manifest_v34-b01-policy-s400-vol_20261007_233354.json`) |
| Arm v35-b09 ohne Erzeugung (RESUME-Kette: Bloecke 400 neue, Merge 1.480 Bloecke, Training 12 Epochen auf 2,83 M Samples, Offline, Tor 1 zwei Seeds) | 660 Partien Tor 1 | 6 / cuda / 10 | Bloecke **295 s**, Merge **418 s**, Training **2.355,4 s** (GEBREMST, claude_play daneben; b02 1.676,8 s auf 2,04 M), Offline 27,4 s, Gating **5.301,2 s** (130 Paare SPRT, 20,4 s je Partie, GEBREMST) + **7.238,3 s** (200 Paare, 18,1 s je Partie, exklusiv); Arm **15.658 s = 4,35 h** | Kettenausgabe 2026-10-08, Manifest, Artefakte `laufzeit` |
| Gepaartes Gating @400 mit Zwischenstand je Block (`partial.json` mit vollen Records, rund 275 KB je 5 Paare) | 40 Bloecke | 10 | Blockzeiten 172,8 bis 239,1 s, kein messbarer Aufschlag gegen Laeufe ohne Zwischenstand (17,3 bis 18,1 s je Partie exklusiv) | Kettenausgabe Seed 20261601 |
| Eichung Konfidenz-Skala b15 (`tools/probes/traj_conf_scale_calibration.py`, liest alle Records des b02-Fensters, keine Netzbewertung) | 1.200 Dateien, 2.262.879 Records | 1 | **787,7 s** (0,66 s je Datei) | Artefakt `traj_conf_scale_calibration_v35_b02.json` `laufzeit` |
| Trajektorien-Variante auf dem b02-Fenster mit Schnellblick (Bloecke 1.200 + Merge, Training 12 Epochen, Vorfilter, 2 x 50 Paare @400 gegen b02 mit `--fixed-length`) | 1 Arm, 200 Partien | 6 / cuda / 10 | **rund 1,72 bis 1,76 h** (Bloecke 753-812 s, Merge 135-144 s, Training 1.672-1.693 s, Vorfilter 23 s, Schnellblick je Seed 1.762-1.816 s = 17,6 bis 18,2 s je Partie) | Kette `night_v35_b11_b15_chain.sh` 2026-10-08, Kettenausgabe |
| Variante ohne Blockbau (liegender Monolith, nur Training + Vorfilter + Schnellblick) | 1 Arm | cuda / 10 | **rund 1,4 h** (Training 1.389 s) | Arm b14b |
| **Kette `night_v35_b11_b15_chain.sh` gesamt** (b11, b12, b13, b14a, b14b, b15; 6 Trainings, 10 Schnellblick-Seeds) | 2.000 Partien | | **10,1 h** (04:57:33 bis 15:01:3x) | Kettenausgabe |
| Tiling-Ueberraschungs-Sonde (`tools/probes/tiling_surprise_probe.py`, 120 Val-Dateien, 3 Netze torch cuda, Datei-Bootstrap 1.000) | 4.551 Paare, 54.612 Netzbewertungen | 6 / cuda | **95,0 s** (0,79 s je Datei, 1,7 ms je Netzbewertung) | Artefakt `laufzeit` |
| Tree-Reuse-Kompilat: `cargo test --release --no-run` (warm) / `cargo test --release` / `maturin build --release` / Anker-Drift | 861 Tests | | **60 s / 325 s / 36,6 s / 25 s** | Hintergrundausgaben 2026-10-08 |
| Tree-Reuse-Smoke (`paired_gating.py --fixed-length`, 5 Paare @400, Reuse nur Seite A) | 10 Partien | 10 | **204,6 s** = 20,5 s je Partie (Nebenlast: Agent-Unit-Tests; Aufschlag der Reuse-Seite ungeprueft) | Artefakt `smoke_tree_reuse_v35-b17_vs_v34-b01_s20261690.json` |
| Tree-Reuse-Arena b17 gegen v34-b01 (`tools/tree_reuse_arena_chain.sh`, 3 x 200 Paare @400 mit Stufenregel, `--resume`, Kennzahlen je Seed) | 1.200 Partien | 10 | **24.480 s = 6,8 h**; je Seed 7.480 / 7.333 / 9.657 s = 18,7 / 18,3 / 24,1 s je Partie (Seed 3 Aufschlag ungeklaert) | Artefakte `laufzeit`, Kettenausgabe 2026-10-08 |
| Arm v35-b08b (b02-Monolith, Training EMA mit Auswahl, Vorab-Test, Schnellblick 2 x 50 Paare) | 200 Partien | cuda / 10 | Training **1.387,4 s**, Vorab-Test 32 s, Schnellblick 1.726 + 1.718 s; Arm **1,4 h** | `night_v35_b08b_chain.sh` 2026-10-08/09 |
| Volle Breite b15 gegen b02 (`night_v35_b15_full_chain.sh`, 2 Seeds, SPRT-Stopp H0 nach 165 Paaren + Deckel 200) | 730 Partien | 10 | **12.570 s = 3,5 h** (17,8 / 16,7 s je Partie) | Artefakte `laufzeit` 2026-10-09 |
| Arm v35-b16 ohne Erzeugung und ohne Blockbau (Manifest 1.600 Traeger, Merge 1.480 Bloecke, Training 12 Epochen auf 2,83 M Samples, Offline 2 x, Tor 1 zwei Seeds mit SPRT-Stopp 105/120 Paare) | 450 Partien | 6 / cuda / 10 | Merge **325 s**, Training **2.086,8 s**, Offline 48 s, Gating **3.725 + 4.375 s** (17,7 / 18,2 s je Partie); Arm **10.700 s = 3,0 h** | `night_v35_b16_chain.sh` 2026-10-09, Manifest, Artefakte `laufzeit` |
| Schnellblick b18 (b16 + Tree-Reuse-Spec) gegen b16, 2 x 50 Paare `--fixed-length` | 200 Partien | 10 | **3.319 s** (16,7 / 16,5 s je Partie; Reuse auf einer Seite ohne messbaren Aufschlag) | `quicklook_b18_chain.sh` 2026-10-09 |
| Arm v35-b19 (b16-Fenster, Trajektorie k = 1: Bloecke 400 Dateien, Merge, Training 12 Epochen 2,83 M Samples, Vorfilter, Schnellblick 2 x 50 Paare gegen b16) | 200 Partien | 6 / cuda / 10 | Bloecke **269 s**, Merge **359 s**, Training **2.042,8 s**, Vorfilter 25 s, Schnellblick 1.998 + 2.472 s **GEBREMST** (20,0 / 24,7 s je Partie; Spielprozess des Nutzers ab 09:52, rund 2,3 Kerne); Arm **1,99 h** | `night_v35_b19_chain.sh` 2026-10-09, Manifest, Artefakte `laufzeit` |
| Promotion v35-b16 (Replikation 200 Paare SPRT 1e-12, Anker n=50, Champion-2 n=150, R4/R4b/R5/Platt x2/sigma, Golden Probe 40 Partien, venv, Selbsttest) | 400 + 50 + 150 + 2 Partien | 10 / 6 / 1 | Replikation **7.397 s** (18,5 s je Partie, Bloecke 1-9 gebremst), Anker **442 s**, Champion-2 **2.375 s**, R4 rund 45 min, R5 895 s, sigma 719 s, Golden Probe **1.191 s**, Selbsttest 91 s; Kette **4 h 27 min** | `v35_promotion_chain.sh` 2026-10-09, Artefakte `laufzeit` |
| Release-Build `tools/build_release.py` (PyInstaller onedir, README-Kopie, Zip 43,1 MB) | 127 Eintraege | 1 | **rund 40 s** (Analyse und Bau 28,6 s laut PyInstaller-Log, Zip danach) | Tab c18, 2026-10-09 19:08; Zip nicht gesichert |
| Potential-Gewichtssonde `tools/probes/potential_weight_fit.py` (u4374 Selbstspiel ohne Suche, 7 Potential-Aufrufe je Schritt, Regression je Runde, 2.000 Bootstrap-Ziehungen) | 400 Partien, 75.127 Entscheide | 2 / cuda | **94,2 s** (0,24 s je Partie), neben PPO-Training | Artefakt `laufzeit`, 2026-11-28 |
| Arena A1 gegen ohne A1, Tag t5 (`entity_g2_towers_a1_arena.ps1 (geloescht 2026-12-11, Git-Historie) -NoBlocksSide A`, 200 Paare @400 je Seed, nativ, `sequential`) | 2 x 400 Partien | 14 | **5.292,1 s / 4.729,3 s** (13,23 / 11,82 s je Partie; GEBREMST, GPU-Training g2-b44 daneben; t3 allein 4.088,8 s) | Artefakte `towers_a1_t5_s{1,2}_*` `laufzeit`, 2026-12-07 |
| Zugabweichung K8a an t5 (`value_tower_move_divergence.py`, 500 Stellungen je Seed) | 2 x 500 Stellungen | 6 Prozesse | **853,8 s / 678,7 s** (GEBREMST: GPU-Training, zeitweise `cargo test`) | `value_move_divergence_t5_s{1,2}.json` `laufzeit` |
| Arena t6 auf der ZWEITMASCHINE (`entity_g2_towers_a1_arena.ps1` (geloescht 2026-12-11, Git-Historie), 200 Paare @400 je Seed, nativ, `sequential`) | 2 x 400 Partien | 14 | **3.177,8 s / 3.215,8 s** (7,94 / 8,04 s je Partie; andere CPU, nicht mit der Hauptmaschine vergleichbar; Gleichheitspruefung dort 6,30 s je Partie gegen 10,22 hier) | Artefakte `towers_a1_t6_s{1,2}_*` und `arena_load_bytecheck_second_machine.json` `laufzeit`, 2026-12-07 |
| Arena t7 und K8a auf der ZWEITMASCHINE (g2-b28sN gegen g2-b68sN, 200 Paare @400 je Seed, nativ, `sequential`; K8a 500 Stellungen je Seed), exklusiv laut Bericht | 2 x 400 Partien; 2 x 500 Stellungen | 14 | Arena **3.174,5 s / 3.270,0 s** (7,94 / 8,17 s je Partie); K8a **731,9 s / 711,8 s** (hier 952 bis 1.056 s, gebremst); A1-Sonde 522,2 / 504,4 s mit 16 Threads (Angabe des Berichts) |
| Wert-Tausch-Arena in der Bauform von w8 Seed 1 (Tuerme-Netz nativ, @400, `sequential`), EXKLUSIV (GPU 2 %), ein Block nach dem anderen gegen zwei Bloecke gleichzeitig (`--parallel-blocks`, nur im Worktree) | je 20 Paare = 40 Partien (4 Bloecke) | 14 | K 1 **18,98 s je Partie** (759,1 s Wanduhr, 3.540,9 s CPU; ungestoerte Bloecke 181 s); K 2 **25,53 s je Partie** (1.021,0 s Wanduhr, 9.174,0 s CPU). Planung w8: rund 19 s je Partie | `parallel_blocks_exclusive_w8form_k{1,2}.json` `laufzeit`, 2026-12-08 |
| g3 Plan T, eine Zelle je Seed (`tools/chains/entity_g3_plan_t.ps1`: Rumpf 4 Epochen auf 4.815.865 Zeilen, A1, Stufe 1, Stufe 2, Export, Paritaet), HAUPTMASCHINE neben der g3-Erzeugung (CPU voll) | g3-b01s1 | 6 (Lader) | Kette **9.805 s** (davon Cache fuegen 1.371 s), Rumpf **4.564,7 s** (17,7 min je Epoche); GEBREMST durch die Erzeugung | Manifest `manifest_train_g3-b01s1_p_*` `laufzeit`, Status-Datei, 2026-12-12 |
| dasselbe auf der ZWEITMASCHINE, ohne Erzeugung daneben, Cache fertig (`-NoMerge`) | g3-b03s1 / s2 | 16 (Lader) | Kette **3.257,6 s / 3.021 s**, Rumpf **1.700,0 s / 1.483,2 s** (rund 6 min je Epoche); Hauptmaschine exklusiv ungemessen | Manifeste `manifest_train_g3-b03sN_p_*` `laufzeit`, 2026-12-12 |
| g3 Plan T, 52k-Zelle (9.820.780 Zeilen je Epoche), HAUPTMASCHINE neben Plan S (eine CPU-Arena, 14 Threads) | g3-b02s1 / s2 | 6 (Lader) | Kette **13.958,5 s / 10.608,6 s** (s1 inkl. Cache-Bau, s2 `-NoMerge`), Rumpf **4.693,6 s / 4.857,5 s** (rund 20 min je Epoche); GEBREMST durch Plan S | Manifeste `manifest_train_g3-b02sN_p_*` `laufzeit`, Status-Dateien, 2026-12-13 |
| dasselbe 26k mit Chip-Gedaechtnis auf der ZWEITMASCHINE, ohne Nebenlast | g3-b05s1 / s2, g3-b07s1 / s2 | 16 (Lader) | Rumpf **1.633,7 / 1.413,5 s** (b05) und **2.313,7 / 2.309,6 s** (b07, mu 0,3) | Manifeste `manifest_train_g3-b0{5,7}sN_p_*` `laufzeit`, 2026-12-13 |
| g3 Plan T, 52k-Zelle mit mu 0,3, HAUPTMASCHINE, GPU-Training allein (CPU laut Uebergabe frei, `-NoMerge`) | g3-b04s1 / s2 | 6 (Lader) | Kette **6.987,8 s / 6.924,6 s**, Rumpf **3.446,4 s / 3.380,8 s** (rund 14 min je Epoche; b02 neben Plan S: rund 20 min) | Manifeste `manifest_train_g3-b04sN_p_*` `laufzeit`, Status-Dateien, 2026-12-13 |
| g3 Plan T, 52k-Zellen mit Chip-Gedaechtnis, ZWEITE MASCHINE (Nebenlast ungeprueft) | g3-b06s1 / s2, g3-b08s1 / s2 | laut Rezept | Rumpf **2.789,2 s / 2.832,0 s** (b06), **3.224,0 s / 3.170,7 s** (b08) | Manifeste `manifest_train_g3-b0{6,8}sN_p_*` `laufzeit.wanduhr_s`, 2026-12-13 |
| ST-Kostentor (`entity_st_cost_gate.ps1`, Netz g3-b14s1, Spec zwei Paesse roh, @400, `sequential`), HAUPTMASCHINE EXKLUSIV | je Lauf 10 Paare = 20 Partien | 14 | ohne S: Bestand **7,58 s**, ST auf einer Seite **8,05 s** je Partie (Faktor 1,06); mit S (`two_pass_symmetric` 1): **6,77 s / 9,82 s** (Faktor 1,45) | `st_cost_gate_s1{,_s}.json`, 2026-12-15 |
| Kostentor Arm S am g3-b30 (`entity_st_cost_gate.ps1 -Field two_pass_symmetric`, Netz g3-b30s1, Basis ST plus H2, @400, `sequential`), HAUPTMASCHINE EXKLUSIV | je Lauf 10 Paare = 20 Partien | 14 | ohne S **10,61 s**, S auf einer Seite **10,80 s** je Partie (Faktor 1,02) | `st_cost_gate_s1_b30s.json`, 2026-12-20 |
| ST in der vollen Arena, Hauptarm (2) t76/t77 (`entity_g3_b14_arena.ps1 -ST`, 200 Paare @400, ST nur Seite B), HAUPTMASCHINE, GEBREMST (GPU-Training daneben, Nebenlast nicht ausgeschlossen) | 400 Partien je Seed | 14 | **13,4 s / 12,4 s** je Partie gegen **7,2 s** ohne ST (t74/t75), Faktor rund **1,8**, WIDERSPRICHT dem Kostentor (1,06); Aufzaehlung plus Abschluss-Bewertung laut `[tiling_st]` 5,7/6,5 s je Partie. Fuer die Planung einer ST-Arena gilt bis zur exklusiven Nachmessung der Arena-Wert | `g3_b14st_t7{6,7}_*fixed200.json` `laufzeit`, `g3_b14st_t7{6,7}_st_counters.json`, 2026-12-15 |
| ST im Self-Play, Smoke 2026-12-16 (`models/entity_g4_st_smoke.recipe.json`, Netz g3-b14s1 ohne Loeser-Eingaben, S0, 400 Sims, Erzeugungsform wie g3), je Arm 20 Partien, gleiche Seeds, 10 Threads, HAUPTMASCHINE, EXKLUSIV | 20 je Arm | 10 | ohne ST 49,2 s (2,46 s je Partie), mit ST 74,7 s (**3,73 s je Partie, Faktor 1,52**); Partien gleich bis zum ersten Drafting-Zug nahe dem ersten Rundenende (Record 18-26), dann verschieden | `data/manifest_g3-b14s1-stsmoke-{off,on}_20261216_*.json` |
| S4-Kostenmessung `solver_input_cost_probe` (`--games 20 --stride 3`), EXKLUSIV | 1.038 Zustaende | 1 | **0,51 s** gesamt; Merkmalsbau 158 us mit, 5,7 us ohne Loeser-Werte je Zustand | `solver_input_cost.json` `laufzeit`, 2026-12-15 |
| g3-b20 (Rezeptklasse b20 = b16 ohne Loeser-Eingaben, Eingang 828), Kette mit A1, Stufe 1/2, Export, Paritaet, HAUPTMASCHINE, GEBREMST (Arena g3-b23 daneben) | g3-b20s1 / s2 | laut Rezept | Kette **11.082,6 s / 7.259,3 s**, Rumpf **6.847,6 s / 3.671,1 s** (Seed 1 laenger, Ursache ungeprueft) | `g3_b20_chain_laufzeit.json`, 2026-12-16 |
| K8a-Zugvergleich g3-Netze (`value_tower_move_divergence.py --no-root-value`, Fenster g3-val, 400 Sims), HAUPTMASCHINE, ohne Nebenlast | 500 Stellungen je Paar | 6 Prozesse | **426-447 s** je Paar; Smoke mit Wurzelwert-Weg 50 Stellungen 177 s | `k8a_dagger_baseline_*.json`, 2026-12-16 |
| Arena g3-b20 gegen g3-b18 auf der ZWEITMASCHINE (`entity_g3_b20_arena.ps1`, 200 Paare @400 je Seed, nativ; Arm S0 t89/t90, Arm ST t91/t92 mit ST auf Seite B), Nebenlast nicht vermerkt | 4 x 400 Partien | 16 | S0 **2.199 / 2.196 s** (5,50 / 5,49 s je Partie); ST **2.614 / 2.580 s** (6,53 / 6,45 s je Partie), ST-Aufschlag Faktor 1,18 | `g3_b20*_fixed200.json` `laufzeit` |
| Arena g3-b30 (Reihen-Info, ohne Loeser-Eingaben) gegen g3-b18, Arm ST t104/t105 (`entity_g3_b20_arena.ps1 -ST -RowInfo`, 200 Paare @400 je Seed, nativ, ST auf Seite B), HAUPTMASCHINE; t104 GEBREMST (Commits und Replay daneben), t105 keine bekannte Nebenlast | 2 x 400 Partien | 14 | **4.593,6 s / 3.589,8 s** (11,48 / 8,97 s je Partie); fuer die Planung gilt t105. Kostentor b30 gegen b20 (st-Lauf, n 20, exklusiv): 9,567 gegen 9,408 s je Partie (+1,7 %) | `g3_b30st_t10{4,5}_*fixed200.json` `laufzeit`, `st_cost_gate_s1_b{20,30}.json`, 2026-12-19 |
| Loeser-Anteil je Partie, `selfplay_cost_profile.py` Netz g3-b18s1 (S0), nativ, 400 Sims, Sonden-Rezept, HAUPTMASCHINE, GEBREMST (g3-b21-Training daneben) | 50 je Lauf | 10 | ohne ST **3,49 s** je Partie (Wanduhr), Loeser 24,4 % der Thread-Zeit (6,33 von 25,98 s); mit ST **4,87 s**, Loeser 19,8 % (6,77 von 34,24 s) | `selfplay_cost_profile_g3_b18s1_solver_share{,_st}.json`, 2026-12-16 |
| g4-Probe-Chunk (`tools/chains/entity_g4_probe_chunk.ps1`, Erzeuger g3-b31s1 Momente-Export, Spec ST + H2 + S, Erzeugungsform `models/entity_g4_generation.recipe.json`, je Art ein Chunk zu 50), Wheel a1f56b5e, HAUPTMASCHINE EXKLUSIV | 50 je Art (Weg C / Wuerfel / Ausflug) | 10 | **8,28 / 8,24 / 7,91 s** je Partie; Chunk zu 50 rund 415 s, an der Grenze des Notdeckels 450 s (`selfplay_worker.py:47`); 40.000 Partien rund 90 h auf einer Maschine (Herleitung) | `g4_probe_chunk_check.json`, `g4_probe_chunk_chain_laufzeit.json`, 2026-12-20 |
| g4-Ausflug-Probe EINPASS (`probe-s1-excursion-onepass`, Spec g3-b31s1_st_onepass, sonst wie die Zeile davor), HAUPTMASCHINE, moeglicherweise GEBREMST (Python-Tests einer Parallelsitzung zu Beginn nicht ausgeschlossen) | 50 Hauptpartien + 50 Ausfluege | 10 | **415,5 s** je Chunk, 4,16 s je Verlauf = **8,31 s je Hauptpartie samt Ausflug**; S-Lauf zum Vergleich 7,91 s je Verlauf | `g4_probe_chunk_onepass_check.json`, 2026-12-20 |
| Profil Hebel 1, vier Arme E / ST / S / ST+S (`tools/chains/entity_generation_cost_profile.ps1`, `selfplay_cost_profile.py --native`, g3-b31s1 Momente, Profil an), HAUPTMASCHINE EXKLUSIV | 50 je Arm | 10 | **3,75 / 7,40 / 4,24 / 7,58 s** je Partie; Zaehler-Lauf ST+S mit `MOSAIC_TILING_DUP_STATS` 10,83 s (Aufschlag ungetrennt); ganze Kette 1.693 s (`PREREG_entity_generation_cost.md` par.2b) | `selfplay_cost_profile_g4cost_*.json`, 2026-12-22 |
| Thread-Skalierung g4-Policy-Form (`tools/chains/selfplay_thread_scaling.ps1`, `selfplay_cost_profile.py --native`, g3-b31s1 Momente, Spec ST + S, 20 Partien je Arm in einem Aufruf), HAUPTMASCHINE EXKLUSIV | 20 je Arm | 1 / 5 / 10 / 12 | **33,14 / 9,69 / 5,74 / 5,76 s** je Partie; 12 Threads bringen gegen 10 nichts; Thread-Zeit je Partie 33,0 / 42,6 / 48,4 / 51,5 s (`PREREG_entity_generation_cost.md` par.15) | `selfplay_cost_profile_thread_scaling_t*.json`, 2026-12-22 |
| Schattenlauf Ast W, g3-b31 gegen sich selbst (t114/t115, `world_check` 2, Form S ohne ST, @400), HAUPTMASCHINE | 2 Laeufe, zusammen 200 Partien | 14 | **1.556,3 s / 1.434,6 s** (rund 15 s je Partie mit den Zusatzwelten) | `world_check_w0_g3-b31.json`, Kettenstatus, 2026-12-23 |
| Arena Netz mit Suche gegen Netz ohne Suche (t118/t119, `entity_g3_b31_prior_only_arena.ps1`, 200 Paare @400), HAUPTMASCHINE, GEBREMST (Korpus-Pruefungen, Cache-Bau) | 2 x 400 Partien | 14 | **2.180 s / 1.664 s** (5,45 / 4,16 s je Partie); nur eine Seite sucht | `g3_b31prior_t11{8,9}_*_fixed200.json` `laufzeit`, 2026-12-23 |
| Korpus-Vollstaendigkeit (`corpus_completeness_check.py`), GEBREMST | 11.000 / 2.000 / 7.040 Trajektorien | 6 Prozesse | **381 / 49 / 132 s** | `corpus_completeness_g4_s2_*.json`, 2026-12-23 |
| Zielpruefung Netz-Audit (`target_audit.py`, 200 Partien), GEBREMST | 200 | 1 | **500 s** | `target_audit_g4.json`, 2026-12-23 |
| g4-Cache: 2.000 Datei-Bloecke Seed 2 (`entity_g4_cache_watch.ps1 -Workers 4`), GEBREMST (Arena, Pruefungen); danach Zusammenfuegen Val plus Training (5.200 Bloecke, 9,88 Mio Zeilen) | 2.000 / 5.200 Dateien | 4 | **3.950 s** Bloecke, rund **2.660 s** Zusammenfuegen (Status 04:40:42 bis 05:25:04) | `cache_build_incremental.json`, `logs/g4_b01_train.status`, 2026-12-23 |
| Abnahme-Arena g4-b01 gegen g3-b31 (t120/t121, `entity_g4_cell_arena.ps1`, 200 Paare @400, Form S ohne ST), HAUPTMASCHINE, GEBREMST (Training auf der GPU, bei t120 auch Tests) | 2 x 400 Partien | 14 | **4.181 s / 4.044 s** (10,45 / 10,11 s je Partie) | `g4_b01_t12{0,1}_*_fixed200.json`, 2026-12-23 |
| g4-b01 Seed 2 ab Rumpf (A1 / Stufe 1 / Stufe 2 / Paritaet, `entity_g4_train.ps1 -SkipBody`), GEBREMST (Arena daneben) | 52.000 Partien | GPU | **2.724 / 1.574 / 1.803 / 46 s**, zusammen 6.153 s | `g4_b01_chain_laufzeit.json`, 2026-12-23 |
| Residuen-Report samt Val-Cache (`value_residual_report.py --val-set g4 --build-val-cache`), GEBREMST | 191.271 Zustaende je Netz | GPU | **898 s** mit Cache-Bau, **71 s** ohne | `value_residual_report_g3-b31s*_cross_g4val.json`, 2026-12-23 |
| Tiling-Wahl F4 (`tiling_choice_exploration.py`, 100 Sims, bis zu 3 Fortsetzungen je Stellung), GEBREMST (Training daneben), unterbrochen | 2.738 Stellungen, 6.971 Fortsetzungen | 10, dann 4 Prozesse | **38,1 Prozess-Stunden**, 50 s je Stellung und Prozess | `tiling_choice_exploration_g4-b01.json`, 2026-12-24 |
| Ast W W2, g3-b31 @659 gegen g3-b31 @400 mit Zusatzwelten (t116/t117, `entity_g4_world_check_w2.ps1`, 200 Paare), HAUPTMASCHINE, GEBREMST (Training auf der GPU) | 2 x 400 Partien | 14 | **5.549 s / 5.872 s** (13,9 / 14,7 s je Partie) | `g4_wcheck_t11{6,7}_*_fixed200.json`, 2026-12-24 |
| Epochenstaende auf dem g4-Val-Satz (`checkpoint_val_eval.py`, 8 Checkpoints), GEBREMST (Arena, Cache-Bau) | 195.091 Zustaende je Netz | GPU | **197 s / 178 s** | `teacher_decay_g4-b02s{1,2}.json`, 2026-12-24 |
| Eingangs-Ablation (`input_block_ablation.py`, 22 Abschnitte), GEBREMST (Arena, Cache-Bau) | 195.091 Zustaende | GPU | **54 s** je Netz | `input_block_ablation_g4-b01s{1,2}.json`, 2026-12-24 |
| Zeilenmasken g4 (`build_row_masks.py --workers 3`), GEBREMST (Arena, Training) | 5.100 Dateien, 9,88 Mio Zeilen | 3 Prozesse | **2.513 s** | `data/row_masks_g4_52k/row_masks.json`, 2026-12-24 |
| Arena g4-b02 gegen g4-b01 (t122/t123, 200 Paare @400, Form S ohne ST), HAUPTMASCHINE, GEBREMST (Training, Auswertungen) | 2 x 400 Partien | 14 | **4.120 s / 4.717 s** (10,3 / 11,8 s je Partie) | `g4_b02_t12{2,3}_*_fixed200.json`, 2026-12-24 |
| Arena mit 6.400 statt 400 Sims in Runde 1 auf EINER Seite (t130/t131, 200 Paare, Form S ohne ST), HAUPTMASCHINE, GEBREMST (Training, Sonden) | 2 x 400 Partien | 14 | **8.488 s / 8.730 s** (21,2 / 21,8 s je Partie) | `r1_depth_t13{0,1}_*_fixed200.json`, 2026-12-24 |
| Referee-Arena Entity-Netz gegen die eingefrorene Tessa (t132-t135, 200 Seeds in beiden Sitzordnungen @400), ZWEITE MASCHINE, Nebenlast nicht ausgeschlossen | 4 x 400 Partien | 16 Prozesse | **5.541 / 5.118 / 5.599 / 5.591 s** (12,8 bis 14,0 s je Partie) | `g4_frozen_tessa_t13*.json`, 2026-12-24 |
| Referee-Arena g4-b19 gegen die eingefrorene Tessa (t146-t149, 200 Seeds in beiden Sitzordnungen @400), ZWEITE MASCHINE, Nebenlast nicht ausgeschlossen, t148 GEBREMST (Akku) | 4 x 400 Partien | 16 Prozesse | **6.276 / 6.331 / 5.596 / 5.201 s** (13,0 bis 15,8 s je Partie; 64 Partien mit 8 Prozessen 10,4 s je Partie, kein gezielter Vergleich) | `g4_frozen_tessa_t14*.json`, 2026-12-26 |
| Zieldateien Linien-Teile g4-Fenster (`tools/build_line_parts.py`, 5.100 Dateien, 9.880.549 Zeilen), GEBREMST (Training auf der GPU daneben) | je Zieldatei ein Lauf | 4 Prozesse | **1.340 s** (bis Partieende) / **1.530 s** (bis Rundenende); `--targets both` schreibt beide in einem Lauf (ungemessen) | `data/line_parts_g4_52k/line_parts.json`, `line_parts_round.json`, 2026-12-24 |
| Ausflug-Zugwahl `excursion_move_choice.py` auf der ZWEITMASCHINE (5 Regeln je Stelle, Referenz 16x, nativ), exklusiv laut Bericht | 1.000 Stellen | alle (16) | **2.350 s** (2,35 s je Stelle; 6,4 Kerne im Mittel ausgelastet) | `excursion_move_choice_remote.json`, 2026-12-24 |
| Basislinie `foreign_position_baseline.py` auf der ZWEITMASCHINE (7 Stufen, 2 Netze, Referenz 16x), exklusiv laut Bericht, Defender-Scan in den letzten 13 min | 13.391 Stellungen je Netz | alle (16) | **15.359 s** (1,15 s je Stellung; F0 0,55 s bis F0B 2,41 s; 3,4 Kerne im Mittel) | `foreign_position_baseline_remote.json`, 2026-12-24 |
| Vielfalt-Waechter `corpus_diversity_watch.py` (W1-W3, nur Records, Datei-Bootstrap 1.000), HAUPTMASCHINE, nicht exklusiv geprueft | 5 Gruppen, 840 Dateien, 8.400 Partien | 1 | **1.148 s** (0,137 s je Partie, Bootstrap eingeschlossen) | `corpus_diversity_watch_baseline.json`, 2026-12-25 |
| Dosisstufe g4-b14 (halbes Fenster, 8 Epochen, nur Rumpf), HAUPTMASCHINE, GEBREMST (Arena) | 25.000 Partien im Training je Seed | cuda | **6.151 s / 6.841 s** je Seed, dazu Cache fuegen 1.481 s | `g4_b14_chain_laufzeit.json`, 2026-12-24 |
| Epochenvergleich `checkpoint_val_eval.py` (3 Checkpoints), GEBREMST (Arena) | rund 196.000 Zustaende | GPU | **62-66 s** mit liegendem Val-Cache, **960 s** mit Bau des g3-Val-Caches | `dose_step_g4-b14s{1,2}_{g4,g3}val.json`, 2026-12-24 |
| Training g4-b19 (Linien-Teile, ganze Kette je Seed), HAUPTMASCHINE, GEBREMST (Arena daneben) | 51.000 Partien im Training | GPU | s1 **8.302 s**; s2 in zwei Teilen (angehalten nach Epoche 3): 5.544 s bis zur Pause, danach **6.747 s** (Epoche 4 mit Laden 2.301, A1 2.097, Stufe 1 974, Stufe 2 1.326 s) | `g4_b19_s{1,2}_chain_laufzeit.json` (`gebremst: false` in s2 ist falsch, die Arena startete Sekunden spaeter), 2026-12-25 |
| Arena g4-b19 gegen g4-b01 (t126/t127, 200 Paare @400, Form S ohne ST), HAUPTMASCHINE, GEBREMST (Training) | 2 x 400 Partien | 14 | **4.071 s / 4.140 s** (10,2 / 10,4 s je Partie) | `g4_b19_t12{6,7}_*_fixed200.json`, 2026-12-25 |
| Training g4-b15 / g4-b16 (Zeilenmaske, ganze Kette je Seed), HAUPTMASCHINE, GEBREMST (zeitweise Arena daneben) | 51.000 Partien im Training | GPU | b15 s2 **9.751 s**, b16 s1 **8.216 s**, b16 s2 **7.780 s** (davon Rumpf 6.089 / 4.576 / 4.166 s) | `g4_b1{5,6}_s{1,2}_chain_laufzeit.json`, 2026-12-25 |
| Arena g4-b15 gegen g4-b16 (t124/t125, 200 Paare @400, Form S ohne ST), HAUPTMASCHINE, GEBREMST (Training bzw. Cache-Bau) | 2 x 400 Partien | 14 | **4.065 s / 4.538 s** (10,2 / 11,3 s je Partie) | `g4_b15_t12{4,5}_*_fixed200.json`, 2026-12-25 |
| Erzeugung Policy-Klasse mit Neuziehen an Zweierwahlen (Netz g3-b31s1, Form S ohne ST, Chunk 50), ZWEITE MASCHINE, nicht als exklusiv belegt | 14.400 Partien | 16 | **44.748 s = 12,4 h** (3,11 s je Partie) | `manifest_g3-b31s1-policy-nost-redraw_20261225_001601.json`, 2026-12-25 |
| Vielfalt-Sonde Ausflug (`excursion_contrast_robustness.py`, 4 Netze @400 und Referenz @6.400 an 5.988 Stellungen), HAUPTMASCHINE, GEBREMST (Training daneben) | 5.988 Stellungen | 14 | **5.361 s** (0,90 s je Stellung) | `excursion_contrast_robustness_g4.json`, 2026-12-25 |
| Training g4-b08 (Korpus ohne ST, 6.067 Dateien, ganze Kette je Seed), HAUPTMASCHINE, GEBREMST (Sonde bzw. Arena t128 daneben; `gebremst: false` in s2 ist falsch) | 60.670 Partien im Training | GPU | s1 **9.727 s** (am Zwischenstand nach Epoche 1 fortgesetzt), s2 **11.721 s** (Rumpf 7.050, A1 1.815, Stufe 1 1.199, Stufe 2 1.610 s) | `g4_b08_s{1,2}_chain_laufzeit.json`, 2026-12-25 |
| Arena g4-b08 gegen g4-b01 (t128/t129, 200 Paare @400, Form S ohne ST), HAUPTMASCHINE, GEBREMST (Training bzw. Cache-Bau) | 2 x 400 Partien | 14 | **4.288 s / 4.553 s** (10,7 / 11,4 s je Partie) | `g4_b08_t12{8,9}_*_fixed200.json`, 2026-12-25 |
| Arena Huelle 0,5 gegen 1,0 am Netz g4-b19 (t140/t141, 200 Paare @400, Form S ohne ST), HAUPTMASCHINE, GEBREMST (Training g4-b18) | 2 x 400 Partien | 14 | **3.982 s / 4.022 s** (9,9 / 10,0 s je Partie) | `g4_s4_t14{0,1}_*_fixed200.json`, 2026-12-26 |
| Arena g4-b18 gegen g4-b08 (t136/t137, 200 Paare @400, Form S ohne ST), HAUPTMASCHINE, GEBREMST (Training daneben; t136 in zwei Segmenten) | 2 x 400 Partien | 14 | **4.089 s / 4.151 s** (10,2 / 10,4 s je Partie) | `g4_b18_t13{6,7}_*_fixed200.json`, 2026-12-26 |
| Training g4-b18 (4 Epochen plus drei Rundenblock-Stufen), GEBREMST (Arenen und Bauten daneben) | s1 / s2 | laut Rezept | **17.436 s** mit Cache-Bau (davon 8.186 s) / **11.464 s**, ab Epoche 2 fortgesetzt | `g4_b18_sN_chain_laufzeit.json`, 2026-12-26 |
| Arena ohne Huelle gegen Huelle 0,5 am Netz g4-b19 (t144/t145, 200 Paare @400, Form S ohne ST), HAUPTMASCHINE, GEBREMST (Training g4-b20) | 2 x 400 Partien | 14 | **4.204 s / 3.973 s** (10,5 / 9,9 s je Partie) | `g4_s5_t14{4,5}_*_fixed200.json`, 2026-12-26 |
| Arena g4-b20 gegen g4-b19 (t138/t139, 200 Paare @400, Form S ohne ST), HAUPTMASCHINE, GEBREMST (t138 Training daneben, t139 Hashes und Sonden) | 2 x 400 Partien | 14 | **4.083 s / 4.378 s** (10,2 / 10,9 s je Partie) | `g4_b20_t13{8,9}_*_fixed200.json`, 2026-12-27 |
| Training g4-b20 (Fenster ohne ST, Linien-Teile, ganze Kette je Seed), HAUPTMASCHINE, GEBREMST (Arena daneben) | 11.722.383 Zeilen im Training | GPU | s1 **14.857 s** (Rumpf 9.369, A1 2.710, Stufe 1 1.178, Stufe 2 1.552 s); s2 **13.203 s** (Rumpf 8.181, A1 2.273, Stufe 1 1.162, Stufe 2 1.542 s) | `g4_b20_s{1,2}_chain_laufzeit.json`, 2026-12-27 |
| Referee Tessa ohne Suche gegen Heuristik `hv1_anchor_seg2` @150 (t150), HAUPTMASCHINE, GEBREMST (Training g4-b20) | 400 Partien | 10 Prozesse | **136 s** (0,34 s je Partie), mit Vorlauf 158 s | `level_nosearch_t150_*.json`, 2026-12-26 |
| Arena g4-b19 gegen Tessa, beide ohne Suche (t152, 200 Paare), HAUPTMASCHINE, GEBREMST (Training g4-b20) | 400 Partien | 14 | **161 s** (0,40 s je Partie) | `level_nosearch_t152_*_fixed200.json`, 2026-12-26 |
| Arena g4-b19 mit 100 Simulationen gegen Tessa @400 (t153, 200 Paare), HAUPTMASCHINE, GEBREMST (Training g4-b20) | 400 Partien | 14 | **4.376 s** (10,9 s je Partie) | `level_nosearch_t153_*_fixed200.json`, 2026-12-26 |
| Arena g4-b19 mit 25 Simulationen gegen Tessa @400 (t154, 200 Paare), HAUPTMASCHINE, GEBREMST (Training g4-b05) | 400 Partien | 14 | **4.448 s** (11,1 s je Partie) | `level_nosearch_t154_*_fixed200.json`, 2026-12-27 |
| Arena g4-b19 mit 100 gegen 400 Simulationen, gleiches Netz (t163, 200 Paare), HAUPTMASCHINE, GEBREMST (Training g4-b05) | 400 Partien | 14 | **2.435 s** (6,1 s je Partie) | `level_nosearch_t163_*_fixed200.json`, 2026-12-27 |
| Arena g4-b20 gegen Tessa, beide ohne Suche (t151, 200 Paare), HAUPTMASCHINE, GEBREMST (Training g4-b05) | 400 Partien | 14 | **164 s** (0,4 s je Partie) | `level_nosearch_t151_*_fixed200.json`, 2026-12-27 |
| Arena g4-b20s2 gegen g3-b31s1 (t164, 200 Paare @400, Form S), HAUPTMASCHINE, GEBREMST (Training g4-b05) | 400 Partien | 14 | **3.916 s** (9,8 s je Partie) | `g4_promotion_t164_*_fixed200.json`, 2026-12-27 |
| Referee g4-b20s2 gegen Anker `hv1_anchor_seg2` @150 (t165), HAUPTMASCHINE, GEBREMST (Training g4-b05) | 50 Partien | 10 Prozesse | **478 s** (9,6 s je Partie) | `g4_promotion_t165_*.json`, 2026-12-27 |
| Referee g4-b20s2 gegen eingefrorene Tessa v35-b16 @400 (t166), HAUPTMASCHINE, GEBREMST (Training g4-b05) | 400 Partien | 10 Prozesse | **6.921 s** (17,3 s je Partie) | `g4_promotion_t166_*.json`, 2026-12-27 |
| Arena ohne Huelle gegen Huelle 0,5 am Netz g4-b20 (t167/t168, 200 Paare @400, Form S), HAUPTMASCHINE, GEBREMST (Training g4-b05) | 2 x 400 Partien | 14 | **4.057 s / 4.055 s** (10,1 s je Partie) | `g4_s6_t16{7,8}_*_fixed200.json`, 2026-12-27 |
| Arena g4-b20 mit 25 Simulationen gegen Tessa @400 (t169, 200 Paare), HAUPTMASCHINE, GEBREMST (Training g4-b04) | 400 Partien | 14 | **3.869 s** (9,7 s je Partie) | `level_nosearch_t169_*_fixed200.json`, 2026-12-27 |
| Arena 4 gegen 2 Schichten, g4-b05 gegen g4-b04 (t142/t143, 200 Paare @400, Form S ohne Huelle), HAUPTMASCHINE, GEBREMST (t142 Training g4-b04, t143 Zwillings-Sonde teils daneben) | 2 x 400 Partien | 14 | **4.460 s / 3.321 s** (11,1 / 8,3 s je Partie) | `g4_b05_t14{2,3}_*_fixed200.json`, 2026-12-28 |
| Zieldateien Linien-Teile fuer g4-b20 (`tools/build_line_parts.py`, 6.067 Dateien, 11.722.383 Zeilen, beide Zieldateien in einem Lauf), GEBREMST (Arena t136 teils daneben) | ein Lauf | 4 Prozesse | **1.839 s** | `data/line_parts_g4_nost/line_parts.json`, 2026-12-26 |
| Entdeckungs-Messung (`tools/probes/route_discovery.py`, `route_chain_discovery.py`, 100 Sims), ZWEITE MASCHINE, Nebenlast nicht erfasst | 2.000 / 2.000 / 1.000 / 1.500 Stellungen (`move` / `plan` / `chain` / `replay`) | 4 | Prozess-Sekunden **119.391 / 68.821 / 116.294 / 48.588**; Wanduhr ganzer Lauf nur bei `plan` 17.379 s und `chain` 29.746 s. Durchsatz dort am hoechsten mit 3 bis 4 Prozessen (46 Suchen je Sekunde, mit 16 nur 23) | `route_discovery_*.json`, 2026-12-26 |
| Zwangsanteil-Sonde (`tools/probes/arena_forced_floor_share.py`: t164 und t168 nachspielen, je Strafzug alle Steinzug-Alternativen), HAUPTMASCHINE, GEBREMST (Training g4-b04 und Arena daneben) | 800 Partien | 4 Prozesse | **529 s** (0,66 s je Partie) | `arena_forced_floor_share_g4_champion.json`, 2026-12-28 |
| Zwillings-Sonde Runde 5 (`tools/probes/floor_choice_twin_probe.py`: 751 Stellungen, 4 Welten, 2 Arme, Champion @400 bis Partieende), HAUPTMASCHINE, GEBREMST (andere Sonde daneben) | 6.008 Ausspielungen | 6 Prozesse | **4.532 s** (4,16 s je Ausspielung, 25.158 CPU-s; Auswahl-Suche 1,56 s je Stellung) | `floor_choice_twin_probe_g4_champion_r5.json`, 2026-12-28 |
| Zwillings-Sonde Runde 2 bis 4 (`tools/probes/floor_choice_twin_probe.py`: 2.043 Stellungen, 1 Welt, 2 Arme, Champion @400 bis Partieende), ZWEITMASCHINE, GEBREMST (andere Programme offen) | 4.086 Ausspielungen | 16 Prozesse | **37.232 s** (140,8 s je Ausspielung und Prozess, 489.800 CPU-s; Auswahl-Suche 8,75 s je Stellung) | `floor_choice_twin_probe_g4_champion_r234.json`, 2026-12-29 |
| Herkunfts-Sonde erzwungene Strafzuege (`tools/probes/forced_floor_origin_probe.py`: t164 und t168 nachspielen, Vorlauf-Stellungen durchprobieren), HAUPTMASCHINE, GEBREMST (Zwillings-Probelaeufe daneben) | 800 Partien | 3 Prozesse | **965 s** (1,21 s je Partie, 2.791 CPU-s) | `forced_floor_origin_g4_champion.json`, 2026-12-28 |
| Runde 5 exakt loesen (`tools/probes/r5_exact_endgame_probe.py`, Budget 200.000 Knoten, privates Wheel), HAUPTMASCHINE, frei; Nachlauf nur Netzzuege GEBREMST (cargo test daneben) | 40 Partien, 332 Stellungen / Nachlauf 254 | 1 | **3.821 s** (95,5 s je Partie) / Nachlauf **397 s** | `r5_exact_endgame_20261228_b.json`, `..._champion.json`, 2026-12-28 |
| Arena vierfache Suche in Runde 1 und 2 gegen einfache (t170/t171, Netz g4-b20, 200 Paare @400, Form S ohne Huelle), HAUPTMASCHINE, t170 GEBREMST (Sonde daneben) | 2 x 400 Partien | 14 | **4.485 s / 4.431 s** (11,2 / 11,1 s je Partie) | `g4_early4_t17{0,1}_*_fixed200.json`, 2026-12-28 |
| Kosten der vierfachen Suche: g4-b20s2 gegen sich selbst, beide Seiten einfach bzw. beide vierfach, HAUPTMASCHINE, exklusiv | 2 x 40 Partien | 14 | **303 s / 677 s** (7,6 / 16,9 s je Partie, Faktor 2,23) | `early4_cost_{single,early4}_20261228.json`, 2026-12-28 |
| Kosten von 4 gegen 2 Schichten: g4-b04 und g4-b05 je gegen sich selbst (@400, Form S ohne Huelle), HAUPTMASCHINE, exklusiv ausser b04s1 (GEBREMST) | 4 x 40 Partien | 14 | b04 **322 s / 306 s**, b05 **364 s / 367 s** (7,9 gegen 9,1 s je Partie) | `depth_cost_b0{4,5}s{1,2}_20261228.json`, 2026-12-28 |
| Arena Kaltstart gegen Champion, g4-b04 gegen g4-b20 (t178/t179, 200 Paare @400, Form S ohne Huelle), HAUPTMASCHINE, GEBREMST (Sonden daneben) | 2 x 400 Partien | 14 | **4.354 s / 3.561 s** (10,9 / 8,9 s je Partie) | `g4_b04ch_t17{8,9}_*_fixed200.json`, 2026-12-28 |
| g5-Probe-Chunks (`tools/chains/entity_g5_preview.ps1`, Erzeuger g4-b20s1, Rezept `models/entity_g5_generation.recipe.json`), HAUPTMASCHINE EXKLUSIV | 50 je Klasse (policy / dice / early4) | 10 | **4,43 / 4,43 / 13,05 s** je Partie (221 / 221 / 653 s je Chunk) | `data/probe_g5_chunk/manifest_*.json`, 2026-12-28 |
| g5-Vorab-Messungen: Suche gegen Netz / N gegen 2N / Rueckblick mit vier Netzen auf dem g4-Val-Satz (Val-Cache lag) | 21.200 Zuege / 500 Stellungen / 57 Dateien | GPU / 10 / GPU | **123 / 571 / 469 s** | `g5_preview_*.json`, `g5_lookback_*.json`, 2026-12-28 |
| Paar-Kachel im Rechenkern (`PREREG_native_kernel_wallclock.md` par.9), HAUPTMASCHINE: Arena g4-b04s2 gegen g4-b20s2 alt / neu exklusiv; Self-Play g4-b20s1 alt / neu GEBREMST | 40 / 40 Partien; 200 / 200 Partien | 14; 10 | Arena **7,79 / 6,47 s**, Self-Play **4,60 / 3,80 s** je Partie | `kernel_pair_20261229_summary.json`, `kernel_pair_20261229_rep2_summary.json`, 2026-12-29 |
| Self-Play mit Grafikkarte und Sammler (`PREREG_gpu_selfplay_collector.md` par.7), g4-b20s1, g5-Form, HAUPTMASCHINE, EXKLUSIV, Testkopie mit getrennten Speicherbereichen: Karte / Prozessor | 512 / 50 | 256; 10 | **2,47 / 3,14 s** je Partie; der Prozessor schwankte am selben Abend zwischen 3,14 und 6,05 s | `gpu_selfplay_collector_20261230_summary.json`, 2026-12-30 |
| Wie oben, dazu 9 Partien gleichzeitig auf dem Prozessor (`PREREG_gpu_selfplay_collector.md` par.8), EXKLUSIV, Testkopie: Karte / Prozessor | 640 / 50 | 160; 10 | **2,57 / 3,06 s** je Partie | `gpu_selfplay_hybrid_20261230_summary.json`, 2026-12-30 |
| Self-Play mit groesserem Netz (`PREREG_gpu_selfplay_collector.md` par.9), g5-Form, HAUPTMASCHINE, EXKLUSIV, Testkopie: heutiges Netz; 4 Schichten; 4 Schichten und doppelte Breite. Je Karte / Prozessor | je 512 / 2 x 50 | 256; 10 | **2,35 / 2,94; 3,07 / 3,82; 4,51 / 9,56 s** je Partie (Prozessor: schnellerer Lauf) | `gpu_selfplay_bigger_net_20261230_summary.json`, 2026-12-30 |
| Zugwahl-Regeln im Self-Play an Einzelstellungen (`tools/probes/selfplay_move_rule_probe.py`, `PREREG_selfplay_move_rule.md` par.6), HAUPTMASCHINE, GEBREMST | 2.000 Entscheide | 12 Prozesse | **2.312 s** | `selfplay_move_rule.json`, 2026-12-30 |
| Netz unter allen 24 Nummerierungen der kleinen Fabriken (`tools/probes/factory_permutation_probe.py`), HAUPTMASCHINE, GEBREMST | 500 Stellungen | 2 | **338 s** | `factory_permutation_probe.json`, 2026-12-30 |
| Zufallsknoten Bonusplaettchen (`PREREG_bonus_chip_chance_node.md` par.4c), g4-b20s1 gegen sich selbst @400: mit Knoten (Seite A) / ohne, HAUPTMASCHINE, daneben Training auf der Karte | 10 / 10 Partien | 10 | **127,6 / 136,3 s** (489,5 / 517,4 CPU-s), kein messbarer Mehraufwand | par.4c, 2026-12-30 |
| Arena Runde-5-Endstand an gegen aus (t186/t187, g4-b20s1 und s2 je gegen sich selbst, 200 Paare @400), HAUPTMASCHINE, GEBREMST (Training g4-b24 auf der Karte) | 2 x 400 Partien | 14 | **5.377 s / 5.584 s** (13,4 / 14,0 s je Partie; 21.060 / 21.452 CPU-s) | `g4_r5exact_t18{6,7}_*_fixed200.json`, 2026-12-30 |
| Arena g4-b24s2 gegen g4-b20s2 (t185, 200 Paare @400), HAUPTMASCHINE, GEBREMST (Training g4-b25 auf der Karte) | 400 Partien | 14 | **3.755 s** (9,4 s je Partie; 16.778 CPU-s) | `g4_b24_t185_p2_*_fixed200.json`, 2026-12-30 |
| Arena Bonusplaettchen als Wahrscheinlichkeiten an gegen aus, beide Seiten mit ST (t194/t195, g4-b20s1 und s2 je gegen sich selbst, 200 Paare @400), HAUPTMASCHINE, GEBREMST (Training g4-b25 auf der Karte) | 2 x 400 Partien | 14 | **7.102 s / 6.999 s** (17,8 / 17,5 s je Partie; 25.353 / 25.204 CPU-s) | `g4_chipprob_t19{4,5}_*_fixed200.json`, 2026-12-30 |
| Arena Zufallsknoten der Bonusplaettchen bei gleicher Suchtiefe (t192/t193, g4-b20 je gegen sich selbst, 200 Paare @400, eine Seite mit 2- bis 4-facher Suche, beide mit ST), ZWEITMASCHINE, GEBREMST (uebliche Programme offen) | 2 x 400 Partien | 14 | **6.754 s / 6.386 s** (16,9 / 16,0 s je Partie; 25.595 / 24.910 CPU-s) | `g4_chipdepth_t19{2,3}_*_fixed200.json`, 2026-12-30 |
| Arena g4-b25s1 (Fabriken und Kuppelplatten als Tokens) gegen g4-b20s1 (t188, 200 Paare @400), HAUPTMASCHINE, GEBREMST (Training g4-b25s2 auf der Karte) | 400 Partien | 14 | **3.931 s** (9,8 s je Partie; 17.553 CPU-s) | `g4_b25_t188_*_fixed200.json`, 2026-12-30 |
| Arena Kuppelstapel mit wachsenden Ziehungen an gegen aus, beide Seiten ohne ST (t196/t197, g4-b20s1 und s2 je gegen sich selbst, 200 Paare @400), HAUPTMASCHINE, GEBREMST (Training g4-b25s2 auf der Karte) | 2 x 400 Partien | 14 | **3.467 s / 3.456 s** (8,7 / 8,6 s je Partie; 15.801 / 15.766 CPU-s) | `g4_stackgrow_t19{6,7}_*_fixed200.json`, 2026-12-31 |
| Arena ST an gegen aus (t198/t199, g4-b20s1 und s2 je gegen sich selbst, 200 Paare @400), ZWEITMASCHINE, GEBREMST (uebliche Programme offen) | 2 x 400 Partien | 14 | **4.409 s / 4.551 s** (11,0 / 11,4 s je Partie; 16.857 / 17.968 CPU-s) | `g4_st_t19{8,9}_*_fixed200.json`, 2026-12-31 |
| Training g4-b25s2 (ganze Kette, wie g4-b20 plus gemeinsame Gewichte), HAUPTMASCHINE, GEBREMST (Arenen auf der CPU daneben) | ein Seed | GPU | **19.754 s** (Rumpf 10.911, a1 3.292, Stufe 1 2.283, Stufe 2 3.219 s) | `g4_b25_s2_chain_laufzeit.json`, 2026-12-31 |
| Arena g4-b25s2 gegen g4-b20s2 (t189, 200 Paare @400, beide ohne ST), HAUPTMASCHINE, Karte frei | 400 Partien | 14 | **2.814 s** (7,0 s je Partie; 13.107 CPU-s) | `g4_b25_t189_*_fixed200.json`, 2026-12-31 |
| Arena Durchschnitt der Bonusplaettchen an gegen aus, beide ohne ST (t200/t201, g4-b20s1 und s2 je gegen sich selbst, 200 Paare @400), HAUPTMASCHINE, t200 GEBREMST (Training auf der Karte), t201 Karte frei | 2 x 400 Partien | 14 | **3.490 s / 2.701 s** (8,7 / 6,8 s je Partie; 15.935 / 12.651 CPU-s) | `g4_chipavg_t20{0,1}_*_fixed200.json`, 2026-12-31 |
| Netzwert gegen Endstand der Runde 5 (`tools/probes/round5_leaf_exactness_probe.py`, 300 Partien, 1.200 Endstellen), HAUPTMASCHINE, GEBREMST (Training auf der Karte) | 300 Partien | 8 Prozesse | **2.547 s** (18.379 CPU-s); Wiederholung mit zehnfachem Deckel 2.595 s | `round5_leaf_exactness.json`, `round5_leaf_exactness_true_score.json`, 2026-12-30 |
| Self-Play in g5-Form mit zwei Zugwahl-Regeln (`models/selfplay_move_rule.recipe.json`, `PREREG_selfplay_move_rule.md` par.9), g4-b20s1, HAUPTMASCHINE, GEBREMST (Training auf der Karte) | 2 x 500 Partien | 10 | **2.068 s / 2.164 s** (4,14 / 4,33 s je Partie) | `data/probe_move_rule/*/manifest_*.json`, 2026-12-30 |
| Arena Zufallsknoten Bonusplaettchen an gegen aus (t182/t183, g4-b20s1 und s2 je gegen sich selbst, 200 Paare @400), ZWEITMASCHINE, GEBREMST (uebliche Programme offen) | 2 x 400 Partien | 14 | **3.128 s / 3.242 s** (7,8 / 8,1 s je Partie) | `g4_chip_t18{2,3}_*_fixed200.json`, 2026-12-30 |
| Gegenprobe Zufallsknoten (`tools/probes/chip_chance_bias_probe.py`, 120 Stellungen, 1.920 Suchen @400 und achtfach), ZWEITMASCHINE | 120 Stellungen | 14 Prozesse | **889 s** (davon 185 s Sammeln) | `chip_chance_bias_probe.json`, 2026-12-30 |
