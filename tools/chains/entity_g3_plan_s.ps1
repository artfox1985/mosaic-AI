# g3 Plan S: sieben gepaarte Arenen je Seed auf dem Erzeuger g2-b87 (evaluations/PREREG_entity_g3_experiment_plan.md
# par.5, par.6, par.8 Nr. 8, Fahrplan par.10.3 Phase 2). Seite A = gestauchter Erzeuger g2-b90sN (Blattwert E[u], zwei
# Paesse, Reuse aus, Profil v23), Seite B = Spec des Laufs. S1 = A gegen A, per Aufbau 0, wird nicht gespielt.
#   Lauf  Kennung  A Blattwert  B Einpass  C Reuse  D Profil   Tag (s1 / s2)
#   S2    g2-b94   p            aus        aus      neu        t20 / t27
#   S3    g2-b95   eu           an         aus      neu        t21 / t28
#   S4    g2-b96   p            an         aus      alt        t22 / t29
#   S5    g2-b97   eu           aus        an       neu        t23 / t30
#   S6    g2-b98   p            aus        an       alt        t24 / t31
#   S7    g2-b99   eu           an         an       alt        t25 / t32
#   S8    g2-b100  p            an         an       neu        t26 / t33
# Faktor A steckt im ONNX (alphazero_g2-b87sN_leafp.onnx, export_onnx.py --margin-leaf-mode p; nativ gelesen,
# engine/src/entity_infer.rs MarginLeaf), B/C/D in der Spec (single_pass_other_val, tree_reuse + tree_reuse_round5,
# envelope_profile). Spec von Seite A ohne diese Felder: dann gilt die Umgebung, darum darf keine MOSAIC_*-Variable
# ausser MOSAIC_ENTITY_NATIVE gesetzt sein.
# Aufbau wie die g2-b87-Tessa-Arena: 400 Sims, c_puct 1,5, Block 5, 200 Paare fest, sequential, --log-games.
# Ein Arena-Seed je Plan-S-Seed fuer alle sieben Laeufe (gleiche Partien, Laeufe untereinander gepaart).
# -Smoke: 5 Paare S5 (nur Reuse) gegen A, Pruefung der Logzeile [tree_reuse] (Fahrplan Phase 2, erster Schritt).
# Fertige Artefakte werden uebersprungen (Wiederanlauf). Status: logs/g3_plan_s_s<N>.status
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   pwsh -NoProfile -File tools/chains/entity_g3_plan_s.ps1 -Seed 1 [-Smoke]
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [int]$Threads = 14,
    [switch]$Smoke
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$status = "logs/g3_plan_s_s$Seed.status"
function Fail([string]$why, [int]$code = 1) {
    "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status
    Write-Host "FEHLER: $why"
    exit $code
}
$arenaSeed = @{ 1 = 20261341; 2 = 20261342 }[$Seed]
$runs = @(
    @("S2", "g2-b94", "p", 20), @("S3", "g2-b95", "eu", 21), @("S4", "g2-b96", "p", 22), @("S5", "g2-b97", "eu", 23),
    @("S6", "g2-b98", "p", 24), @("S7", "g2-b99", "eu", 25), @("S8", "g2-b100", "p", 26)
)
$refName = "g2-b90s$Seed"
$refModel = "models/alphazero_g2-b87s$($Seed)_leafeu.onnx"
$refSpec = "models/$refName.spec.json"

$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" 2 }
$busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|self_play\.py' })
if ($busy.Count -gt 0) { Fail "andere Arena oder Erzeugung laeuft (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" 2 }
foreach ($f in @($refModel, $refSpec, "models/alphazero_g2-b87s$($Seed)_leafp.onnx")) { if (-not (Test-Path $f)) { Fail "fehlt: $f" 2 } }
foreach ($r in $runs) { $sp = "models/$($r[1])s$Seed.spec.json"; if (-not (Test-Path $sp)) { Fail "fehlt: $sp" 2 } }
$env:MOSAIC_ENTITY_NATIVE = "1"

function Invoke-Arena([string]$name, [string]$leaf, [string]$out, [int]$pairs) {
    $model = "models/alphazero_g2-b87s$($Seed)_leaf$leaf.onnx"
    $spec = "models/$name.spec.json"
    & python -X utf8 -u tools/paired_gating.py --model-a $refModel --model-b $model --name-a $refName --name-b $name `
        --spec-a $refSpec --spec-b $spec --max-pairs $pairs --fixed-length --sims 400 --c-puct 1.5 --block-size 5 `
        --h1 0.65 --seed $arenaSeed --threads $Threads --board-calls sequential --log-games --no-promote-winner --out $out
    if ($LASTEXITCODE -ne 0) { Fail "Arena $name endete mit Code $LASTEXITCODE" $LASTEXITCODE }
}

if ($Smoke) {
    $out = "evaluations/artifacts/smoke_plan_s_reuse_g2-b97s$($Seed)_s$arenaSeed.json"
    if (Test-Path $out) { Fail "liegt schon: $out" 2 }
    "laeuft smoke seit $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== $(Get-Date -Format s) Smoke Tree Reuse: g2-b97s$Seed (nur Reuse) gegen $refName, 5 Paare"
    Invoke-Arena "g2-b97s$Seed" "eu" $out 5
    "fertig smoke $(Get-Date -Format s)" | Set-Content $status
    exit 0
}

foreach ($r in $runs) {
    $run = $r[0]; $name = "$($r[1])s$Seed"; $leaf = $r[2]; $tag = "t$($r[3] + 7 * ($Seed - 1))"
    $out = "evaluations/artifacts/plan_s_$($tag)_$($name)_vs_$($refName)_s$($arenaSeed)_fixed200.json"
    if (Test-Path $out) { Write-Host "=== $run ($name) liegt schon: $out, uebersprungen"; continue }
    "laeuft $run $name seit $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== $(Get-Date -Format s) $run $name (Blattwert $leaf, Tag $tag) gegen $refName, Seed $arenaSeed"
    Invoke-Arena $name $leaf $out 200
    $base = "evaluations/artifacts/plan_s_$($tag)_$name"
    & python -X utf8 tools/probes/arena_round_breakdown.py $out --out "$($base)_rounds.json"
    if ($LASTEXITCODE -ne 0) { Fail "Rundenauswertung $name ($LASTEXITCODE)" $LASTEXITCODE }
    & python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "$($base)_columns.json"
    if ($LASTEXITCODE -ne 0) { Fail "Spaltensonde $name ($LASTEXITCODE)" $LASTEXITCODE }
    & python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "$($base)_plate_points.json"
    if ($LASTEXITCODE -ne 0) { Fail "Plattenpunkte $name ($LASTEXITCODE)" $LASTEXITCODE }
}
"fertig $(Get-Date -Format s) alle sieben Laeufe Seed $Seed" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) Plan S Seed $Seed fertig"
