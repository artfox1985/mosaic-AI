# Loeschliste: Self-Play-Korpora vor der Entity-Linie (Entwurf 2026-12-22)

**Status: Entwurf, NICHTS geloescht, wartet auf Nutzer-Freigabe (pfadgenau).** Quelle: `restic find` ueber
alle Snapshots (170), eindeutig nach Pfad, nur Dateien mit mtime vor 2026-11-30 (Beginn der Entity-Linie,
`archive/history.md` Wiederaufnahme 2026-11-30). Einheit: Dateien und MiB roh (restic dedupliziert, die
tatsaechlich frei werdende Repo-Groesse ist kleiner und ungemessen). Im Arbeitsbaum liegt von diesen
Dateien nichts mehr, Loeschen heisst hier: aus den restic-Snapshots entfernen (`restic rewrite`), danach `prune`.

## A. Freigabe-Kandidaten (194 Klassen, 19.214 Dateien, 17,6 GiB roh; Stand nach A2-Abzug und Verbraucher-Pruefung)

| Muster (relativ zum Projektordner) | Dateien | MiB | mtime | Muster-Probe |
| --- | --- | --- | --- | --- |
| `data/onpolicy_v22-b05/selfplay_dagger-b04_*.pkl` | 30 | 31.8 | 2026-08-29..2026-08-29 | ok |
| `data/onpolicy_v22-b06/selfplay_dagger-b05_*.pkl` | 30 | 33.3 | 2026-08-29..2026-08-29 | ok |
| `data/selfplay_v22-b05-value-argmax_*.pkl` | 300 | 688.2 | 2026-08-30..2026-08-31 | ok |
| `data/selfplay_tor2a-v22b05_*.pkl` | 20 | 22.3 | 2026-08-31..2026-08-31 | ok |
| `data/selfplay_tor2a-v23b01_*.pkl` | 20 | 21.3 | 2026-08-31..2026-08-31 | ok |
| `data/selfplay_v22-b05-policy_*.pkl` | 200 | 403.7 | 2026-08-31..2026-08-31 | ok |
| `data/selfplay_v22-b05-value-sampled_*.pkl` | 100 | 201.6 | 2026-08-31..2026-08-31 | ok |
| `data/relabeled_v23/selfplay_v22-b05relab-policy_*.pkl` | 200 | 209.4 | 2026-08-31..2026-08-31 | ok |
| `data/selfplay_cscale036-b01_*.pkl` | 20 | 20.4 | 2026-09-01..2026-09-01 | ok |
| `data/selfplay_frozenv3-b01_*.pkl` | 40 | 36.6 | 2026-09-01..2026-09-01 | ok |
| `data/selfplay_p3s0-b01-calb05_*.pkl` | 20 | 20.6 | 2026-09-01..2026-09-01 | ok |
| `data/selfplay_p3s0-b01-calb20_*.pkl` | 20 | 20.6 | 2026-09-01..2026-09-01 | ok |
| `data/selfplay_p3s0-b01-pw01_*.pkl` | 20 | 20.6 | 2026-09-01..2026-09-01 | ok |
| `data/selfplay_p3s0-b01-s100_*.pkl` | 20 | 20.0 | 2026-09-01..2026-09-01 | ok |
| `data/selfplay_paritycheck-alt_*.pkl` | 2 | 1.9 | 2026-09-01..2026-09-01 | ok |
| `data/selfplay_paritycheck-cscale_*.pkl` | 2 | 1.9 | 2026-09-01..2026-09-01 | ok |
| `data/selfplay_s4states-v23b01_*.pkl` | 8 | 8.6 | 2026-09-01..2026-09-01 | ok |
| `data/selfplay_tor2a-v23b06_*.pkl` | 20 | 22.7 | 2026-09-02..2026-09-02 | ok |
| `data/relabeled_v23_deep/selfplay_v22-b05deep-policy_*.pkl` | 200 | 418.6 | 2026-09-02..2026-09-03 | ok |
| `data/selfplay_tor2a-k1c02-v23b01_*.pkl` | 20 | 21.6 | 2026-09-03..2026-09-03 | ok |
| `data/selfplay_tor2a-k3b-v23b01_*.pkl` | 20 | 8.4 | 2026-09-03..2026-09-03 | ok |
| `data/selfplay_tor2a-k3p02-v23b01_*.pkl` | 20 | 21.6 | 2026-09-03..2026-09-03 | ok |
| `data/selfplay_tor2a-k3p05-v23b01_*.pkl` | 20 | 21.8 | 2026-09-03..2026-09-03 | ok |
| `data/selfplay_tor2a-k3p10-v23b01_*.pkl` | 20 | 22.0 | 2026-09-03..2026-09-03 | ok |
| `data/selfplay_tor2a-k3s01-v23b01_*.pkl` | 20 | 21.3 | 2026-09-03..2026-09-03 | ok |
| `data/selfplay_tor2a-k3s02-v23b01_*.pkl` | 20 | 21.3 | 2026-09-03..2026-09-03 | ok |
| `data/selfplay_tor2a-k3st-v23b01_*.pkl` | 20 | 21.2 | 2026-09-03..2026-09-03 | ok |
| `data/selfplay_tor2a-k3t05-v23b01_*.pkl` | 20 | 21.2 | 2026-09-03..2026-09-03 | ok |
| `data/selfplay_tor2a-k3t10-v23b01_*.pkl` | 20 | 21.2 | 2026-09-03..2026-09-03 | ok |
| `data/selfplay_tor2a-v23b07_*.pkl` | 20 | 21.4 | 2026-09-03..2026-09-03 | ok |
| `data/selfplay_v22-b05deep-policy_*.pkl` | 200 | 418.6 | 2026-09-03..2026-09-03 | ok |
| `data/selfplay_pilot24-policy_*.pkl` | 20 | 18.6 | 2026-09-04..2026-09-04 | ok |
| `data/selfplay_pilot24-value-argmax_*.pkl` | 40 | 41.2 | 2026-09-04..2026-09-04 | ok |
| `data/selfplay_pilot24k3p-value-argmax_*.pkl` | 40 | 42.1 | 2026-09-04..2026-09-04 | ok |
| `data/selfplay_tor2a-k3o05-v23b01_*.pkl` | 20 | 21.5 | 2026-09-04..2026-09-04 | ok |
| `data/selfplay_tor2a-k3o10-v23b01_*.pkl` | 20 | 22.0 | 2026-09-04..2026-09-04 | ok |
| `data/selfplay_tor2a-k3p20-v23b01_*.pkl` | 20 | 22.6 | 2026-09-04..2026-09-04 | ok |
| `data/selfplay_tor2a-k3r05-v23b01_*.pkl` | 20 | 21.7 | 2026-09-04..2026-09-04 | ok |
| `data/selfplay_tor2a-k3r10-v23b01_*.pkl` | 20 | 21.6 | 2026-09-04..2026-09-04 | ok |
| `data/selfplay_tor2a-k3tv-v23b01_*.pkl` | 20 | 21.3 | 2026-09-04..2026-09-04 | ok |
| `data/selfplay_tor2a-k3v05-v23b01_*.pkl` | 20 | 21.3 | 2026-09-04..2026-09-04 | ok |
| `data/selfplay_tor2a-k3v10-v23b01_*.pkl` | 20 | 21.3 | 2026-09-04..2026-09-04 | ok |
| `data/selfplay_v23-b01-policy_*.pkl` | 400 | 379.0 | 2026-09-04..2026-09-04 | ok |
| `data/selfplay_v23-b01-value-argmax_*.pkl` | 600 | 634.9 | 2026-09-04..2026-09-05 | ok |
| `data/selfplay_tor2a-v24b01_*.pkl` | 20 | 22.1 | 2026-09-05..2026-09-05 | ok |
| `data/selfplay_tor2a-v24b01c05_*.pkl` | 20 | 22.0 | 2026-09-05..2026-09-05 | ok |
| `data/selfplay_tor2a-v24b01nk_*.pkl` | 20 | 21.4 | 2026-09-05..2026-09-05 | ok |
| `data/selfplay_tor2a-v24b02_*.pkl` | 20 | 22.2 | 2026-09-05..2026-09-05 | ok |
| `data/selfplay_tor2a-v24b02nk_*.pkl` | 20 | 21.5 | 2026-09-05..2026-09-05 | ok |
| `data/selfplay_tor2a-v24b04_*.pkl` | 20 | 21.9 | 2026-09-05..2026-09-06 | ok |
| `data/selfplay_tor2a-v24b04nk_*.pkl` | 20 | 20.8 | 2026-09-05..2026-09-05 | ok |
| `data/selfplay_v23-b01-seedvalue_*.pkl` | 600 | 169.8 | 2026-09-05..2026-09-05 | ok |
| `data/selfplay_v23-b01-value-sampled_*.pkl` | 200 | 190.4 | 2026-09-05..2026-09-05 | ok |
| `data/selfplay_k3-f05-v24b06_*.pkl` | 20 | 21.7 | 2026-09-06..2026-09-06 | ok |
| `data/selfplay_k3-f10-v24b06_*.pkl` | 20 | 21.5 | 2026-09-06..2026-09-06 | ok |
| `data/selfplay_k3-p2-v24b06_*.pkl` | 20 | 21.6 | 2026-09-06..2026-09-06 | ok |
| `data/selfplay_k3-p2f10-v24b06_*.pkl` | 20 | 21.2 | 2026-09-06..2026-09-06 | ok |
| `data/selfplay_tor2a-v24b03_*.pkl` | 20 | 21.9 | 2026-09-06..2026-09-06 | ok |
| `data/selfplay_tor2a-v24b03nk_*.pkl` | 20 | 20.8 | 2026-09-06..2026-09-06 | ok |
| `data/selfplay_tor2a-v24b05_*.pkl` | 20 | 22.5 | 2026-09-06..2026-09-06 | ok |
| `data/selfplay_tor2a-v24b05nk_*.pkl` | 20 | 21.7 | 2026-09-06..2026-09-06 | ok |
| `data/selfplay_tor2a-v24b06_*.pkl` | 20 | 21.9 | 2026-09-06..2026-09-06 | ok |
| `data/selfplay_tor2a-v24b06nk_*.pkl` | 20 | 20.9 | 2026-09-06..2026-09-06 | ok |
| `data/selfplay_depth100-v24b06_*.pkl` | 20 | 21.0 | 2026-09-07..2026-09-07 | ok |
| `data/selfplay_depth250-v24b06_*.pkl` | 20 | 21.8 | 2026-09-07..2026-09-07 | ok |
| `data/selfplay_depth400-v24b06_*.pkl` | 20 | 21.9 | 2026-09-07..2026-09-07 | ok |
| `data/selfplay_hf2-v24b06_*.pkl` | 20 | 21.5 | 2026-09-07..2026-09-07 | ok |
| `data/selfplay_k3-hull2-v24b06_*.pkl` | 20 | 21.5 | 2026-09-07..2026-09-07 | ok |
| `data/selfplay_k5w10-v24b06_*.pkl` | 20 | 21.9 | 2026-09-07..2026-09-07 | ok |
| `data/selfplay_smoke-at0_*.pkl` | 1 | 0.9 | 2026-09-07..2026-09-07 | ok |
| `data/selfplay_smoke-at1_*.pkl` | 1 | 0.9 | 2026-09-07..2026-09-07 | ok |
| `data/selfplay_smoke-at2_*.pkl` | 1 | 0.9 | 2026-09-07..2026-09-07 | ok |
| `data/selfplay_smoke-temp2_*.pkl` | 2 | 1.9 | 2026-09-07..2026-09-07 | ok |
| `data/selfplay_smoke-wegb_*.pkl` | 2 | 1.5 | 2026-09-07..2026-09-07 | ok |
| `data/selfplay_smoke-wegb2_*.pkl` | 2 | 1.6 | 2026-09-07..2026-09-07 | ok |
| `data/selfplay_smoke-wegc2_*.pkl` | 2 | 1.9 | 2026-09-07..2026-09-07 | ok |
| `data/selfplay_smokeC_*.pkl` | 2 | 1.9 | 2026-09-07..2026-09-07 | ok |
| `data/selfplay_tempA-tau0_*.pkl` | 20 | 18.3 | 2026-09-07..2026-09-07 | ok |
| `data/selfplay_tempB-tau12_*.pkl` | 20 | 19.2 | 2026-09-07..2026-09-07 | ok |
| `data/selfplay_tempC-tau30_*.pkl` | 20 | 19.0 | 2026-09-07..2026-09-07 | ok |
| `data/selfplay_tempD-tau1_*.pkl` | 20 | 19.7 | 2026-09-07..2026-09-07 | ok |
| `data/selfplay_v24-b07-policy_*.pkl` | 400 | 394.3 | 2026-09-07..2026-09-07 | ok |
| `data/selfplay_v24-b07-value-excursion_*.pkl` | 201 | 168.3 | 2026-09-07..2026-09-08 | ok |
| `data/selfplay_v24-b07-value-excursion2_*.pkl` | 201 | 168.2 | 2026-09-08..2026-09-08 | ok |
| `data/selfplay_v24-b07-value-tempc_*.pkl` | 400 | 379.8 | 2026-09-08..2026-09-08 | ok |
| `data/selfplay_v25-b01-policy_*.pkl` | 400 | 391.9 | 2026-09-09..2026-09-09 | ok |
| `data/selfplay_v25-b01-value-excursion_*.pkl` | 401 | 330.7 | 2026-09-09..2026-09-09 | ok |
| `data/selfplay_v25-b01-value-tempc_*.pkl` | 400 | 370.4 | 2026-09-09..2026-09-09 | ok |
| `data/selfplay_v26-b01-policy_*.pkl` | 400 | 390.3 | 2026-09-09..2026-09-10 | ok |
| `data/selfplay_v26-b01-value-excursion_*.pkl` | 401 | 330.0 | 2026-09-10..2026-09-10 | ok |
| `data/selfplay_v26-b01-value-tempc_*.pkl` | 400 | 367.1 | 2026-09-10..2026-09-10 | ok |
| `data/selfplay_v27-b01-policy_*.pkl` | 400 | 406.4 | 2026-09-10..2026-09-11 | ok |
| `data/selfplay_v27-b01-value-excursion_*.pkl` | 401 | 341.8 | 2026-09-11..2026-09-11 | ok |
| `data/selfplay_v27-b01-value-tempc_*.pkl` | 400 | 378.5 | 2026-09-11..2026-09-11 | ok |
| `data/selfplay_c2-v28b01-off_*.pkl` | 20 | 22.9 | 2026-09-12..2026-09-12 | ok |
| `data/selfplay_c2-v28b01-on_*.pkl` | 20 | 23.5 | 2026-09-12..2026-09-12 | ok |
| `data/selfplay_c2-v28b02-jokerfeld_*.pkl` | 20 | 23.1 | 2026-09-12..2026-09-12 | ok |
| `data/selfplay_c2-v28b02-k3d_*.pkl` | 20 | 23.0 | 2026-09-12..2026-09-12 | ok |
| `data/selfplay_c2-v28b02-off_*.pkl` | 20 | 22.3 | 2026-09-12..2026-09-12 | ok |
| `data/selfplay_c2-v28b02-on_*.pkl` | 20 | 23.1 | 2026-09-12..2026-09-12 | ok |
| `data/selfplay_c2-v28b02-startsearch-hull_*.pkl` | 20 | 24.7 | 2026-09-12..2026-09-12 | ok |
| `data/selfplay_c2-v28b02-startsearch-nohull_*.pkl` | 20 | 24.7 | 2026-09-12..2026-09-12 | ok |
| `data/selfplay_depth100-v28b02_*.pkl` | 20 | 21.8 | 2026-09-13..2026-09-13 | ok |
| `data/selfplay_depth200-v28b02_*.pkl` | 20 | 22.7 | 2026-09-13..2026-09-13 | ok |
| `data/selfplay_depth400-v28b02_*.pkl` | 20 | 23.1 | 2026-09-13..2026-09-13 | ok |
| `data/selfplay_depth600-v28b02_*.pkl` | 20 | 22.9 | 2026-09-13..2026-09-13 | ok |
| `data/selfplay_v28-b02-policy_*.pkl` | 400 | 460.6 | 2026-09-13..2026-09-13 | ok |
| `data/selfplay_v28-b02-value-excursion_*.pkl` | 401 | 393.1 | 2026-09-13..2026-09-14 | ok |
| `data/selfplay_v28-b02-value-tempc_*.pkl` | 400 | 423.9 | 2026-09-13..2026-09-13 | ok |
| `data/selfplay_v29-b11-policy_*.pkl` | 400 | 332.5 | 2026-09-18..2026-09-18 | ok |
| `data/selfplay_v29-b11-probe_*.pkl` | 2 | 1.7 | 2026-09-18..2026-09-18 | ok |
| `data/selfplay_v29-b11-value-tempc_*.pkl` | 400 | 322.5 | 2026-09-18..2026-09-19 | ok |
| `data/selfplay_v29-b11-value-excursion_*.pkl` | 401 | 288.9 | 2026-09-19..2026-09-19 | ok |
| `data/selfplay_v30-b02-policy_*.pkl` | 400 | 333.6 | 2026-09-19..2026-09-20 | ok |
| `data/selfplay_v30-b02-value-excursion_*.pkl` | 401 | 293.4 | 2026-09-20..2026-09-20 | ok |
| `data/selfplay_v30-b02-value-tempc_*.pkl` | 400 | 324.6 | 2026-09-20..2026-09-20 | ok |
| `data/selfplay_v31-b01-policy_*.pkl` | 400 | 337.1 | 2026-09-22..2026-09-22 | ok |
| `data/selfplay_v31-b01-value-excursion_*.pkl` | 401 | 296.6 | 2026-09-22..2026-09-22 | ok |
| `data/selfplay_v31-b01-value-tempc_*.pkl` | 400 | 327.5 | 2026-09-22..2026-09-22 | ok |
| `data/selfplay_v32-b01-policy_*.pkl` | 400 | 334.4 | 2026-09-25..2026-09-25 | ok |
| `data/selfplay_v32-b01-value-tempc-nohull_*.pkl` | 400 | 326.4 | 2026-09-25..2026-09-26 | ok |
| `data/selfplay_v32-b01-value-excursion_*.pkl` | 401 | 292.4 | 2026-09-26..2026-09-26 | ok |
| `data/selfplay_v32-b01-value-wegc_*.pkl` | 400 | 335.0 | 2026-09-26..2026-09-27 | ok |
| `data/probe_e1gate/selfplay_e1gate-off_*.pkl` | 10 | 8.4 | 2026-09-27..2026-09-27 | ok |
| `data/probe_e1gate/selfplay_e1gate-on_*.pkl` | 10 | 8.4 | 2026-09-27..2026-09-27 | ok |
| `data/selfplay_v33-b01-policy_*.pkl` | 400 | 357.3 | 2026-10-01..2026-10-01 | ok |
| `data/selfplay_v33-b01-value-excursion_*.pkl` | 400 | 290.4 | 2026-10-01..2026-10-01 | ok |
| `data/selfplay_v33-b01-value-wegc_*.pkl` | 400 | 357.8 | 2026-10-01..2026-10-01 | ok |
| `data/probe_v34costgate/selfplay_costgate-r5net_*.pkl` | 10 | 9.0 | 2026-10-01..2026-10-01 | ok |
| `data/probe_v34costgate/selfplay_costgate-r5solver_*.pkl` | 10 | 8.4 | 2026-10-01..2026-10-01 | ok |
| `data/probe_v34smoke/selfplay_smoke-v34-policy_*.pkl` | 2 | 1.8 | 2026-10-01..2026-10-01 | ok |
| `data/probe_v34smoke/selfplay_smoke-v34-value-excursion_*.pkl` | 2 | 1.4 | 2026-10-01..2026-10-01 | ok |
| `data/probe_v34smoke/selfplay_smoke-v34-value-wegc_*.pkl` | 2 | 1.8 | 2026-10-01..2026-10-01 | ok |
| `data/probe_r5cost/selfplay_r5sims-100_*.pkl` | 10 | 8.9 | 2026-10-02..2026-10-02 | ok |
| `data/probe_r5cost/selfplay_r5sims-200_*.pkl` | 10 | 9.0 | 2026-10-02..2026-10-02 | ok |
| `data/probe_r5cost/selfplay_r5sims-400_*.pkl` | 10 | 9.0 | 2026-10-02..2026-10-02 | ok |
| `data/probe_r5sims/selfplay_r5sims-100_*.pkl` | 10 | 8.9 | 2026-10-02..2026-10-02 | ok |
| `data/probe_r5sims/selfplay_r5sims-200_*.pkl` | 10 | 9.0 | 2026-10-02..2026-10-02 | ok |
| `data/probe_r5sims/selfplay_r5sims-400_*.pkl` | 10 | 9.0 | 2026-10-02..2026-10-02 | ok |
| `data/probe_r5sims/selfplay_r5sims-800_*.pkl` | 10 | 9.0 | 2026-10-02..2026-10-02 | ok |
| `data/selfplay_v34-b01-value-deviate_*.pkl` | 400 | 356.0 | 2026-10-03..2026-10-03 | ok |
| `data/selfplay_v34-b01-value-excursion_*.pkl` | 400 | 288.9 | 2026-10-03..2026-10-03 | ok |
| `data/probe_asym/selfplay_probe-v35-policy_*.pkl` | 10 | 9.0 | 2026-10-03..2026-10-03 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-aggr-e01_*.pkl` | 10 | 9.0 | 2026-10-03..2026-10-03 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-aggr-e02_*.pkl` | 10 | 9.0 | 2026-10-03..2026-10-03 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-aggr-e04_*.pkl` | 10 | 9.0 | 2026-10-03..2026-10-03 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-aggr-l0_*.pkl` | 10 | 9.1 | 2026-10-03..2026-10-03 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-aggr-l05_*.pkl` | 10 | 9.1 | 2026-10-03..2026-10-03 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-aggr-l1_*.pkl` | 10 | 9.1 | 2026-10-03..2026-10-03 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-aggr-l2_*.pkl` | 10 | 9.1 | 2026-10-03..2026-10-03 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-dice_*.pkl` | 10 | 9.3 | 2026-10-03..2026-10-03 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-dice-r1_*.pkl` | 10 | 9.0 | 2026-10-03..2026-10-04 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-dice-src4_*.pkl` | 10 | 9.0 | 2026-10-03..2026-10-03 | ok |
| `data/probe_asym_rep/selfplay_probe-v35-policy_*.pkl` | 10 | 9.0 | 2026-10-03..2026-10-03 | ok |
| `data/probe_asym_rep/selfplay_probe-v35-policy-dice-src4_*.pkl` | 10 | 9.0 | 2026-10-03..2026-10-03 | ok |
| `data/probe_v35smoke/selfplay_smoke-v35-value-deviate_*.pkl` | 2 | 1.8 | 2026-10-03..2026-10-03 | ok |
| `data/probe_v35smoke/selfplay_smoke-v35-value-excursion_*.pkl` | 2 | 1.4 | 2026-10-03..2026-10-03 | ok |
| `data/selfplay_v34-b01-policy-dice-v2-r1_*.pkl` | 200 | 178.9 | 2026-10-04..2026-10-04 | ok |
| `data/selfplay_v34-b01-policy-s100_*.pkl` | 100 | 89.4 | 2026-10-04..2026-10-04 | ok |
| `data/exploiter/selfplay_x35-e00-cycle_*.pkl` | 100 | 89.6 | 2026-10-04..2026-10-04 | ok |
| `data/exploiter/selfplay_x35-e01-cycle_*.pkl` | 100 | 90.3 | 2026-10-04..2026-10-04 | ok |
| `data/exploiter/selfplay_x35-e02-cycle_*.pkl` | 100 | 90.3 | 2026-10-04..2026-10-04 | ok |
| `data/exploiter/train_x35-e01/selfplay_x35-e00-cycle_*.pkl` | 100 | 50.4 | 2026-10-04..2026-10-04 | ok |
| `data/exploiter/train_x35-e02/selfplay_x35-e01-cycle_*.pkl` | 100 | 50.8 | 2026-10-04..2026-10-04 | ok |
| `data/exploiter/train_x35-e03/selfplay_x35-e02-cycle_*.pkl` | 100 | 50.5 | 2026-10-04..2026-10-04 | ok |
| `data/exploiter_smoke/selfplay_x35-smoke_*.pkl` | 1 | 0.9 | 2026-10-04..2026-10-04 | ok |
| `data/exploiter_smoke/selfplay_x35-smoke-ref_*.pkl` | 1 | 0.9 | 2026-10-04..2026-10-04 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-aggrb-e01_*.pkl` | 10 | 9.1 | 2026-10-04..2026-10-04 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-aggrb-e02_*.pkl` | 10 | 9.1 | 2026-10-04..2026-10-04 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-aggrb-e04_*.pkl` | 10 | 9.0 | 2026-10-04..2026-10-04 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-dice-r2_*.pkl` | 10 | 8.9 | 2026-10-04..2026-10-04 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-dice-v2-r1_*.pkl` | 40 | 35.8 | 2026-10-04..2026-10-04 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-dice-v2-r2_*.pkl` | 40 | 35.5 | 2026-10-04..2026-10-04 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-m2_*.pkl` | 20 | 17.9 | 2026-10-04..2026-10-04 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-m2-400g_*.pkl` | 40 | 35.6 | 2026-10-04..2026-10-04 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-s400_*.pkl` | 10 | 9.3 | 2026-10-04..2026-10-04 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-s400-m2_*.pkl` | 10 | 9.5 | 2026-10-04..2026-10-04 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-s400-m2-b_*.pkl` | 30 | 28.4 | 2026-10-04..2026-10-04 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-tb1_*.pkl` | 20 | 18.0 | 2026-10-04..2026-10-04 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-tb2_*.pkl` | 20 | 17.8 | 2026-10-04..2026-10-04 | ok |
| `data/probe_asym/selfplay_probe-v35-policy-vs-v32_*.pkl` | 20 | 18.2 | 2026-10-04..2026-10-04 | ok |
| `data/probe_v35sockel_smoke/selfplay_v34-b01-policy-dice-v2-r1_*.pkl` | 1 | 0.9 | 2026-10-04..2026-10-04 | ok |
| `data/probe_v35sockel_smoke/selfplay_v34-b01-policy-s100_*.pkl` | 1 | 0.9 | 2026-10-04..2026-10-04 | ok |
| `data/probe_v35b02_smoke/selfplay_smoke-v35b02-policy-dice-v2-r1-s400_*.pkl` | 1 | 1.0 | 2026-10-05..2026-10-05 | ok |
| `data/probe_v35b02_smoke/selfplay_smoke-v35b02-policy-s400_*.pkl` | 1 | 1.0 | 2026-10-05..2026-10-05 | ok |
| `data/probe_v35b02_smoke/selfplay_smoke-v35b02-value-deviate-s400_*.pkl` | 1 | 1.0 | 2026-10-05..2026-10-05 | ok |
| `data/probe_v35b02_smoke/selfplay_smoke-v35b02-value-excursion-s400_*.pkl` | 2 | 1.6 | 2026-10-05..2026-10-05 | ok |
| `data/probe_v35b02_smoke_run1_0004/selfplay_smoke-v35b02-policy-dice-v2-r1-s400_*.pkl` | 1 | 1.0 | 2026-10-05..2026-10-05 | ok |
| `data/probe_v35b02_smoke_run1_0004/selfplay_smoke-v35b02-policy-s400_*.pkl` | 1 | 1.0 | 2026-10-05..2026-10-05 | ok |
| `data/probe_v35b02_smoke_run1_0004/selfplay_smoke-v35b02-value-deviate-s400_*.pkl` | 1 | 1.0 | 2026-10-05..2026-10-05 | ok |
| `data/probe_v35b02_smoke_run1_0004/selfplay_smoke-v35b02-value-excursion-s400_*.pkl` | 2 | 1.6 | 2026-10-05..2026-10-05 | ok |
| `data/probe_v35b09_smoke/selfplay_smoke-v35b09-policy-s400-vol_*.pkl` | 1 | 1.0 | 2026-10-07..2026-10-07 | ok |
| `evaluations/artifacts/tract_upgrade_repro/t021/selfplay_tractref_t021_*.pkl` | 1 | 1.0 | 2026-11-22..2026-11-22 | ok |
| `evaluations/artifacts/tract_upgrade_repro/t023/selfplay_tractref_t023_*.pkl` | 1 | 0.9 | 2026-11-22..2026-11-22 | ok |

**Herausgenommen:** 6 Zeilen `models/frozen_heuristics/*/golden_probe/selfplay_probe_*.pkl`. Sie liegen noch im Baum und sind Fixtures der eingefrorenen Heuristik-Anker (Anker-Invarianz); nie loeschen. Die Summen oben enthalten sie noch (zusammen unter 3 MiB).

## A-Pruefung der Verbraucher (gegrept 2026-12-22)

Methode: Dateiname-Treffer `selfplay_<Klasse>` (Klasse folgt kein Namenszeichen) in 9.337 Textdateien des Baums (ohne `archive/`, Dashboard, diese Liste, `target`, `build`, `dist`, Dateien > 30 MB). **Nur Namen gesucht**: ein Treffer in Code kann ein Docstring-Beispiel sein, ein Nicht-Treffer schliesst ein Muster-Glob (`selfplay_v2*`) oder eine Verzeichnis-Glob-Nutzung nicht aus (ungeprueft, Annahme: Verbraucher nennen Klassen beim Namen).

### A-0 Null Treffer (kein Verbraucher gefunden): 82 Klassen, 960 Dateien, 0.9 GiB roh

Muster: `data/onpolicy_v22-b05/selfplay_dagger-b04_*.pkl`, `data/onpolicy_v22-b06/selfplay_dagger-b05_*.pkl`, `data/selfplay_tor2a-v22b05_*.pkl`, `data/selfplay_p3s0-b01-calb05_*.pkl`, `data/selfplay_p3s0-b01-calb20_*.pkl`, `data/selfplay_p3s0-b01-pw01_*.pkl`, `data/selfplay_p3s0-b01-s100_*.pkl`, `data/selfplay_paritycheck-alt_*.pkl`, `data/selfplay_paritycheck-cscale_*.pkl`, `data/selfplay_tor2a-k3p02-v23b01_*.pkl`, `data/selfplay_tor2a-k3p05-v23b01_*.pkl`, `data/selfplay_tor2a-k3p10-v23b01_*.pkl`, `data/selfplay_tor2a-k3s01-v23b01_*.pkl`, `data/selfplay_tor2a-k3s02-v23b01_*.pkl`, `data/selfplay_tor2a-k3t05-v23b01_*.pkl`, `data/selfplay_tor2a-k3t10-v23b01_*.pkl`, `data/selfplay_tor2a-k3o05-v23b01_*.pkl`, `data/selfplay_tor2a-k3o10-v23b01_*.pkl`, `data/selfplay_tor2a-k3r05-v23b01_*.pkl`, `data/selfplay_tor2a-k3r10-v23b01_*.pkl`, `data/selfplay_tor2a-k3v05-v23b01_*.pkl`, `data/selfplay_tor2a-k3v10-v23b01_*.pkl`, `data/selfplay_tor2a-v24b04_*.pkl`, `data/selfplay_tor2a-v24b04nk_*.pkl`, `data/selfplay_depth100-v24b06_*.pkl`, `data/selfplay_depth250-v24b06_*.pkl`, `data/selfplay_depth400-v24b06_*.pkl`, `data/selfplay_smoke-at0_*.pkl`, `data/selfplay_smoke-at1_*.pkl`, `data/selfplay_smoke-at2_*.pkl`, `data/selfplay_smoke-temp2_*.pkl`, `data/selfplay_smoke-wegb_*.pkl`, `data/selfplay_smoke-wegb2_*.pkl`, `data/selfplay_smoke-wegc2_*.pkl`, `data/selfplay_smokeC_*.pkl`, `data/selfplay_tempD-tau1_*.pkl`, `data/selfplay_c2-v28b01-off_*.pkl`, `data/selfplay_c2-v28b02-off_*.pkl`, `data/probe_e1gate/selfplay_e1gate-off_*.pkl`, `data/probe_e1gate/selfplay_e1gate-on_*.pkl`, `data/probe_v34costgate/selfplay_costgate-r5net_*.pkl`, `data/probe_v34costgate/selfplay_costgate-r5solver_*.pkl`, `data/probe_v34smoke/selfplay_smoke-v34-policy_*.pkl`, `data/probe_v34smoke/selfplay_smoke-v34-value-excursion_*.pkl`, `data/probe_v34smoke/selfplay_smoke-v34-value-wegc_*.pkl`, `data/probe_r5cost/selfplay_r5sims-100_*.pkl`, `data/probe_r5cost/selfplay_r5sims-200_*.pkl`, `data/probe_r5cost/selfplay_r5sims-400_*.pkl`, `data/probe_r5sims/selfplay_r5sims-100_*.pkl`, `data/probe_r5sims/selfplay_r5sims-200_*.pkl`, `data/probe_r5sims/selfplay_r5sims-400_*.pkl`, `data/probe_r5sims/selfplay_r5sims-800_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-aggr-e01_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-aggr-e02_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-aggr-e04_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-aggr-l0_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-aggr-l05_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-aggr-l1_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-aggr-l2_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-dice_*.pkl`, `data/probe_v35smoke/selfplay_smoke-v35-value-deviate_*.pkl`, `data/probe_v35smoke/selfplay_smoke-v35-value-excursion_*.pkl`, `data/exploiter_smoke/selfplay_x35-smoke_*.pkl`, `data/exploiter_smoke/selfplay_x35-smoke-ref_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-aggrb-e01_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-aggrb-e02_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-aggrb-e04_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-m2_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-s400-m2_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-s400-m2-b_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-tb1_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-tb2_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-vs-v32_*.pkl`, `data/probe_v35b02_smoke/selfplay_smoke-v35b02-policy-dice-v2-r1-s400_*.pkl`, `data/probe_v35b02_smoke/selfplay_smoke-v35b02-policy-s400_*.pkl`, `data/probe_v35b02_smoke/selfplay_smoke-v35b02-value-deviate-s400_*.pkl`, `data/probe_v35b02_smoke/selfplay_smoke-v35b02-value-excursion-s400_*.pkl`, `data/probe_v35b02_smoke_run1_0004/selfplay_smoke-v35b02-policy-dice-v2-r1-s400_*.pkl`, `data/probe_v35b02_smoke_run1_0004/selfplay_smoke-v35b02-policy-s400_*.pkl`, `data/probe_v35b02_smoke_run1_0004/selfplay_smoke-v35b02-value-deviate-s400_*.pkl`, `data/probe_v35b02_smoke_run1_0004/selfplay_smoke-v35b02-value-excursion-s400_*.pkl`, `data/probe_v35b09_smoke/selfplay_smoke-v35b09-policy-s400-vol_*.pkl`

### A-1 nur in Ergebnis-Artefakten/Logs erwaehnt: 45 Klassen, 852 Dateien, 0.9 GiB roh

Muster: `data/selfplay_tor2a-k1c02-v23b01_*.pkl`, `data/selfplay_tor2a-k3b-v23b01_*.pkl`, `data/selfplay_tor2a-k3st-v23b01_*.pkl`, `data/selfplay_tor2a-v23b07_*.pkl`, `data/selfplay_pilot24-policy_*.pkl`, `data/selfplay_tor2a-k3tv-v23b01_*.pkl`, `data/selfplay_tor2a-v24b01_*.pkl`, `data/selfplay_tor2a-v24b01c05_*.pkl`, `data/selfplay_tor2a-v24b01nk_*.pkl`, `data/selfplay_tor2a-v24b02_*.pkl`, `data/selfplay_k3-f05-v24b06_*.pkl`, `data/selfplay_k3-f10-v24b06_*.pkl`, `data/selfplay_k3-p2-v24b06_*.pkl`, `data/selfplay_k3-p2f10-v24b06_*.pkl`, `data/selfplay_tor2a-v24b03_*.pkl`, `data/selfplay_tor2a-v24b03nk_*.pkl`, `data/selfplay_tor2a-v24b05_*.pkl`, `data/selfplay_tor2a-v24b05nk_*.pkl`, `data/selfplay_tor2a-v24b06_*.pkl`, `data/selfplay_tor2a-v24b06nk_*.pkl`, `data/selfplay_k3-hull2-v24b06_*.pkl`, `data/selfplay_tempA-tau0_*.pkl`, `data/selfplay_tempB-tau12_*.pkl`, `data/selfplay_tempC-tau30_*.pkl`, `data/selfplay_c2-v28b01-on_*.pkl`, `data/selfplay_c2-v28b02-jokerfeld_*.pkl`, `data/selfplay_c2-v28b02-k3d_*.pkl`, `data/selfplay_c2-v28b02-on_*.pkl`, `data/selfplay_c2-v28b02-startsearch-hull_*.pkl`, `data/selfplay_c2-v28b02-startsearch-nohull_*.pkl`, `data/selfplay_depth200-v28b02_*.pkl`, `data/selfplay_depth400-v28b02_*.pkl`, `data/selfplay_depth600-v28b02_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-dice-r1_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-dice-src4_*.pkl`, `data/probe_asym_rep/selfplay_probe-v35-policy_*.pkl`, `data/probe_asym_rep/selfplay_probe-v35-policy-dice-src4_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-dice-r2_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-dice-v2-r1_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-dice-v2-r2_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-m2-400g_*.pkl`, `data/probe_asym/selfplay_probe-v35-policy-s400_*.pkl`, `evaluations/artifacts/tract_upgrade_repro/t021/selfplay_tractref_t021_*.pkl`, `evaluations/artifacts/tract_upgrade_repro/t023/selfplay_tractref_t023_*.pkl`

### A-2 nur Provenienz: Fenster-/Manifestlisten (`data/window_*.txt`, `data/manifest_*`), Docs, Preregs: 55 Klassen, 15400 Dateien, 13.3 GiB roh

Muster: `data/selfplay_v22-b05-value-argmax_*.pkl`, `data/selfplay_tor2a-v23b01_*.pkl`, `data/selfplay_v22-b05-value-sampled_*.pkl`, `data/relabeled_v23/selfplay_v22-b05relab-policy_*.pkl`, `data/selfplay_cscale036-b01_*.pkl`, `data/selfplay_frozenv3-b01_*.pkl`, `data/selfplay_s4states-v23b01_*.pkl`, `data/selfplay_tor2a-v23b06_*.pkl`, `data/selfplay_pilot24-value-argmax_*.pkl`, `data/selfplay_pilot24k3p-value-argmax_*.pkl`, `data/selfplay_tor2a-k3p20-v23b01_*.pkl`, `data/selfplay_v23-b01-policy_*.pkl`, `data/selfplay_v23-b01-value-argmax_*.pkl`, `data/selfplay_tor2a-v24b02nk_*.pkl`, `data/selfplay_v23-b01-seedvalue_*.pkl`, `data/selfplay_v23-b01-value-sampled_*.pkl`, `data/selfplay_hf2-v24b06_*.pkl`, `data/selfplay_k5w10-v24b06_*.pkl`, `data/selfplay_v24-b07-policy_*.pkl`, `data/selfplay_v24-b07-value-excursion_*.pkl`, `data/selfplay_v24-b07-value-excursion2_*.pkl`, `data/selfplay_v24-b07-value-tempc_*.pkl`, `data/selfplay_v25-b01-policy_*.pkl`, `data/selfplay_v25-b01-value-excursion_*.pkl`, `data/selfplay_v25-b01-value-tempc_*.pkl`, `data/selfplay_v26-b01-policy_*.pkl`, `data/selfplay_v26-b01-value-excursion_*.pkl`, `data/selfplay_v26-b01-value-tempc_*.pkl`, `data/selfplay_v27-b01-value-excursion_*.pkl`, `data/selfplay_v27-b01-value-tempc_*.pkl`, `data/selfplay_depth100-v28b02_*.pkl`, `data/selfplay_v28-b02-value-excursion_*.pkl`, `data/selfplay_v28-b02-value-tempc_*.pkl`, `data/selfplay_v29-b11-policy_*.pkl`, `data/selfplay_v29-b11-value-tempc_*.pkl`, `data/selfplay_v29-b11-value-excursion_*.pkl`, `data/selfplay_v30-b02-policy_*.pkl`, `data/selfplay_v30-b02-value-excursion_*.pkl`, `data/selfplay_v30-b02-value-tempc_*.pkl`, `data/selfplay_v31-b01-policy_*.pkl`, `data/selfplay_v31-b01-value-excursion_*.pkl`, `data/selfplay_v31-b01-value-tempc_*.pkl`, `data/selfplay_v32-b01-policy_*.pkl`, `data/selfplay_v32-b01-value-tempc-nohull_*.pkl`, `data/selfplay_v32-b01-value-excursion_*.pkl`, `data/selfplay_v32-b01-value-wegc_*.pkl`, `data/selfplay_v33-b01-policy_*.pkl`, `data/selfplay_v33-b01-value-excursion_*.pkl`, `data/selfplay_v33-b01-value-wegc_*.pkl`, `data/selfplay_v34-b01-value-deviate_*.pkl`, `data/selfplay_v34-b01-value-excursion_*.pkl`, `data/selfplay_v34-b01-policy-dice-v2-r1_*.pkl`, `data/selfplay_v34-b01-policy-s100_*.pkl`, `data/probe_v35sockel_smoke/selfplay_v34-b01-policy-dice-v2-r1_*.pkl`, `data/probe_v35sockel_smoke/selfplay_v34-b01-policy-s100_*.pkl`

### A-3 Treffer in Code oder Trainings-Manifesten, einzeln pruefen: 12 Klassen, 2002 Dateien, 2.5 GiB roh

- `data/selfplay_v22-b05-policy_*.pkl`: code: `tools/corpus_sanity_check.py`, `tools/relabel_drafts_with_net.py`
- `data/relabeled_v23_deep/selfplay_v22-b05deep-policy_*.pkl`: code: `tools/relabel_drafts_with_net.py`
- `data/selfplay_v22-b05deep-policy_*.pkl`: code: `tools/relabel_drafts_with_net.py`
- `data/selfplay_v27-b01-policy_*.pkl`: code: `tools/tests/test_cache_doctor.py`
- `data/selfplay_v28-b02-policy_*.pkl`: code: `tools/tests/test_cache_doctor.py`
- `data/selfplay_v29-b11-probe_*.pkl`: code: `tools/checkpoint_val_eval.py`; modelmanifest: `models/entity_margin_booked.recipe.json`, `models/entity_margin_lamvar.recipe.json`, `models/entity_margin_m1.recipe.json`
- `data/exploiter/selfplay_x35-e00-cycle_*.pkl`: modelmanifest: `models/manifest_train_x35-e01_20261004_031609.json`
- `data/exploiter/selfplay_x35-e01-cycle_*.pkl`: modelmanifest: `models/manifest_train_x35-e02_20261004_051057.json`
- `data/exploiter/selfplay_x35-e02-cycle_*.pkl`: modelmanifest: `models/manifest_train_x35-e03_20261004_070422.json`
- `data/exploiter/train_x35-e01/selfplay_x35-e00-cycle_*.pkl`: modelmanifest: `models/manifest_train_x35-e01_20261004_031609.json`
- `data/exploiter/train_x35-e02/selfplay_x35-e01-cycle_*.pkl`: modelmanifest: `models/manifest_train_x35-e02_20261004_051057.json`
- `data/exploiter/train_x35-e03/selfplay_x35-e02-cycle_*.pkl`: modelmanifest: `models/manifest_train_x35-e03_20261004_070422.json`

Die Code-Treffer sind laut Dateinamen Hilfswerkzeuge/Tests (`corpus_sanity_check`, `relabel_drafts_with_net`, `test_cache_doctor`, `checkpoint_val_eval`), nicht gelesen. Die x35-Zeilen sind Trainings-Manifeste des Exploiter-Zyklus (Herkunftsbeleg). `v29-b11-probe` taucht in den `entity_margin_*.recipe.json` auf (nicht gelesen, ob als Eingabe).

**A-3 gelesen (2026-12-22), Befund je Treffer:**

- `v29-b11-probe`: steht in `MOSAIC_DATA_EXCLUDE` (`models/entity_margin_m1.recipe.json:25`, `tools/checkpoint_val_eval.py:98`), ist also AUSGESCHLOSSEN, keine Eingabe. Loeschen unkritisch (der Ausschluss ins Leere schadet nicht).
- `v27-b01-policy`, `v28-b02-policy`: `tools/tests/test_cache_doctor.py:53-54` baut nur Dateinamen als Strings in einem tmp-Baum (`:22`, `:106`), kein Zugriff auf echte Korpora. Loeschen unkritisch.
- `v22-b05-policy`, `v22-b05deep-policy`: Standardmuster/Praefixe von `tools/relabel_drafts_with_net.py:54,55,134` und Beispiele in `tools/corpus_sanity_check.py`. Der Relabel-Schritt v22->v23 ist erledigt; nur ein Neulauf braucht die Dateien. Loeschen unkritisch, ausser jemand will die v23-Relabel-Kette reproduzieren.
- `x35-e00/e01/e02-cycle` (6 Muster): `models/manifest_train_x35-e01..e03_*.json` tragen sie als `val_pool` bzw. Datei-Praefix, also als Herkunftsbeleg der Exploiter-Trainings. Die Manifeste bleiben lesbar, die Trainings waeren ohne die Korpora nicht wiederholbar. Entscheid des Nutzers, ob Exploiter-Linie abgeschlossen ist (ungeprueft).

Damit ist A-3 kein harter Verbraucher: kein Treffer liest die Dateien zur Laufzeit.

Hinweis zu A-2: die `data/window_*.txt` selbst liegen im Baum und zaehlen als Herkunft der Trainingsfenster; nach dem Loeschen der Korpora zeigen sie ins Leere. Das ist fuer reines Nachlesen egal, fuer ein Nachtrainieren der Champions v25..v35 nicht.

**Nutzer-Entscheid 2026-12-22: A-2 (Provenienz, Nachtrainieren der Champions v25 bis v35) wird nicht gebraucht.** Exclude-Datei fuer `restic rewrite`: `docs/pre_entity_selfplay_exclude.txt` (186 Muster, 18612 Dateien, 17.2 GiB roh) = A-0, A-1, A-2 und die unkritischen A-3-Klassen; NICHT darin: x35-Exploiter (6 Muster, Nutzer-Entscheid offen), A2 (holdout, hv2), Teil B, golden_probe. Nicht ausgefuehrt, kein `--dry-run` gelaufen.

**Dry-run 2026-12-22** (`restic rewrite --dry-run --exclude-file ...`, Exit 0): 170 Snapshots geprueft, **76 wuerden veraendert** (alle Tagesstaende von Aug bis 28.11. plus `1a36470f`-Reihe), unveraendert: der Tagesstand 02bffcc0 (20.12., enthaelt keine Treffer mehr) und alle Nur-`models`-Snapshots. Das Muster trifft also auf den Windows-Pfaden. Der Dry-run nennt keine Bytes; die frei werdende Repo-Groesse ist weiter ungemessen.

## A2. Aus A herausgenommen wegen lebender Verbraucher (gegrept 2026-12-22, beide Gruppen fehlen im Baum, nur restic)

- `data/holdout/selfplay_hold_*` (Referenzsatz, 300 Dateien): `tools/probes/row_preference_probe.py:267` liest `selfplay_hold_heur_*`; ca. 12 Preregs berufen sich auf den Satz (u.a. `PREREG_score_correlation.md:122`, `PREREG_ownership_coupling.md:466`); `docs/promotion_checklist.md:143` nennt ihn als Kandidat; `evaluations/cleanup_proposal_restic_legacy.md:52` hatte ihn bewusst behalten. Loeschen macht diese Belege nicht mehr reproduzierbar.
- `data/selfplay_hv2_*` (2.400 Dateien): Standardmuster in `tools/generate_carrier_manifest.py:72` und `tools/probes/corpus_column_outcome_symmetry_probe.py:220`; `docs/generation_naming.md:66`, `engine/py/neural_net.py:1462`, Manifeste v22-b05/b06 (`data_exclude`) und `cleanup_proposal_turnover_v26.md:52` (Traeger-Korpus) verweisen darauf.

| Muster | Dateien | MiB |
| --- | --- | --- |
| `data/holdout/selfplay_hold_a_*.pkl` | 100 | 1610.2 |
| `data/holdout/selfplay_hold_heur_*.pkl` | 50 | 697.5 |
| `data/holdout/selfplay_hold_k1_*.pkl` | 50 | 690.7 |
| `data/holdout/selfplay_hold_k2_*.pkl` | 50 | 646.0 |
| `data/holdout/selfplay_hold_k5_*.pkl` | 50 | 624.4 |
| `data/selfplay_hv2_*.pkl` | 2400 | 934.1 |

Empfehlung: behalten, bis der Nutzer die Verbraucher bewusst aufgibt.

## B. Zurueckgestellt: b16-Fenster (Trainingsmaterial des Champions, Inventar 3.3 = N) (2001 Dateien, 1.8 GiB roh)

Ohne diese Dateien ist b16 nicht nachtrainierbar. Nur mit ausdruecklicher Zusatzfreigabe loeschen.

| Muster | Dateien | MiB | mtime | Muster-Probe |
| --- | --- | --- | --- | --- |
| `data/selfplay_v34-b01-policy_*.pkl` | 100 | 94.5 | 2026-10-04..2026-10-04 | ok |
| `data/probe_v35sockel_smoke/selfplay_v34-b01-policy_*.pkl` | 1 | 1.0 | 2026-10-04..2026-10-04 | ok |
| `data/selfplay_v34-b01-policy-dice-v2-r1-s400_*.pkl` | 200 | 188.9 | 2026-10-05..2026-10-05 | ok |
| `data/selfplay_v34-b01-policy-s400_*.pkl` | 100 | 94.7 | 2026-10-05..2026-10-05 | ok |
| `data/selfplay_v34-b01-value-deviate-s400_*.pkl` | 400 | 379.1 | 2026-10-05..2026-10-05 | ok |
| `data/selfplay_v34-b01-value-excursion-s400_*.pkl` | 400 | 306.9 | 2026-10-05..2026-10-05 | ok |
| `data/selfplay_v34-b01-policy-s400-vol_*.pkl` | 400 | 379.1 | 2026-10-07..2026-10-07 | ok |
| `data/selfplay_v35-b16-policy-s400_*.pkl` | 400 | 391.1 | 2026-11-22..2026-11-22 | ok |

## Ablauf (nicht ausgefuehrt)

1. Vorher `restic check` und Rueckholprobe einer Datei je Klasse aus dem aeltesten Snapshot.
2. Exclude-Datei aus Abschnitt A bauen (ein Muster je Zeile), `restic rewrite --exclude-file <datei> --dry-run`.
3. Nach Freigabe ohne `--dry-run`, dann `restic forget --prune` der alten Snapshots. Das ist unumkehrbar.
