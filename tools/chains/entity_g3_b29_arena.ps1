# Folgearm Loeser-Ziel-Kopf, Rumpfstand Epoche 4 (evaluations/PREREG_entity_solver_target_head.md par.11; Hebel 3 in
# evaluations/PREREG_entity_net_tiling.md par.4i-h-5): Arena g3-b29sN (Seite B, Netz ohne Loeser-Eingaenge, Rumpf g3-b19sN
# Epoche 4) gegen g3-b14sN oder g3-b18sN (Seite A), Seed gegen Seed.
# -Ref b14: Arena 1 "traegt der Kopf?", Aufbau wortgleich zur zurueckgebauten Kette entity_g3_b19_arena.ps1 (124d80ef^):
#   zwei Paesse roh (single_pass_other_val 0), KEIN ST auf beiden Seiten. Traegt: gepoolte Margin B-A ueber 80 Bloecke
#   positiv mit z >= 2.
# -Ref b18: Arena 2, Einordnung in die Hebel-Reihe (Bericht, kein Tor): Seite B mit ST (tiling_leaf_enumeration 1), Seite A
#   g3-b18sN unveraendert, Form und ARENA-SEEDS wie t91/t92 (entity_g3_b20_arena.ps1 -ST), gepaart je Block gegen t91/t92.
# 200 Paare fester Laenge @400, c_puct 1,5, Block 5, nativ, sequential, --log-games, --no-promote-winner, sechs Kennzahlen
# plus Runden und Chip-Nutzung. Jede MOSAIC_*-Variable ausser MOSAIC_ENTITY_NATIVE ist verboten (die Engine erkennt das
# 798er-Netz an der Flach-Breite).
# Tags / Arena-Seeds (gegreppt 2026-12-17 ueber tools/chains, evaluations/*.md, logs/, Artefakt-Dateinamen und die
# Git-Historie unter tools/; t98-t101 frei, Treffer nur fremde Modellnamen "entity_t98_*"; 20261438/39 nur in
# logs/seed_corpus_gen_20260822.log, einer Korpus-Seed-Liste, wie beim Praezedenzfall entity_g3_b20_arena.ps1):
#   -Ref b14: Seed 1 -> t98 / 20261438, Seed 2 -> t99 / 20261439.
#   -Ref b18: Seed 1 -> t100 / 20261433 (wie t91), Seed 2 -> t101 / 20261434 (wie t92).
# Artefakte: evaluations/artifacts/g3_b29_vs_<ref>_<tag>_p2_g3-b29sN_vs_g3-<ref>sN_s<arenaSeed>_fixed200.json plus
# ..._{rounds,columns,plate_points,chips}.json. Liegt das Artefakt schon, Abbruch.
# Status: logs/g3_b29_vs_<ref>_arena_s<N>.status. -Threads 16 ist der Standard der zweiten Maschine.
# Rueckbau gehoert zum Verdikt (par.11): diese Kette geht mit dem Verdikt wieder raus.
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung, NUR auf Wort des Nutzers:
#   pwsh -NoProfile -File tools/chains/entity_g3_b29_arena.ps1 -Seed 1 -Ref b14 [-Threads 16] [-DryRun]
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [Parameter(Mandatory = $true)][ValidateSet("b14", "b18")][string]$Ref,
    [int]$Threads = 16,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$prefix = "g3_b29_vs_$Ref"
$status = "logs/$($prefix)_arena_s$Seed.status"
function Fail([string]$why, [int]$code = 1) {
    if (-not $DryRun) { "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"
    exit $code
}
if ($Ref -eq "b14") {
    $tag = @{ 1 = "t98"; 2 = "t99" }[$Seed]
    $arenaSeed = @{ 1 = 20261438; 2 = 20261439 }[$Seed]
    $stB = 0
} else {
    $tag = @{ 1 = "t100"; 2 = "t101" }[$Seed]
    $arenaSeed = @{ 1 = 20261433; 2 = 20261434 }[$Seed]
    $stB = 1
}
$nameA = "g3-$($Ref)s$Seed"
$nameB = "g3-b29s$Seed"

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
$specB = New-PassSpec $nameB $stB
$arenaArgs = @("-X", "utf8", "-u", "tools/paired_gating.py",
    "--model-a", "models/alphazero_$($nameA)_leafeu.onnx", "--model-b", "models/alphazero_$($nameB)_leafeu.onnx",
    "--name-a", $nameA, "--name-b", $nameB, "--spec-a", $specA, "--spec-b", $specB,
    "--max-pairs", "200", "--fixed-length", "--sims", "400", "--c-puct", "1.5", "--block-size", "5",
    "--h1", "0.65", "--seed", "$arenaSeed", "--threads", "$Threads", "--board-calls", "sequential",
    "--log-games", "--no-promote-winner", "--out", $out)
if ($DryRun) { Write-Host "DRY-RUN Tag ${tag} ST-B ${stB}: python $($arenaArgs -join ' ')"; exit 0 }

$t0 = Get-Date
"laeuft $nameB gegen $nameA Tag $tag Arena-Seed $arenaSeed ST-B $stB seit $(Get-Date -Format s)" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) $nameB gegen $nameA (Tag $tag), Arena-Seed $arenaSeed, ST-B $stB, zwei Paesse, roh"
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
