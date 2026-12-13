# Netz-Tiling S2, Schritt 1: Sims-Stufe der Minisuche per Arena waehlen (evaluations/PREREG_entity_net_tiling.md par.4i-a,
# g2-b23 Nr. 1 und "Gemeinsam fuer beide Arme"). Gleiches S1-Netz g2-b16sN (tiling_policy 1) auf BEIDEN Seiten, die Specs
# unterscheiden sich nur in `tiling_search_sims`. GESPIEGELT nach Stammdatei par.7a: Referenz = Seite A (32 Sims,
# g2-b103sN), Kandidat = Seite B; H1 des SPRT (p1 0,65) heisst "Referenz besser".
#   Kennung   tiling_search_sims   Seite   Tag (s1 / s2)
#   g2-b103   32                   A       (Referenz)
#   g2-b101   8                    B       t70 / t71
#   g2-b102   16                   B       t72 / t73
# Regel "nicht deutlich schlechter": kein Seed auf H1 gegen B, gepoolter Block-z > -1,96, Margin-KI nicht ganz unter -3
# Punkten je Partie; die KLEINSTE Stufe, die besteht, traegt Training und Abnahme von g2-b23.
# Aufbau: 400 Sims, c_puct 1,5, Block 5, SPRT p0 0,5 gegen p1 0,65, Deckel 200 Paare (kein --fixed-length), sequential,
# --log-games, --resume (Zwischenstand nach jedem Block). Ein Arena-Seed je Seed fuer beide Stufen (gleiche Partien).
# Voraussetzung: Wheel mit dem Spec-Feld tiling_search_sims (Merge e1008d37 oder neuer), sonst lehnt die Engine die Spec ab.
# -Smoke: 3 Paare g2-b101 gegen g2-b103 (der einzige Block hat dann 3 Paare, paired_gating.py:960;
# Pruefung der Logzeile [tiling_s2] und der Laufzeit je Partie).
# Fertige Artefakte werden uebersprungen. Status: logs/g3_s2_sims_stage_s<N>.status
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   pwsh -NoProfile -File tools/chains/entity_g3_s2_sims_stage.ps1 -Seed 1 [-Smoke] [-Threads 14]
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [int]$Threads = 14,
    [switch]$Smoke
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$status = "logs/g3_s2_sims_stage_s$Seed.status"
function Fail([string]$why, [int]$code = 1) {
    "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status
    Write-Host "FEHLER: $why"
    exit $code
}
$arenaSeed = @{ 1 = 20261361; 2 = 20261362 }[$Seed]
$refName = "g2-b103s$Seed"
$refSpec = "models/$refName.spec.json"
$model = "models/alphazero_g2-b16s$($Seed)_leafeu.onnx"
# Kennung, Sims, Tag
$arms = @(@("g2-b101", 8, "t$(70 + $Seed - 1)"), @("g2-b102", 16, "t$(72 + $Seed - 1)"))

$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" 2 }
$busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|self_play\.py' })
if ($busy.Count -gt 0) { Fail "andere Arena oder Erzeugung laeuft (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" 2 }
foreach ($f in @($model, $refSpec)) { if (-not (Test-Path $f)) { Fail "fehlt: $f" 2 } }
foreach ($a in $arms) { $sp = "models/$($a[0])s$Seed.spec.json"; if (-not (Test-Path $sp)) { Fail "fehlt: $sp" 2 } }
& python -X utf8 -c "import mosaic_rust, sys; sys.exit(0)"
if ($LASTEXITCODE -ne 0) { Fail "mosaic_rust nicht importierbar" 2 }
$env:MOSAIC_ENTITY_NATIVE = "1"

function Invoke-Arena([string]$name, [string]$out, [int]$pairs) {
    & python -X utf8 -u tools/paired_gating.py --model-a $model --model-b $model --name-a $refName --name-b $name `
        --spec-a $refSpec --spec-b "models/$name.spec.json" --max-pairs $pairs --sims 400 --c-puct 1.5 --block-size 5 `
        --h1 0.65 --seed $arenaSeed --threads $Threads --board-calls sequential --log-games --resume --no-promote-winner --out $out
    if ($LASTEXITCODE -ne 0) { Fail "Arena $name endete mit Code $LASTEXITCODE" $LASTEXITCODE }
}

if ($Smoke) {
    $out = "evaluations/artifacts/smoke_s2_sims_g2-b101s$($Seed)_vs_$($refName)_s$arenaSeed.json"
    if (Test-Path $out) { Fail "liegt schon: $out" 2 }
    "laeuft smoke seit $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== $(Get-Date -Format s) Smoke S2-Sims: g2-b101s$Seed (8 Sims) gegen $refName (32 Sims), 3 Paare"
    Invoke-Arena "g2-b101s$Seed" $out 3
    "fertig smoke $(Get-Date -Format s)" | Set-Content $status
    exit 0
}

foreach ($a in $arms) {
    $name = "$($a[0])s$Seed"; $sims = $a[1]; $tag = $a[2]
    $out = "evaluations/artifacts/s2_sims_$($tag)_$($name)_vs_$($refName)_s$($arenaSeed)_sprt200.json"
    if (Test-Path $out) { Write-Host "=== $name liegt schon: $out, uebersprungen"; continue }
    "laeuft $name ($sims Sims, Tag $tag) seit $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== $(Get-Date -Format s) $name ($sims Sims, Tag $tag) gegen $refName (32 Sims), Seed $arenaSeed"
    Invoke-Arena $name $out 200
    $base = "evaluations/artifacts/s2_sims_$($tag)_$name"
    & python -X utf8 tools/probes/arena_round_breakdown.py $out --out "$($base)_rounds.json"
    if ($LASTEXITCODE -ne 0) { Fail "Rundenauswertung $name ($LASTEXITCODE)" $LASTEXITCODE }
    & python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "$($base)_columns.json"
    if ($LASTEXITCODE -ne 0) { Fail "Spaltensonde $name ($LASTEXITCODE)" $LASTEXITCODE }
    & python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "$($base)_plate_points.json"
    if ($LASTEXITCODE -ne 0) { Fail "Plattenpunkte $name ($LASTEXITCODE)" $LASTEXITCODE }
    & python -X utf8 tools/probes/tiling_s0_from_arena.py $out --out "$($base)_tiling.json"
    if ($LASTEXITCODE -ne 0) { Fail "Tiling-Zaehler $name ($LASTEXITCODE)" $LASTEXITCODE }
}
"fertig $(Get-Date -Format s) beide Stufen Seed $Seed" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) S2-Sims-Stufe Seed $Seed fertig"
