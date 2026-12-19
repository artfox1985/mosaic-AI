# g4-Paket ohne Kopf-Ast gegen Tessa: Arena g3-b06sN (Seite A, Fenster 52.000 plus Chip-Gedaechtnis, Loeser-Eingaben,
# S0-Tiling) gegen tessa_live (Seite B, models/alphazero_v35-b16_brierbest.onnx), Seed fuer Seed
# (evaluations/PREREG_entity_g4_experiment_plan.md par.9a; Nutzer 2026-12-15: "dann lass das paket ohne kopf ast gegen
# tessa spielen"). Aufbau wie die g2-b87-Tessa-Arena (tools/chains/entity_g2_b87_tessa_remote.md: 200 Paare fester Laenge
# @400, c_puct 1,5, Block 5, h1 0,65, sequential, nativ, --log-games, --no-promote-winner), Unterschied: Seite A in der
# g3-Arenaform zwei Paesse roh (Spec-Feld single_pass_other_val 0, Kopie unter evaluations/artifacts/g3_b06_tessa_specs/);
# Tessa in ihrer eigenen Spec unveraendert. Jede MOSAIC_*-Variable ausser MOSAIC_ENTITY_NATIVE ist verboten.
# Tags / Arena-Seeds (vor dem Bau gegreppt, frei): Seed 1 -> t78 / 20261397, Seed 2 -> t79 / 20261398.
# -Candidate b18 (2026-12-17, Nutzer: "b06 hat gegen tessa gespielt und nicht b18. sprich wir brauchen noch eine kante
# gegen tessa"): Champion-Kandidat g3-b18s2 gegen Tessa, nur Seed 2 -> t97 / 20261437 (vor dem Bau gegreppt, frei);
# sonst gleicher Aufbau, Spec-Kopie unter evaluations/artifacts/g3_b18_tessa_specs/, Status logs/g3_b18_tessa_arena_s2.status.
# -Candidate b30 (2026-12-19, Nutzer: "danach brauchen wir also noch tessa mit weg-a gegen g3-b30. dann sollte alles sauber
# sein"): g3-b30sN (ohne Loeser-Eingaben, Reihen-Info) gegen Tessa auf dem Weg-A-Wheel, nach der Bruecken-Kante
# tools/chains/bridge_tessa_wega.ps1 (PREREG_entity_net_tiling.md par.4i-h-11). Seed 1 -> t106 / 20261461, Seed 2 -> t107 /
# 20261462 (gegreppt: einzige Treffer in logs/seed_corpus_gen_20260822.log, der Korpus-Seed-Liste, wie bei t97);
# Status logs/g3_b30_tessa_arena_s<N>.status. Das Register fuehrt Tessa hier als eigenen Knoten v35-b16_wega.
# Auswertung je Seed: sechs Standard-Kennzahlen (Runden, Spalten, Plattenpunkte) plus Chip-Nutzung Runde 1-4.
# Artefakte: evaluations/artifacts/g3_b06_tessa_<tag>_g3-b06sN_vs_tessa_live_s<arenaSeed>_fixed200.json plus
# ..._{rounds,columns,plate_points,chips}.json. Liegt das Artefakt schon, Abbruch.
# Status: logs/g3_b06_tessa_arena_s<N>.status ("laeuft ...", "fertig ... wanduhr_s ...", "FEHLER ...").
# -DryRun: nur Vorpruefungen und Befehl ausgeben, ohne Lauf und ohne Status.
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung, NUR auf Wort des Nutzers:
#   pwsh -NoProfile -File tools/chains/entity_g3_b06_tessa_arena.ps1 -Seed 1 [-DryRun]
#   pwsh -NoProfile -File tools/chains/entity_g3_b06_tessa_arena.ps1 -Candidate b18 -Seed 2 [-DryRun]
#   pwsh -NoProfile -File tools/chains/entity_g3_b06_tessa_arena.ps1 -Candidate b30 -Seed 1 [-DryRun]
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [ValidateSet("b06", "b18", "b30")][string]$Candidate = "b06",
    [int]$Threads = 14,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
