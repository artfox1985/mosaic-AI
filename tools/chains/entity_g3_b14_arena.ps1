# S4-Eingang in g3: Arena g3-b14sN (Seite B, Kandidat ohne Loeser-Werte) gegen den Bezug g3-b01sN (Seite A), Seed gegen Seed
# (evaluations/PREREG_entity_net_tiling.md, Abschnitt "S4-EINGANG IN g3 VERIFIZIEREN" in par.4i-f). Aufbau wie
# tools/chains/entity_g3_b11_arena.ps1.
# Nutzer-Entscheid 2026-12-14: zwei Paesse, beide Seiten roh (keine Stauchung): "zwei paesse, beide roh".
# Pass-Einstellung ueber das Spec-Feld `single_pass_other_val` 0 (beide Seiten), Spec-Kopien unter
# evaluations/artifacts/g3_b14_specs/; jede MOSAIC_*-Variable ausser MOSAIC_ENTITY_NATIVE ist verboten
# (auch MOSAIC_NO_SOLVER_INPUTS: die Engine erkennt das Netz an der Flach-Breite, features.rs solver_free_legacy_width).
# Aufbau wie die Plan-T-Arenen: 200 Paare fester Laenge @400, c_puct 1,5, Block 5, nativ, sequential, --log-games,
# --no-promote-winner, S0-Tiling aus den Specs (tiling_value_select 1), dazu die sechs Standard-Kennzahlen (Runden, Spalten,
# Plattenpunkte) und die Chip-Nutzung Runde 1-4 (tools/probes/chip_usage_from_arena.py).
# Tags / Arena-Seeds (vor dem Bau gegreppt, frei): Seed 1 -> t74 / 20261393, Seed 2 -> t75 / 20261394.
# Gepoolt 80 Bloecke ueber beide Seeds. Mass "nicht deutlich schlechter": kein Einbruch bei z > -2, bei z <= -2 Befund an den Nutzer.
# Artefakte: evaluations/artifacts/g3_b14_<tag>_p2_g3-b14sN_vs_g3-b01sN_s<arenaSeed>_fixed200.json plus
# g3_b14_<tag>_p2_g3-b14sN_s<arenaSeed>_{rounds,columns,plate_points,chips}.json. Liegt das Artefakt schon, Abbruch.
# Status: logs/g3_b14_arena_s<N>.status ("laeuft ...", "fertig ... wanduhr_s ...", "FEHLER ...").
# -DryRun: nur Vorpruefungen und Befehl ausgeben, ohne Lauf und ohne Status.
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung, NUR auf Wort des Nutzers:
#   pwsh -NoProfile -File tools/chains/entity_g3_b14_arena.ps1 -Seed 1 [-ST] [-DryRun]
# -ST: Hauptarm (2) der S4-Messung (par.4i-f, Nutzer 2026-12-15: "arm 2 in der arena ist gut"): Seite B zusaetzlich mit
# ST (Spec-Feld tiling_leaf_enumeration 1), Seite A g3-b01sN unveraendert OHNE ST (Nutzer: "ja mach das so").
# Tags / Arena-Seeds (vor dem Bau gegreppt, frei): Seed 1 -> t76 / 20261395, Seed 2 -> t77 / 20261396.
# Praefix g3_b14st statt g3_b14 in Artefakten, Spec-Kopien und Status (logs/g3_b14st_arena_s<N>.status).
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [int]$Threads = 14,
    [switch]$ST,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$prefix = if ($ST) { "g3_b14st" } else { "g3_b14" }
$status = "logs/$($prefix)_arena_s$Seed.status"
function Fail([string]$why, [int]$code = 1) {
    if (-not $DryRun) { "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"
    exit $code
}
if ($ST) {
    $tag = @{ 1 = "t76"; 2 = "t77" }[$Seed]
    $arenaSeed = @{ 1 = 20261395; 2 = 20261396 }[$Seed]
} else {
    $tag = @{ 1 = "t74"; 2 = "t75" }[$Seed]
    $arenaSeed = @{ 1 = 20261393; 2 = 20261394 }[$Seed]
}
$nameA = "g3-b01s$Seed"
$nameB = "g3-b14s$Seed"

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
$specB = New-PassSpec $nameB $(if ($ST) { 1 } else { 0 })
$arenaArgs = @("-X", "utf8", "-u", "tools/paired_gating.py",
    "--model-a", "models/alphazero_$($nameA)_leafeu.onnx", "--model-b", "models/alphazero_$($nameB)_leafeu.onnx",
    "--name-a", $nameA, "--name-b", $nameB, "--spec-a", $specA, "--spec-b", $specB,
    "--max-pairs", "200", "--fixed-length", "--sims", "400", "--c-puct", "1.5", "--block-size", "5",
    "--h1", "0.65", "--seed", "$arenaSeed", "--threads", "$Threads", "--board-calls", "sequential",
    "--log-games", "--no-promote-winner", "--out", $out)
if ($DryRun) { Write-Host "DRY-RUN Tag ${tag}: python $($arenaArgs -join ' ')"; exit 0 }

$t0 = Get-Date
"laeuft $nameB gegen $nameA Tag $tag Arena-Seed $arenaSeed ST $([int][bool]$ST) seit $(Get-Date -Format s)" | Set-Content $status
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
