# Arena Netz ohne Suche gegen Netz mit Suche am g3-b31-Netz (evaluations/PREREG_entity_g4_experiment_plan.md par.11d Nr. 7 (3);
# Nutzer 2026-12-23: "Ja, einplanen"). Seite A = g3-b31sN in Form S ohne ST (Suche @400), Seite B = dieselbe Spec plus
# prior_only_rounds [1,2,3,4,5] (spielt im Drafting und in der Startsetzung den hoechsten Prior, keine Suche).
# Braucht ein Wheel, dessen Spec-Leser prior_only_rounds kennt (sonst bricht die Arena am unbekannten Feld ab).
# Tags / Arena-Seeds: t118 (Seed 1) / t119 (Seed 2), gegreppt frei 2026-12-23; 20261472/73. 200 Paare, Block 5.
# Leseregel: Margin A minus B, gepoolt 80 Bloecke, |z| >= 2 (Prereg). Kein Elo-Eintrag.
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   pwsh -NoProfile -File tools/chains/entity_g3_b31_prior_only_arena.ps1 -Seed 1 [-WaitFor <status>] [-Threads 14] [-DryRun]
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [int]$Threads = 14,
    [string]$WaitFor = "",
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$prefix = "g3_b31prior"
$status = "logs/$($prefix)_arena_s$Seed.status"
function Fail([string]$why, [int]$code = 1) {
    if (-not $DryRun) { "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"
    exit $code
}
$tag = @{ 1 = "t118"; 2 = "t119" }[$Seed]
$arenaSeed = @{ 1 = 20261472; 2 = 20261473 }[$Seed]
$net = "g3-b31s$Seed"
$nameA = "$($net)_S"
$nameB = "$($net)_prior"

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
$model = "models/alphazero_$($net)_moments_leafeu.onnx"
foreach ($f in @($model, "evaluations/artifacts/g3_b31st_specs/p2_$nameA.spec.json")) { if (-not (Test-Path $f)) { Fail "fehlt: $f" 2 } }
$out = "evaluations/artifacts/$($prefix)_$($tag)_p2_$($nameB)_vs_$($nameA)_s$($arenaSeed)_fixed200.json"
if (Test-Path $out) { Fail "liegt schon: $out" 2 }
if (-not $DryRun) {
    $busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|self_play\.py|train\.py' })
    if ($busy.Count -gt 0) { Fail "andere Arena, Erzeugung oder Training laeuft (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" 2 }
}
$env:MOSAIC_ENTITY_NATIVE = "1"

$dir = "evaluations/artifacts/$($prefix)_specs"
$specSource = "evaluations/artifacts/g3_b31st_specs/p2_$nameA.spec.json"
$specA = "$dir/p2_$nameA.spec.json"
$specB = "$dir/p2_$nameB.spec.json"
if (-not $DryRun) {
    New-Item -ItemType Directory -Force $dir | Out-Null
    & python -X utf8 -c "import json,sys; d=json.load(open(sys.argv[1],encoding='utf-8')); assert d['two_pass_symmetric']==1 and d['single_pass_other_val']==0 and not d.get('tiling_leaf_enumeration'), 'Quelle ist nicht Form S ohne ST'; json.dump(d,open(sys.argv[2],'w',encoding='utf-8'),indent=2); d['prior_only_rounds']=[1,2,3,4,5]; json.dump(d,open(sys.argv[3],'w',encoding='utf-8'),indent=2)" $specSource $specA $specB
    if ($LASTEXITCODE -ne 0) { Fail "Spec-Varianten ($LASTEXITCODE)" $LASTEXITCODE }
}
$arenaArgs = @("-X", "utf8", "-u", "tools/paired_gating.py",
    "--model-a", $model, "--model-b", $model,
    "--name-a", $nameA, "--name-b", $nameB, "--spec-a", $specA, "--spec-b", $specB,
    "--max-pairs", "200", "--fixed-length", "--sims", "400", "--c-puct", "1.5", "--block-size", "5",
    "--h1", "0.65", "--seed", "$arenaSeed", "--threads", "$Threads", "--board-calls", "sequential",
    "--log-games", "--no-promote-winner", "--out", $out)
if ($DryRun) { Write-Host "DRY-RUN Tag ${tag}: python $($arenaArgs -join ' ')"; exit 0 }

$t0 = Get-Date
"laeuft $nameB gegen $nameA Tag $tag Arena-Seed $arenaSeed seit $(Get-Date -Format s)" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) $nameB gegen $nameA (Tag $tag), Arena-Seed $arenaSeed, Suche nur Seite A"
& python @arenaArgs
if ($LASTEXITCODE -ne 0) { Fail "Arena endete mit Code $LASTEXITCODE" $LASTEXITCODE }
$base = "evaluations/artifacts/$($prefix)_$($tag)_p2_$($nameB)_s$($arenaSeed)"
& python -X utf8 tools/probes/arena_round_breakdown.py $out --out "$($base)_rounds.json"
if ($LASTEXITCODE -ne 0) { Fail "Rundenauswertung ($LASTEXITCODE)" $LASTEXITCODE }
& python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "$($base)_columns.json"
if ($LASTEXITCODE -ne 0) { Fail "Spaltensonde ($LASTEXITCODE)" $LASTEXITCODE }
& python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "$($base)_plate_points.json"
if ($LASTEXITCODE -ne 0) { Fail "Plattenpunkte ($LASTEXITCODE)" $LASTEXITCODE }
& python -X utf8 -u tools/probes/chip_usage_from_arena.py $out --block 5 --out "$($base)_chips.json"
if ($LASTEXITCODE -ne 0) { Fail "Chip-Nutzung ($LASTEXITCODE)" $LASTEXITCODE }
"fertig $(Get-Date -Format s) Tag $tag wanduhr_s $([int]((Get-Date) - $t0).TotalSeconds)" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) Arena $nameB gegen $nameA fertig"