if ($Candidate -eq "b18" -and $Seed -ne 2) { Write-Host "FEHLER: -Candidate b18 nur mit -Seed 2 (Champion-Kandidat g3-b18s2)"; exit 2 }
$prefix = "g3_$($Candidate)_tessa"
$status = "logs/$($prefix)_arena_s$Seed.status"
function Fail([string]$why, [int]$code = 1) {
    if (-not $DryRun) { "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"
    exit $code
}
if ($Candidate -eq "b18") { $tag = "t97"; $arenaSeed = 20261437 }
elseif ($Candidate -eq "b30") { $tag = @{ 1 = "t106"; 2 = "t107" }[$Seed]; $arenaSeed = @{ 1 = 20261461; 2 = 20261462 }[$Seed] }
else { $tag = @{ 1 = "t78"; 2 = "t79" }[$Seed]; $arenaSeed = @{ 1 = 20261397; 2 = 20261398 }[$Seed] }
$nameA = "g3-$($Candidate)s$Seed"
$nameB = "tessa_live"
$modelB = "models/alphazero_v35-b16_brierbest.onnx"
$specB = "models/v35-b16_brierbest.spec.json"

$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" 2 }
$missing = @()
foreach ($f in @("models/alphazero_$($nameA)_leafeu.onnx", "models/$nameA.spec.json", $modelB, $specB)) { if (-not (Test-Path $f)) { $missing += $f } }
if ($missing.Count -gt 0) {
    if ($DryRun) { Write-Host "WARNUNG: fehlt: $($missing -join ', ')" } else { Fail "fehlt: $($missing -join ', ')" 2 }
}
$out = "evaluations/artifacts/$($prefix)_$($tag)_$($nameA)_vs_$($nameB)_s$($arenaSeed)_fixed200.json"
if (Test-Path $out) { Fail "liegt schon: $out" 2 }
if (-not $DryRun) {
    $busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|self_play\.py' })
    if ($busy.Count -gt 0) { Fail "andere Arena oder Erzeugung laeuft (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" 2 }
}
$env:MOSAIC_ENTITY_NATIVE = "1"

$specDir = "evaluations/artifacts/$($prefix)_specs"
$specA = "$specDir/p2_$nameA.spec.json"
if (-not $DryRun) {
    New-Item -ItemType Directory -Force $specDir | Out-Null
    & python -X utf8 -c "import json,sys; d=json.load(open(sys.argv[1],encoding='utf-8')); d['single_pass_other_val']=0; json.dump(d,open(sys.argv[2],'w',encoding='utf-8'),indent=2)" "models/$nameA.spec.json" $specA
    if ($LASTEXITCODE -ne 0) { Fail "Spec-Variante $nameA ($LASTEXITCODE)" $LASTEXITCODE }
}
$arenaArgs = @("-X", "utf8", "-u", "tools/paired_gating.py",
    "--model-a", "models/alphazero_$($nameA)_leafeu.onnx", "--model-b", $modelB,
    "--name-a", $nameA, "--name-b", $nameB, "--spec-a", $specA, "--spec-b", $specB,
    "--max-pairs", "200", "--fixed-length", "--sims", "400", "--c-puct", "1.5", "--block-size", "5",
    "--h1", "0.65", "--seed", "$arenaSeed", "--threads", "$Threads", "--board-calls", "sequential",
    "--log-games", "--no-promote-winner", "--out", $out)
if ($DryRun) { Write-Host "DRY-RUN Tag ${tag}: python $($arenaArgs -join ' ')"; exit 0 }

$t0 = Get-Date
"laeuft $nameA gegen $nameB Tag $tag Arena-Seed $arenaSeed seit $(Get-Date -Format s)" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) $nameA gegen $nameB (Tag $tag), Arena-Seed $arenaSeed"
& python @arenaArgs
if ($LASTEXITCODE -ne 0) { Fail "Arena endete mit Code $LASTEXITCODE" $LASTEXITCODE }
$base = "evaluations/artifacts/$($prefix)_$($tag)_$($nameA)_s$($arenaSeed)"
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
