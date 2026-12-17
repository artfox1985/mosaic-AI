# D3 Gesamtnetz in der Suche (evaluations/PREREG_entity_net_tiling.md par.4i-h-5, Nutzer 2026-12-17: "Ja, messen"):
# Arena g3-b24sN_t1rb (Seite B: Tiling-Modul vor eingefrorenem g3-b18sN, Engine-Eingang 828, KEIN Loeseraufruf im
# Merkmalsbau) gegen g3-b18sN (Seite A: dasselbe Basisnetz mit echten Loeser-Werten), Seed gegen Seed.
# Frage: kostet die Abweichung des Moduls (Stufe 1: 6,9-7,1 % abweichende Zuege, Wert-RMS 0,16) in der Suche Staerke?
# Beide Seiten S0 (tiling_value_select 1) mit DERSELBEN Spec (Seite B bekommt die Spec von g3-b18sN); Unterschied ist
# allein die Herkunft der 92 Loeser-Werte. Die Engine erkennt das Gesamtnetz an base.conv.pos plus tiling_module.out.weight
# und entscheidet die Merkmalsbreite an der Flachbreite des Modells (engine/src/net.rs, knob_registry MOSAIC_NO_SOLVER_INPUTS).
# Aufbau 1:1 wie tools/chains/entity_g3_b20_arena.ps1 Arm S0 (zwei Paesse roh ueber single_pass_other_val 0, 200 Paare
# @400, c_puct 1,5, Block 5, nativ, sequential, --log-games, --no-promote-winner, sechs Kennzahlen plus Runden und Chips).
# Jede MOSAIC_*-Variable ausser MOSAIC_ENTITY_NATIVE ist verboten.
# Tags / Arena-Seeds (gegreppt ueber tools/chains, evaluations/artifacts, logs; Hoechstwerte vorher t92 / 20261434):
#   Seed 1 -> t93 / 20261435, Seed 2 -> t94 / 20261436.
# Leseregel (vor dem Lauf): gepoolt 80 Bloecke ueber beide Seeds, B minus A (Margin je Partie).
#   z <= -2: das Modul kostet Staerke; |z| < 2: kein Nachweis eines Verlusts (Groesse mit SE berichten); z >= 2: staerker.
#   Vergleich: g3-b20 (ganz ohne Loeser-Werte) S0 -7,74 (par.4i-h-3).
# Status: logs/d3_arena_s<N>.status; Artefakte evaluations/artifacts/d3_<tag>_p2_g3-b24sN_t1rb_vs_g3-b18sN_s<arenaSeed>_fixed200.json
# plus _{rounds,columns,plate_points,chips}.json.
# -DryRun: nur Vorpruefungen und Befehl. Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   pwsh -NoProfile -File tools/chains/entity_d3_arena.ps1 -Seed 1 [-Threads 14] [-DryRun]
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [int]$Threads = 14,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$prefix = "d3"
$status = "logs/$($prefix)_arena_s$Seed.status"
function Fail([string]$why, [int]$code = 1) {
    if (-not $DryRun) { "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"
    exit $code
}
$tag = @{ 1 = "t93"; 2 = "t94" }[$Seed]
$arenaSeed = @{ 1 = 20261435; 2 = 20261436 }[$Seed]
$nameA = "g3-b18s$Seed"
$nameB = "g3-b24s$($Seed)_t1rb"
$modelA = "models/alphazero_$($nameA)_leafeu.onnx"
$modelB = "models/alphazero_$($nameB)_leafeu.onnx"

$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" 2 }
$missing = @()
foreach ($f in @($modelA, $modelB, "models/$nameA.spec.json")) { if (-not (Test-Path $f)) { $missing += $f } }
if ($missing.Count -gt 0) {
    if ($DryRun) { Write-Host "WARNUNG: fehlt: $($missing -join ', ')" } else { Fail "fehlt: $($missing -join ', ')" 2 }
}
$out = "evaluations/artifacts/$($prefix)_$($tag)_p2_$($nameB)_vs_$($nameA)_s$($arenaSeed)_fixed200.json"
if (Test-Path $out) { Fail "liegt schon: $out" 2 }
if (-not $DryRun) {
    $busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|self_play\.py|train\.py' })
    if ($busy.Count -gt 0) { Fail "andere Arena, Erzeugung oder Training laeuft (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" 2 }
}
$env:MOSAIC_ENTITY_NATIVE = "1"

# Beide Seiten: Spec von g3-b18sN mit single_pass_other_val 0 (zwei Paesse roh), Seite B als Kopie unter eigenem Namen.
function New-PassSpec([string]$srcName, [string]$dstName) {
    $dir = "evaluations/artifacts/$($prefix)_arena_specs"
    $dst = "$dir/p2_$dstName.spec.json"
    if ($DryRun) { return $dst }   # DryRun schreibt keine Dateien
    New-Item -ItemType Directory -Force $dir | Out-Null
    & python -X utf8 -c "import json,sys; d=json.load(open(sys.argv[1],encoding='utf-8')); d['single_pass_other_val']=0; json.dump(d,open(sys.argv[2],'w',encoding='utf-8'),indent=2)" "models/$srcName.spec.json" $dst
    if ($LASTEXITCODE -ne 0) { Fail "Spec-Variante $dstName ($LASTEXITCODE)" $LASTEXITCODE }
    return $dst
}
$specA = New-PassSpec $nameA $nameA
$specB = New-PassSpec $nameA $nameB
$arenaArgs = @("-X", "utf8", "-u", "tools/paired_gating.py",
    "--model-a", $modelA, "--model-b", $modelB,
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
