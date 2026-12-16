# DAgger-Schueler g3-b20 (evaluations/PREREG_entity_net_tiling.md par.4i-h-3: g3-b20 trainiert, Offline-Abstand zu g3-b16):
# Arena g3-b20sN (Seite B, Netz OHNE die 92 Loeser-Eingaenge, Lehrer-Rumpf g3-b16) gegen g3-b18sN (Seite A, Bestand), Seed gegen Seed.
# Zweck laut par.4i-h-4 (DAgger-Schueler spielt S0 und ST):
#   Arm S0 (Standard): beide Seiten S0 aus der Spec (tiling_value_select 1); g3-b20sN ist eine Spec-Kopie von g3-b18sN.
#     Misst, was die fehlenden 92 Loeser-Eingaenge bei GLEICHEM Tiling kosten (reine Eingabefrage).
#   Arm ST (-ST): Seite B zusaetzlich mit ST (Spec-Feld tiling_leaf_enumeration 1), Seite A unveraendert. Misst den Schueler in
#     der Form, in der die Linie ihn einsetzen wuerde (S0 plus ST wie in par.4i-g). Vorbild: g3-b14, Arena t74-t77 (par.4i-f),
#     dort holte ST nur +0,46 zurueck.
# Aufbau 1:1 wie tools/chains/entity_g3_b23_arena.ps1 und entity_g3_b14_arena.ps1 (zwei Paesse roh ueber single_pass_other_val 0,
# 200 Paare @400, c_puct 1,5, Block 5, nativ, sequential, --log-games, --no-promote-winner, sechs Kennzahlen plus Runden und
# Chip-Nutzung). Spec-Kopien mit dem Pass-Feld (und bei -ST dem ST-Feld auf Seite B) unter evaluations/artifacts/<prefix>_specs/.
# Jede MOSAIC_*-Variable ausser MOSAIC_ENTITY_NATIVE ist verboten.
# Tags / Arena-Seeds (vor dem Bau gegreppt ueber alle Zweige, Arbeitsbaum, evaluations/artifacts-Dateinamen und logs/;
# Hoechstwerte vorher: Tag t88, Arena-Seed 20261417 in tools/chains/*arena*; die Seeds 20261431-20261434 haben nur Treffer
# in logs/seed_corpus_gen_20260822.log, einer Korpus-Seed-Liste, die den ganzen Bereich 2026xxxx durchzaehlt; sonst null Treffer):
#   Arm S0: Seed 1 -> t89 / 20261431, Seed 2 -> t90 / 20261432.
#   Arm ST: Seed 1 -> t91 / 20261433, Seed 2 -> t92 / 20261434.
# Leseregel: gepoolt 80 Bloecke ueber beide Seeds, B minus A (Margin); z <= -2 = g3-b20 schwaecher, z >= 2 staerker, sonst kein Nachweis.
# Status: logs/g3_b20_arena_s<N>.status (S0) bzw. logs/g3_b20st_arena_s<N>.status (ST); Artefakte
# evaluations/artifacts/g3_b20[st]_<tag>_p2_g3-b20sN_vs_g3-b18sN_s<arenaSeed>_fixed200.json plus _{rounds,columns,plate_points,chips}.json.
# -DryRun: nur Vorpruefungen und Befehl. -Threads 16 ist der Standard der zweiten Maschine (Aufbau siehe entity_g3_b20_arena_remote.md).
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung, NUR auf Wort des Nutzers:
#   pwsh -NoProfile -File tools/chains/entity_g3_b20_arena.ps1 -Seed 1 [-ST] [-Threads 16] [-DryRun]
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [int]$Threads = 16,
    [switch]$ST,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$prefix = if ($ST) { "g3_b20st" } else { "g3_b20" }
$status = "logs/$($prefix)_arena_s$Seed.status"
function Fail([string]$why, [int]$code = 1) {
    if (-not $DryRun) { "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"
    exit $code
}
if ($ST) {
    $tag = @{ 1 = "t91"; 2 = "t92" }[$Seed]
    $arenaSeed = @{ 1 = 20261433; 2 = 20261434 }[$Seed]
} else {
    $tag = @{ 1 = "t89"; 2 = "t90" }[$Seed]
    $arenaSeed = @{ 1 = 20261431; 2 = 20261432 }[$Seed]
}
$nameA = "g3-b18s$Seed"
$nameB = "g3-b20s$Seed"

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
Write-Host "=== $(Get-Date -Format s) $nameB gegen $nameA (Tag $tag), Arena-Seed $arenaSeed, ST $([int][bool]$ST), zwei Paesse, roh"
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
