# Hilfskoepfe points/opp_points (evaluations/PREREG_entity_aux_heads.md par.7.4): Arena g3-b23sN (Seite B, Punktegewicht 0,
# Hilfskoepfe ohne Gradient) gegen g3-b18sN (Seite A, Punktegewicht 0,5, Bestand), Seed gegen Seed. Einziger Unterschied der
# Netze ist das Punktegewicht im Rumpftraining (g3-b21 gegen g3-b16); Rundenbloecke beider auf Stand P (entity_g3_b11.ps1).
# Aufbau 1:1 wie tools/chains/entity_g3_b18_arena.ps1 (zwei Paesse roh ueber single_pass_other_val 0, 200 Paare @400, Block 5,
# nativ, sequential, S0 aus der Spec, --log-games, sechs Kennzahlen plus Runden und Chip-Nutzung). Specs: models/g3-b23sN.spec.json
# ist eine Kopie von g3-b06sN (Kette entity_g3_b11.ps1 -SourceCell b21), wie g3-b18sN; Kopien mit dem Pass-Feld unter
# evaluations/artifacts/g3_b23_specs/. Jede MOSAIC_*-Variable ausser MOSAIC_ENTITY_NATIVE ist verboten.
# Tags / Arena-Seeds (vor dem Bau gegreppt, frei): Seed 1 -> t87 / 20261413, Seed 2 -> t88 / 20261417.
# Leseregel (par.7.4): gepoolt 80 Bloecke, B minus A; z >= 2 Koepfe schaden, z <= -2 Koepfe tragen, sonst kein Nachweis.
# Status: logs/g3_b23_arena_s<N>.status. -DryRun: nur Vorpruefungen und Befehl.
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung, NUR auf Wort des Nutzers (GPU-/CPU-Zeit mit der g3-Koordination abstimmen):
#   pwsh -NoProfile -File tools/chains/entity_g3_b23_arena.ps1 -Seed 1 [-DryRun]
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [int]$Threads = 14,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$prefix = "g3_b23"
$status = "logs/$($prefix)_arena_s$Seed.status"
function Fail([string]$why, [int]$code = 1) {
    if (-not $DryRun) { "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"
    exit $code
}
$tag = @{ 1 = "t87"; 2 = "t88" }[$Seed]
$arenaSeed = @{ 1 = 20261413; 2 = 20261417 }[$Seed]
$nameA = "g3-b18s$Seed"
$nameB = "g3-b23s$Seed"

$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" 2 }
$missing = @()
foreach ($n in @($nameA, $nameB)) {
    foreach ($f in @("models/alphazero_$($n)_leafeu.onnx", "models/$n.spec.json")) { if (-not (Test-Path $f)) { $missing += $f } }
}
if ($missing.Count -gt 0) {
    if ($DryRun) { Write-Host "WARNUNG: fehlt: $($missing -join ', ')" } else { Fail "fehlt: $($missing -join ', ')" 2 }
}
$out = "evaluations/artifacts/$($prefix)_$($tag)_p2_$($nameB)_vs_$($nameA)_s$($arenaSeed)_fixed200.json"
if (Test-Path $out) { Fail "liegt schon: $out" 2 }
if (-not $DryRun) {
    $busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|self_play\.py' })
    if ($busy.Count -gt 0) { Fail "andere Arena oder Erzeugung laeuft (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" 2 }
}
$env:MOSAIC_ENTITY_NATIVE = "1"

function New-PassSpec([string]$name, [int]$st = 0) {
    $dir = "evaluations/artifacts/$($prefix)_specs"
    $dst = "$dir/p2_$name.spec.json"
    if ($DryRun) { return $dst }   # DryRun schreibt keine Dateien
    New-Item -ItemType Directory -Force $dir | Out-Null
    & python -X utf8 -c "import json,sys; d=json.load(open(sys.argv[1],encoding='utf-8')); d['single_pass_other_val']=0; d.update({'tiling_leaf_enumeration':1} if sys.argv[3]=='1' else {}); json.dump(d,open(sys.argv[2],'w',encoding='utf-8'),indent=2)" "models/$name.spec.json" $dst "$st"
    if ($LASTEXITCODE -ne 0) { Fail "Spec-Variante $name ($LASTEXITCODE)" $LASTEXITCODE }
    return $dst
}
$specA = New-PassSpec $nameA
$specB = New-PassSpec $nameB
$arenaArgs = @("-X", "utf8", "-u", "tools/paired_gating.py",
    "--model-a", "models/alphazero_$($nameA)_leafeu.onnx", "--model-b", "models/alphazero_$($nameB)_leafeu.onnx",
    "--name-a", $nameA, "--name-b", $nameB, "--spec-a", $specA, "--spec-b", $specB,
    "--max-pairs", "200", "--fixed-length", "--sims", "400", "--c-puct", "1.5", "--block-size", "5",
    "--h1", "0.65", "--seed", "$arenaSeed", "--threads", "$Threads", "--board-calls", "sequential",
    "--log-games", "--no-promote-winner", "--out", $out)
if ($DryRun) { Write-Host "DRY-RUN Tag ${tag}: python $($arenaArgs -join ' ')"; exit 0 }

$t0 = Get-Date
"laeuft $nameB gegen $nameA Tag $tag Arena-Seed $arenaSeed seit $(Get-Date -Format s)" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) $nameB gegen $nameA (Tag $tag), Arena-Seed $arenaSeed, zwei Paesse, roh"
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
