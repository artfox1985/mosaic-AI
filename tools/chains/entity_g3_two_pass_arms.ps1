# g3 par.12b Stufe 2: drei gepaarte Arenen je Seed, Arme S, Z-d, E+ (evaluations/PREREG_entity_g3_experiment_plan.md,
# Abschnitt "par.12b Stufe 2: Festlegung VOR Bau und Lauf"). Seite A = Z = Bestand (Spec models/g2-b90sN.spec.json,
# zwei Paesse), Seite B = Spec des Arms; beide Seiten auf models/alphazero_g2-b87sN_leafeu.onnx.
#   Arm    Kennung   Tag s1 / s2   Spec-Aenderung gegen g2-b90sN
#   S      g2-b104   t50 / t51     two_pass_symmetric 1
#   Zd     g2-b105   t52 / t53     two_pass_max_depth 2
#   Eplus  g2-b106   t54 / t55     single_pass_other_val 1, Sims-Budgets mal f (f gemessen, two_pass_arm_cost.json)
# Arena-Seeds: 20261371 (Seed 1), 20261372 (Seed 2), fuer alle drei Arme gleich (gepaart ueber die Arme).
# Aufbau wie Plan S (entity_g3_plan_s.ps1): 400 Sims, c_puct 1,5, Block 5, 200 Paare FESTER Laenge (--fixed-length,
# kein SPRT-Stopp), sequential, --log-games, --no-promote-winner. Beim Arm Eplus ist der nominelle Parameter
# --sims-b gleich r5_net_sims der Arm-Spec (= 400 mal f), wie ihn die Kostenmessung mitskaliert hat.
# Nach jeder Arena die Standard-Kennzahlen (Runden, Spalten, Plattenpunkte) wie Plan S.
# Wiederanlauf: fertige Artefakte werden uebersprungen, eine unterbrochene Arena setzt per --resume ab dem naechsten
# Block fort (Zwischenstand <out>.partial.json). Abbruch vor dem ersten Lauf bei gesetzten MOSAIC_*-Variablen (ausser
# MOSAIC_ENTITY_NATIVE), laufender anderer Arena/Erzeugung oder fehlenden Dateien. Status: logs/g3_two_pass_arms_s<N>.status
# -Smoke: 3 Paare je angeforderten Arm, erster Arena-Seed, nur Aufbaupruefung (Artefakt smoke_two_pass_*).
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   pwsh -NoProfile -File tools/chains/entity_g3_two_pass_arms.ps1 -Seed 1 [-Arms S,Zd,Eplus] [-Smoke] [-Threads 14]
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [string[]]$Arms = @("S", "Zd", "Eplus"),
    [int]$Threads = 14,
    [switch]$Smoke
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$status = "logs/g3_two_pass_arms_s$Seed.status"
function Fail([string]$why, [int]$code = 1) {
    "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status
    Write-Host "FEHLER: $why"
    exit $code
}
# -File reicht "S,Zd" als EINE Zeichenkette durch: am Komma aufspalten
$Arms = @($Arms | ForEach-Object { $_ -split ',' } | ForEach-Object { $_.Trim() } | Where-Object { $_ -ne "" })
$table = [ordered]@{ S = @("g2-b104", 50); Zd = @("g2-b105", 52); Eplus = @("g2-b106", 54) }
if ($Arms.Count -eq 0) { Fail "kein Arm angefordert" 2 }
foreach ($a in $Arms) { if (-not $table.Contains($a)) { Fail "unbekannter Arm: $a (erlaubt: $($table.Keys -join ', '))" 2 } }
$arenaSeed = @{ 1 = 20261371; 2 = 20261372 }[$Seed]
$refName = "g2-b90s$Seed"
$refModel = "models/alphazero_g2-b87s$($Seed)_leafeu.onnx"
$refSpec = "models/$refName.spec.json"

$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" 2 }
$busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|self_play\.py' })
if ($busy.Count -gt 0) { Fail "andere Arena oder Erzeugung laeuft (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" 2 }
$missing = @()
foreach ($f in @($refModel, $refSpec)) { if (-not (Test-Path $f)) { $missing += $f } }
foreach ($a in $Arms) { $sp = "models/$($table[$a][0])s$Seed.spec.json"; if (-not (Test-Path $sp)) { $missing += $sp } }
if ($missing.Count -gt 0) { Fail "fehlt: $($missing -join ', ')" 2 }
$env:MOSAIC_ENTITY_NATIVE = "1"

