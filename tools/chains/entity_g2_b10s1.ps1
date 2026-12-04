# g2-b10s1: Verfahren von g2-b10 auf g2-b01s1, danach Offline-Vergleich und Arena gegen das A1-Netz g2-b01s1
# (PREREG_entity_g2_value_head_retrain.md par.2-3, Absaetze "Bau g2-b10s1 und Arena" und "2x2-Diagnose"). Auf s1 fallen
# Policy- und Brier-Minimum beide auf Epoche 2: gleicher Rumpf wie A1, neuer Hauptkopf und neue Bloecke R1-R4.
# Arena GESPIEGELT wie bei g2-b10s2: A = Bestand (g2-b01s1), SPRT prueft "A besser", gleicher Arena-Seed.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
function Assert-Ok($what) { if ($LASTEXITCODE -ne 0) { throw "$what fehlgeschlagen ($LASTEXITCODE)" } }
$seed = 20263101
$out = "evaluations/artifacts/paired_g2-b01s1_vs_g2-b10s1_s$seed.json"
Write-Host "=== $(Get-Date -Format s) Bau g2-b10s1"
python -X utf8 -u tools/probes/round_block_probe.py --checkpoint models/alphazero_g2-b01s1_p_ep2.pth --recipe models/entity_g2_train.recipe.json --recipe-class base --train-list data/window_entity_g2_train.txt --val-list data/window_entity_g1_k12_val.txt --retrain-main-head --main-head-init checkpoint --seed 1 --out evaluations/artifacts/round_block_probe_g2-b10s1.json --save-checkpoint models/alphazero_g2-b10s1.pth --save-version g2-b10s1 --device cuda
Assert-Ok "Sonde"
python -X utf8 export_onnx.py --version g2-b10s1 --margin-leaf-mode eu
Assert-Ok "Export"
$env:MOSAIC_ENTITY_NATIVE = "1"
python -X utf8 -u tools/probes/entity_native_margin_parity.py --checkpoints models/alphazero_g2-b10s1.pth --out evaluations/artifacts/entity_native_margin_parity_g2-b10s1.json
Assert-Ok "Paritaet"
Write-Host "=== $(Get-Date -Format s) Offline-Vergleich gegen das A1-Netz g2-b01s1"
python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints models/alphazero_g2-b01s1.pth models/alphazero_g2-b10s1.pth --val-list data/window_entity_g1_k12_val.txt --train-manifest tools/chains/entity_g2_tessa_val_eval_env.json --device cuda --out evaluations/artifacts/b10s1_vs_a1_tessa_eval.json
Assert-Ok "Val-Auswertung"
python -X utf8 tools/probes/dose_curve_pairs.py --artifact evaluations/artifacts/b10s1_vs_a1_tessa_eval.json --check-half --pairs g2-b01s1:g2-b10s1 --out evaluations/artifacts/b10s1_vs_a1_pairs_checkhalf.json
Assert-Ok "Paare Pruefhaelfte"
python -X utf8 tools/probes/dose_curve_pairs.py --artifact evaluations/artifacts/b10s1_vs_a1_tessa_eval.json --pairs g2-b01s1:g2-b10s1 --out evaluations/artifacts/b10s1_vs_a1_pairs_all.json
Assert-Ok "Paare alle"
Write-Host "=== $(Get-Date -Format s) Start Arena g2-b01s1 gegen g2-b10s1, Seed $seed"
python -X utf8 -u tools/paired_gating.py --model-a models/alphazero_g2-b01s1_leafeu.onnx --model-b models/alphazero_g2-b10s1_leafeu.onnx --name-a g2-b01s1 --name-b g2-b10s1 --spec-a models/g2-b01s1.spec.json --spec-b models/g2-b10s1.spec.json --sims 400 --c-puct 1.5 --block-size 5 --max-pairs 200 --h1 0.65 --seed $seed --threads 10 --log-games --out $out
Assert-Ok "Arena"
python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "evaluations/artifacts/arena_columns_b10s1_s$seed.json"
python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "evaluations/artifacts/plate_points_b10s1_s$seed.json"
Write-Host "=== $(Get-Date -Format s) Kette fertig"
