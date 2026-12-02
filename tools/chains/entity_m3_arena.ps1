# Ast M, Stufe M3 (PREREG_entity_value_target.md par.10.37): gespiegelte Arena nach Stammdatei par.7a.
# Seite A = Referenz g1 (WDL) mit der Linien-Spec, Seite B = Kandidat lam03a1 mit Blattwert E[u] und
# Strafleisten-Korrektur 0. Zwei Seeds nacheinander, je Deckel 200 Paare, SPRT p0 0,50 gegen p1 0,65.
# Aufruf: & .\tools\chains\entity_m3_arena.ps1 -CandidateSeed <1|2>
param([Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$CandidateSeed)
$ErrorActionPreference = "Stop"
$env:MOSAIC_ENTITY_NATIVE = "1"
$cand = "models/alphazero_entity-marginlam03a1-s$($CandidateSeed)_leafeu.onnx"
foreach ($seed in 20261871, 20261872) {
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start M3 Seed $seed (Kandidat s$CandidateSeed)"
    python -X utf8 -u tools/paired_gating.py --model-a models/alphazero_entity-g1k_brierbest.onnx --model-b $cand --name-a g1k_line --name-b "lam03a1s$($CandidateSeed)_eu" --spec-a models/entity_line_tiling_s0_k6.spec.json --spec-b models/entity_line_tiling_s0_k6_margin.spec.json --sims 400 --c-puct 1.5 --block-size 5 --max-pairs 200 --h1 0.65 --seed $seed --threads 10 --log-games --out "evaluations/artifacts/paired_m3_g1k_vs_lam03a1s$($CandidateSeed)_s$seed.json"
    if ($LASTEXITCODE -ne 0) { throw "M3 Seed $seed fehlgeschlagen ($LASTEXITCODE)" }
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Ende M3 Seed $seed"
}
Write-Host "M3 fertig"
