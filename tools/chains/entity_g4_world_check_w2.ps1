# Entscheidungsarena W2 von Ast W am g3-b31-Netz (evaluations/PREREG_entity_search_knobs.md par.4b, Festlegung fuer g4):
# Seite B = Form S ohne ST plus world_check 1 (Schwelle aus world_check_w0_g3-b31_local.json), Seite A = dieselbe Form ohne
# Ast W mit allen Sims-Budgets mal f (gleiche Wanduhr, f aus evaluations/artifacts/world_check_w2_cost_cpu.json).
# 200 Paare je Seed, Block 5, gepoolt 80 Bloecke; Leseregel Margin B minus A (mit Ast W minus ohne), |z| >= 2. Kein Elo-Eintrag.
# Tags t116 (Seed 1) / t117 (Seed 2), Arena-Seeds 20261474/75. Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   pwsh -NoProfile -File tools/chains/entity_g4_world_check_w2.ps1 -Seed 1 [-WaitFor <status>] [-Threads 14] [-DryRun]
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [int]$Threads = 14,
    [string]$WaitFor = "",
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$prefix = "g4_wcheck"
$costOut = "evaluations/artifacts/world_check_w2_cost_cpu.json"
$status = "logs/$($prefix)_arena_s$Seed.status"
function Fail([string]$why, [int]$code = 1) {
    if (-not $DryRun) { "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"
    exit $code
}
$tag = @{ 1 = "t116"; 2 = "t117" }[$Seed]
$arenaSeed = @{ 1 = 20261474; 2 = 20261475 }[$Seed]
$net = "g3-b31s$Seed"
$nameA = "$($net)_Sf"
$nameB = "$($net)_W"
$modelA = "models/alphazero_$($net)_moments_leafeu.onnx"
$modelB = $modelA
$specBase = "evaluations/artifacts/g3_b31st_specs/p2_$($net)_S.spec.json"
$specA = "evaluations/artifacts/g3_b31w_specs/p2_$($net)_Sf.spec.json"
$specB = "evaluations/artifacts/g3_b31w_specs/p2_$($net)_S_W1.spec.json"

if ($WaitFor -and -not $DryRun) {
    "wartet auf $WaitFor seit $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== $(Get-Date -Format s) wartet auf $WaitFor"
    while ($true) {
        $s = if (Test-Path $WaitFor) { (Get-Content $WaitFor -Raw).Trim() } else { "" }
        if ($s -like "fertig*") { break }
        if ($s -like "FEHLER*") { Fail "Vorlauf $WaitFor endete mit Fehler: $s" 2 }
        Start-Sleep -Seconds 60
    }
}

$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" 2 }
foreach ($f in @($modelA, $specBase, $specB, $costOut)) { if (-not (Test-Path $f)) { Fail "fehlt: $f" 2 } }
# Faktor f aus der Kostensonde, Budgets der Basis mal f (dieselben Funktionen wie in der Sonde)
$simsA = & python -X utf8 -c "import json,sys; sys.path.insert(0,'tools/probes'); from world_check_cost_probe import base_spec; from two_pass_arm_cost_probe import rnd; f=json.load(open(sys.argv[1],encoding='utf-8'))['f_gewaehlt']; assert f, 'Kostensonde ohne f'; src=json.load(open(sys.argv[2],encoding='utf-8')); d=base_spec(src,f); [d.pop(k) for k in ('tree_reuse','tree_reuse_round5') if k not in src]; json.dump(d,open(sys.argv[3],'w',encoding='utf-8'),indent=2); print(rnd(400,f))" $costOut $specBase $specA
if ($LASTEXITCODE -ne 0) { Fail "Spec der Seite A ($LASTEXITCODE)" $LASTEXITCODE }
Write-Host "Seite A: Sims $simsA, Spec $specA"
$out = "evaluations/artifacts/$($prefix)_$($tag)_p2_$($nameA)_vs_$($nameB)_s$($arenaSeed)_fixed200.json"
if (Test-Path $out) { Fail "liegt schon: $out" 2 }
if (-not $DryRun) {
    $busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|self_play\.py' })
    if ($busy.Count -gt 0) { Fail "andere Arena oder Erzeugung laeuft (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" 2 }
}
$env:MOSAIC_ENTITY_NATIVE = "1"

$arenaArgs = @("-X", "utf8", "-u", "tools/paired_gating.py",
    "--model-a", $modelA, "--model-b", $modelB,
    "--name-a", $nameA, "--name-b", $nameB, "--spec-a", $specA, "--spec-b", $specB,
    "--max-pairs", "200", "--fixed-length", "--sims-a", "$simsA", "--sims-b", "400", "--c-puct", "1.5", "--block-size", "5",
    "--h1", "0.65", "--seed", "$arenaSeed", "--threads", "$Threads", "--board-calls", "sequential",
    "--log-games", "--no-promote-winner", "--out", $out)
if ($DryRun) { Write-Host "DRY-RUN Tag ${tag}: python $($arenaArgs -join ' ')"; exit 0 }

$t0 = Get-Date
"laeuft $nameA gegen $nameB Tag $tag Arena-Seed $arenaSeed seit $(Get-Date -Format s)" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) $nameA gegen $nameB (Tag $tag), Arena-Seed $arenaSeed"
& python @arenaArgs
if ($LASTEXITCODE -ne 0) { Fail "Arena endete mit Code $LASTEXITCODE" $LASTEXITCODE }
$base = "evaluations/artifacts/$($prefix)_$($tag)_p2_$($nameA)_s$($arenaSeed)"
& python -X utf8 tools/probes/arena_round_breakdown.py $out --out "$($base)_rounds.json"
if ($LASTEXITCODE -ne 0) { Fail "Rundenauswertung ($LASTEXITCODE)" $LASTEXITCODE }
& python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "$($base)_columns.json"
if ($LASTEXITCODE -ne 0) { Fail "Spaltensonde ($LASTEXITCODE)" $LASTEXITCODE }
& python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "$($base)_plate_points.json"
if ($LASTEXITCODE -ne 0) { Fail "Plattenpunkte ($LASTEXITCODE)" $LASTEXITCODE }
& python -X utf8 -u tools/probes/chip_usage_from_arena.py $out --block 5 --out "$($base)_chips.json"
if ($LASTEXITCODE -ne 0) { Fail "Chip-Nutzung ($LASTEXITCODE)" $LASTEXITCODE }
"fertig $(Get-Date -Format s) Tag $tag wanduhr_s $([int]((Get-Date) - $t0).TotalSeconds)" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) Arena $nameA gegen $nameB fertig"
