# Tiefere Suche in Runde 1 (evaluations/PREREG_entity_round1_search_depth.md par.2): g4-b01sN gegen sich selbst,
# Seite A 6.400 Sims in Runde 1, Seite B 400, je Netz-Seed 200 Paare, Block 5. Darf neben einem GPU-Training laufen.
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   pwsh -NoProfile -File tools/chains/entity_round1_search_depth.ps1 [-Threads 14] [-DryRun]
param([int]$Threads = 14, [switch]$DryRun)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$status = "logs/entity_round1_search_depth.status"
function Fail([string]$why) {
    if (-not $DryRun) { "FEHLER $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"; exit 1
}
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" })
if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv.Name -join ', ')" }
if (-not $DryRun) {
    $busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|self_play\.py' })
    if ($busy.Count -gt 0) { Fail "andere Arena oder Erzeugung laeuft (PID $($busy.ProcessId -join ', '))" }
}
$env:MOSAIC_ENTITY_NATIVE = "1"
$specs = "evaluations/artifacts/r1_depth_specs"
$runs = @(@{ Net = "g4-b01s1"; Tag = "t130"; Seed = 20261490 }, @{ Net = "g4-b01s2"; Tag = "t131"; Seed = 20261491 })
$t0 = Get-Date
foreach ($r in $runs) {
    $model = "models/alphazero_$($r.Net)_leafeu.onnx"
    $base = "evaluations/artifacts/r1_depth_$($r.Tag)_$($r.Net)_s$($r.Seed)"
    $out = "$($base)_fixed200.json"
    foreach ($f in @($model, "$specs/deep_r1.spec.json", "$specs/uniform.spec.json")) { if (-not (Test-Path $f)) { Fail "fehlt: $f" } }
    if (Test-Path $out) { Fail "liegt schon: $out" }
    $arenaArgs = @("-X", "utf8", "-u", "tools/paired_gating.py", "--model-a", $model, "--model-b", $model,
        "--name-a", "$($r.Net)-deepR1", "--name-b", "$($r.Net)-uniform",
        "--spec-a", "$specs/deep_r1.spec.json", "--spec-b", "$specs/uniform.spec.json",
        "--max-pairs", "200", "--fixed-length", "--sims", "400", "--c-puct", "1.5", "--block-size", "5", "--h1", "0.65",
        "--seed", "$($r.Seed)", "--threads", "$Threads", "--board-calls", "sequential", "--log-games", "--no-promote-winner", "--out", $out)
    if ($DryRun) { Write-Host "DRY-RUN $($r.Tag): python $($arenaArgs -join ' ')"; continue }
    "laeuft $($r.Net) tiefe Runde 1 gegen 400, Tag $($r.Tag) seit $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== $(Get-Date -Format s) $($r.Tag) $($r.Net)"
    & python @arenaArgs
    if ($LASTEXITCODE -ne 0) { Fail "Arena $($r.Tag) Code $LASTEXITCODE" }
    & python -X utf8 tools/probes/arena_round_breakdown.py $out --out "$($base)_rounds.json"
    if ($LASTEXITCODE -ne 0) { Fail "Rundenauswertung $($r.Tag)" }
    & python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "$($base)_columns.json"
    if ($LASTEXITCODE -ne 0) { Fail "Spaltensonde $($r.Tag)" }
    & python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "$($base)_plate_points.json"
    if ($LASTEXITCODE -ne 0) { Fail "Plattenpunkte $($r.Tag)" }
}
if ($DryRun) { exit 0 }
"fertig $(Get-Date -Format s) wanduhr_s $([int]((Get-Date) - $t0).TotalSeconds)" | Set-Content $status