function Invoke-Arena([string]$name, [string]$arm, [string]$out, [int]$pairs) {
    $spec = "models/$name.spec.json"
    $simsB = 400
    if ($arm -eq "Eplus") {
        # nomineller Parameter der Arm-Seite: 400 mal f = r5_net_sims der Arm-Spec (Kostenmessung skaliert ihn mit)
        $simsB = [int](& python -X utf8 -c "import json,sys; print(int(json.load(open(sys.argv[1],encoding='utf-8'))['r5_net_sims']))" $spec)
        if ($LASTEXITCODE -ne 0) { Fail "r5_net_sims aus $spec nicht lesbar" $LASTEXITCODE }
    }
    & python -X utf8 -u tools/paired_gating.py --model-a $refModel --model-b $refModel --name-a $refName --name-b $name `
        --spec-a $refSpec --spec-b $spec --max-pairs $pairs --fixed-length --sims-a 400 --sims-b $simsB --c-puct 1.5 --block-size 5 `
        --h1 0.65 --seed $arenaSeed --threads $Threads --board-calls sequential --log-games --no-promote-winner --resume --out $out
    if ($LASTEXITCODE -ne 0) { Fail "Arena $name endete mit Code $LASTEXITCODE" $LASTEXITCODE }
}

$t0 = Get-Date
foreach ($a in $Arms) {
    $name = "$($table[$a][0])s$Seed"
    $tag = "t$($table[$a][1] + ($Seed - 1))"
    if ($Smoke) {
        $out = "evaluations/artifacts/smoke_two_pass_$($a)_$($name)_vs_$($refName)_s$($arenaSeed).json"
        if (Test-Path $out) { Fail "liegt schon: $out" 2 }
        "laeuft smoke $a $name seit $(Get-Date -Format s)" | Set-Content $status
        Write-Host "=== $(Get-Date -Format s) Smoke $a ($name) gegen $refName, 3 Paare, Seed $arenaSeed"
        Invoke-Arena $name $a $out 3
        continue
    }
    $out = "evaluations/artifacts/two_pass_arms_$($tag)_$($name)_vs_$($refName)_s$($arenaSeed)_fixed200.json"
    $base = "evaluations/artifacts/two_pass_arms_$($tag)_$name"
    if (Test-Path $out) { Write-Host "=== $a ($name) liegt schon: $out, Arena uebersprungen" }
    else {
        "laeuft $a $name seit $(Get-Date -Format s)" | Set-Content $status
        Write-Host "=== $(Get-Date -Format s) $a $name (Tag $tag) gegen $refName, Seed $arenaSeed"
        Invoke-Arena $name $a $out 200
    }
    if (-not (Test-Path "$($base)_rounds.json")) {
        & python -X utf8 tools/probes/arena_round_breakdown.py $out --out "$($base)_rounds.json"
        if ($LASTEXITCODE -ne 0) { Fail "Rundenauswertung $name ($LASTEXITCODE)" $LASTEXITCODE }
    }
    if (-not (Test-Path "$($base)_columns.json")) {
        & python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "$($base)_columns.json"
        if ($LASTEXITCODE -ne 0) { Fail "Spaltensonde $name ($LASTEXITCODE)" $LASTEXITCODE }
    }
    if (-not (Test-Path "$($base)_plate_points.json")) {
        & python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "$($base)_plate_points.json"
        if ($LASTEXITCODE -ne 0) { Fail "Plattenpunkte $name ($LASTEXITCODE)" $LASTEXITCODE }
    }
}
if ($Smoke) {
    "fertig smoke $($Arms -join ',') $(Get-Date -Format s) wanduhr_s $([int]((Get-Date) - $t0).TotalSeconds)" | Set-Content $status
    exit 0
}
"fertig $(Get-Date -Format s) Arme $($Arms -join ',') Seed $Seed wanduhr_s $([int]((Get-Date) - $t0).TotalSeconds)" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) Zwei-Pass-Arme Seed $Seed fertig"
