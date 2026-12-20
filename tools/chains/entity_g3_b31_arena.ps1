# Kontroll-Training Merkmalsformel 2 (evaluations/PREREG_entity_net_tiling.md par.4i-h-11, par.4i-h-13; Nutzer 2026-12-19:
# "ja, nach den arenen bauen und kontroll-training starten"): g3-b31sN (Formel 2, Rezept g3-b30) gegen g3-b30sN (Formel 1),
# Seed gegen Seed. Beide Seiten mit ST und H2 (tiling_leaf_round5 1, Standard seit 2026-12-20), zwei Paesse roh
# (single_pass_other_val 0), Spec je Netz aus models/<netz>.spec.json (g3-b31sN.spec.json legt die Trainingskette als Kopie an).
# Aufbau wie tools/chains/entity_g3_b20_arena.ps1 (200 Paare @400, c_puct 1,5, Block 5, nativ, sequential, --log-games,
# --no-promote-winner, sechs Kennzahlen plus Runden und Chip-Nutzung).
# Pruefung vorab: das ONNX von g3-b31sN traegt mosaic.feature_formula=2, das von g3-b30sN keinen Eintrag.
# Tags / Arena-Seeds: t110 (Seed 1) / t111 (Seed 2), gegreppt frei 2026-12-20; Arena-Seeds gleich t104/t105 (20261433/34).
# Leseregel (registriert VOR dem Lauf, par.4i-h-13): gepoolt 80 Bloecke, B minus A (Margin je Partie); z >= 2 Formel 2
#   traegt, z <= -2 schadet, sonst kein Nachweis.
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   pwsh -NoProfile -File tools/chains/entity_g3_b31_arena.ps1 -Seed 1 [-WaitFor logs/g3_b31.status] [-Threads 14] [-DryRun]
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [int]$Threads = 14,
    [string]$WaitFor = "",
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$prefix = "g3_b31"
$status = "logs/$($prefix)_arena_s$Seed.status"
function Fail([string]$why, [int]$code = 1) {
    if (-not $DryRun) { "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"
    exit $code
}
$tag = @{ 1 = "t110"; 2 = "t111" }[$Seed]
$arenaSeed = @{ 1 = 20261433; 2 = 20261434 }[$Seed]
$nameA = "g3-b30s$Seed"
$nameB = "g3-b31s$Seed"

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
$modelA = "models/alphazero_$($nameA)_leafeu.onnx"
$modelB = "models/alphazero_$($nameB)_leafeu.onnx"
foreach ($f in @($modelA, $modelB, "models/$nameA.spec.json", "models/$nameB.spec.json")) { if (-not (Test-Path $f)) { Fail "fehlt: $f" 2 } }
foreach ($pair in @(@($modelA, ""), @($modelB, "2"))) {
    & python -X utf8 -c "import onnx,sys; m=onnx.load(sys.argv[1]); v={p.key:p.value for p in m.metadata_props}.get('mosaic.feature_formula',''); sys.exit(0 if v==sys.argv[2] else f'{sys.argv[1]}: feature_formula {v!r}, erwartet {sys.argv[2]!r}')" $pair[0] $pair[1]
    if ($LASTEXITCODE -ne 0) { Fail "Formel-Kennung falsch: $($pair[0])" 2 }
}
$out = "evaluations/artifacts/$($prefix)_$($tag)_p2_$($nameB)_vs_$($nameA)_s$($arenaSeed)_fixed200.json"
if (Test-Path $out) { Fail "liegt schon: $out" 2 }
if (-not $DryRun) {
    $busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|self_play\.py|train\.py' })
    if ($busy.Count -gt 0) { Fail "andere Arena, Erzeugung oder Training laeuft (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" 2 }
}
$env:MOSAIC_ENTITY_NATIVE = "1"

$dir = "evaluations/artifacts/$($prefix)_specs"
$specA = "$dir/p2_$nameA.spec.json"
$specB = "$dir/p2_$nameB.spec.json"
if (-not $DryRun) {
    New-Item -ItemType Directory -Force $dir | Out-Null
    foreach ($pair in @(@($nameA, $specA), @($nameB, $specB))) {
        & python -X utf8 -c "import json,sys; d=json.load(open(sys.argv[1],encoding='utf-8')); d['single_pass_other_val']=0; d['tiling_leaf_enumeration']=1; d['tiling_leaf_round5']=1; json.dump(d,open(sys.argv[2],'w',encoding='utf-8'),indent=2)" "models/$($pair[0]).spec.json" $pair[1]
        if ($LASTEXITCODE -ne 0) { Fail "Spec-Variante $($pair[0]) ($LASTEXITCODE)" $LASTEXITCODE }
    }
    & python -X utf8 -c "import json,sys; a=json.load(open(sys.argv[1],encoding='utf-8')); b=json.load(open(sys.argv[2],encoding='utf-8')); sys.exit(0 if a==b else 'Specs A und B verschieden')" $specA $specB
    if ($LASTEXITCODE -ne 0) { Fail "Specs A und B verschieden (nur das Netz soll sich unterscheiden)" 2 }
}
$arenaArgs = @("-X", "utf8", "-u", "tools/paired_gating.py",
    "--model-a", $modelA, "--model-b", $modelB,
    "--name-a", $nameA, "--name-b", $nameB, "--spec-a", $specA, "--spec-b", $specB,
    "--max-pairs", "200", "--fixed-length", "--sims", "400", "--c-puct", "1.5", "--block-size", "5",
    "--h1", "0.65", "--seed", "$arenaSeed", "--threads", "$Threads", "--board-calls", "sequential",
    "--log-games", "--no-promote-winner", "--out", $out)
if ($DryRun) { Write-Host "DRY-RUN Tag ${tag}: python $($arenaArgs -join ' ')"; exit 0 }

$t0 = Get-Date
"laeuft $nameB gegen $nameA Tag $tag Arena-Seed $arenaSeed seit $(Get-Date -Format s)" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) $nameB gegen $nameA (Tag $tag), Arena-Seed $arenaSeed, ST und H2 beide Seiten, Formel 2 nur B"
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
