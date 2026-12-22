# Arena ST am g3-b31-Netz (evaluations/PREREG_entity_generation_cost.md par.2c; Nutzer 2026-12-22: "ist die frage ob st
# soviel mehr bringt. insbesondere fuer die erzeugung.", Leseregel: "Ja, wie vorgeschlagen"):
# g3-b31sN mit ST und S (Seite B) gegen g3-b31sN mit S (Seite A), dasselbe Netz (Momente-ONNX wie die g4-Erzeugung).
# Seite A = models/g3-b31sN.spec.json plus single_pass_other_val 0 und two_pass_symmetric 1 (Arm S aus par.2b);
# Seite B = Seite A plus tiling_leaf_enumeration 1 und tiling_leaf_round5 1 (= models/g3-b31sN_st.spec.json plus
# single_pass_other_val 0, die Kette prueft das). Aufbau wie die S-Arena t108/t109 (entity_g3_b30_s_arena.ps1 aus
# 9427b460^): 200 Paare @400, c_puct 1,5, Block 5, nativ, sequential, --log-games, --no-promote-winner, sechs Kennzahlen
# plus Runden, Chips und [tiling_st]-Zaehler der Seite B.
# Tags / Arena-Seeds: t112 (Seed 1) / t113 (Seed 2), gegreppt frei 2026-12-22; Arena-Seeds 20261433/34.
# Leseregel (par.2c): gepoolt 80 Bloecke, B minus A (Margin); z >= 2 ST traegt im Spiel, z < 2 kein Spielnachweis (ST
#   Kandidat zum Weglassen in der g5-Erzeugung, endgueltig ueber par.14), z <= -2 ST schadet. Kein Elo-Eintrag.
# Warten: -WaitFor <statusdatei> wartet, bis die Datei mit "fertig" beginnt (Abbruch bei "FEHLER"), dann Start.
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   pwsh -NoProfile -File tools/chains/entity_g3_b31_st_arena.ps1 -Seed 1 [-WaitFor <status>] [-Threads 14] [-DryRun]
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [int]$Threads = 14,
    [string]$WaitFor = "",
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$prefix = "g3_b31st"
$status = "logs/$($prefix)_arena_s$Seed.status"
function Fail([string]$why, [int]$code = 1) {
    if (-not $DryRun) { "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"
    exit $code
}
$tag = @{ 1 = "t112"; 2 = "t113" }[$Seed]
$arenaSeed = @{ 1 = 20261433; 2 = 20261434 }[$Seed]
$net = "g3-b31s$Seed"
$nameA = "$($net)_S"
$nameB = "$($net)_STS"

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
foreach ($f in @($model, "models/$net.spec.json")) { if (-not (Test-Path $f)) { Fail "fehlt: $f" 2 } }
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
    & python -X utf8 -c "import json,sys; d=json.load(open(sys.argv[1],encoding='utf-8')); d['single_pass_other_val']=0; d['two_pass_symmetric']=1; json.dump(d,open(sys.argv[2],'w',encoding='utf-8'),indent=2); d['tiling_leaf_enumeration']=1; d['tiling_leaf_round5']=1; json.dump(d,open(sys.argv[3],'w',encoding='utf-8'),indent=2)" "models/$net.spec.json" $specA $specB
    if ($LASTEXITCODE -ne 0) { Fail "Spec-Varianten ($LASTEXITCODE)" $LASTEXITCODE }
    # Seite B muss die Erzeuger-Spec mit ST sein (plus single_pass_other_val 0), nichts sonst.
    $ref = "models/$($net)_st.spec.json"
    & python -X utf8 -c "import json,sys; a=json.load(open(sys.argv[1],encoding='utf-8')); b=json.load(open(sys.argv[2],encoding='utf-8')); b['single_pass_other_val']=0; sys.exit(0 if a==b else 'Seite B weicht von der ST-Spec ab')" $specB $ref
    if ($LASTEXITCODE -ne 0) { Fail "Spec B ungleich $ref" 2 }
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
Write-Host "=== $(Get-Date -Format s) $nameB gegen $nameA (Tag $tag), Arena-Seed $arenaSeed, S beide Seiten, ST und H2 nur B"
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
& python -X utf8 tools/probes/tiling_st_cost_from_arena.py $out --out "$($base)_st_counters.json"
if ($LASTEXITCODE -ne 0) { Fail "ST-Zaehler ($LASTEXITCODE)" $LASTEXITCODE }
"fertig $(Get-Date -Format s) Tag $tag wanduhr_s $([int]((Get-Date) - $t0).TotalSeconds)" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) Arena $nameB gegen $nameA fertig"
