# 1) Staerkearena Tessa @400 gegen @100 (PREREG_entity_g2_window.md par.4c)
# 2) danach M3 mit Kandidaten-Seed 2 (PREREG_entity_value_target.md par.10.37)
$ErrorActionPreference = "Stop"
Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start Staerkearena Tessa @400 gegen @100"
$env:MOSAIC_STACK_DRAW_RESEARCH = "1"
$env:MOSAIC_SINGLE_PASS_OTHER_VAL = "1"
$env:MOSAIC_R5_NET_SOLVER = "0"
python -X utf8 -u tools/paired_gating.py --model-a models/alphazero_v35-b16_brierbest.onnx --model-b models/alphazero_v35-b16_brierbest.onnx --name-a tessa_s400 --name-b tessa_s100 --spec-a models/v35_generation.spec.json --spec-b models/v35_generation.spec.json --sims-a 400 --sims-b 100 --c-puct 1.5 --block-size 5 --max-pairs 100 --h1 0.65 --seed 20268200 --threads 10 --log-games --out evaluations/artifacts/paired_tessa_s400_vs_s100_s20268200.json
if ($LASTEXITCODE -ne 0) { throw "Staerkearena fehlgeschlagen ($LASTEXITCODE)" }
Remove-Item Env:MOSAIC_STACK_DRAW_RESEARCH, Env:MOSAIC_SINGLE_PASS_OTHER_VAL, Env:MOSAIC_R5_NET_SOLVER
Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Ende Staerkearena, Start M3"
& "$PSScriptRoot\entity_m3_arena.ps1" -CandidateSeed 2
