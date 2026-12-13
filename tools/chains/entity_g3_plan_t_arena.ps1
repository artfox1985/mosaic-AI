# g3 Plan T: Arenen je Zelle und Trainings-Seed (evaluations/PREREG_entity_g3_experiment_plan.md par.3 "Arena je Lauf",
# par.6 Leseregeln, par.10.3 Phase 3/4). Seite A = Erzeuger g2-b87sN (Netz leafeu), Seite B = Kandidat g3-bXXsN (Netz
# leafeu). PASS-EINSTELLUNG: Pflichtparameter -Passes 1|2 OHNE Default, wird vom Nutzer festgelegt (die Frage
# Einpass oder zwei Paesse fuer die Plan-T-Arenen ist NICHT entschieden; der Plan-S-Befund par.12 liegt beim Nutzer).
# Der Wert gilt fuer BEIDE Seiten gleich und wird ueber das Spec-Feld `single_pass_other_val` (Passes 1 -> 1,
# Passes 2 -> 0) gesetzt, nicht ueber die Umgebung: die Kette schreibt je Seite eine Spec-Variante
# evaluations/artifacts/plan_t_specs/p<Passes>_<name>.spec.json (Kopie der Spec der Zelle plus dieses Feld; die
# Quell-Specs tragen das Feld nicht) und verbietet jede MOSAIC_*-Variable ausser MOSAIC_ENTITY_NATIVE. Die
# Pass-Einstellung steht in den Artefaktnamen (_p1_ bzw. _p2_).
# Aufbau: 200 Paare fester Laenge @400, c_puct 1,5, Block 5, nativ, sequential, --log-games, --no-promote-winner,
# ZWEI Arena-Seeds je Trainings-Seed (gleich fuer alle Zellen, damit die Zellen untereinander gepaart sind).
# Tags und Seeds (je Zelle ein Tag je Trainings-Seed, beide Arena-Seeds darunter):
#   Zelle  Tag s1  Tag s2        Trainings-Seed 1: Arena-Seeds 20261351, 20261352
#   b01    t34     t42           Trainings-Seed 2: Arena-Seeds 20261353, 20261354
#   b02    t35     t43
#   b03    t36     t44
#   b04    t37     t45
#   b05    t38     t46
#   b06    t39     t47
#   b07    t40     t48
#   b08    t41     t49
# Artefakte: evaluations/artifacts/plan_t_<tag>_p<Passes>_g3-bXXsN_vs_g2-b87sN_s<arenaSeed>_fixed200.json plus
# plan_t_<tag>_p<Passes>_g3-bXXsN_s<arenaSeed>_{rounds,columns,plate_points}.json (die sechs Standard-Kennzahlen).
# Fertige Artefakte werden uebersprungen (Wiederanlauf). Status: logs/g3_plan_t_arena_s<N>.status
# ("laeuft ...", "fertig ... wanduhr_s ...", "FEHLER ..."). Fehlt ein Modell oder eine Spec einer angeforderten Zelle,
# bricht die Kette VOR dem ersten Lauf ab (Code 2).
# -Smoke: 5 Paare, erste angeforderte Zelle, erster Arena-Seed, nur Aufbaupruefung (Artefakt smoke_plan_t_*).
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   pwsh -NoProfile -File tools/chains/entity_g3_plan_t_arena.ps1 -Seed 1 -Passes <1|2> [-Cells b01,b02] [-Smoke]
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Passes,
    [string[]]$Cells = @("b01", "b02", "b03", "b04", "b05", "b06", "b07", "b08"),
    [int]$Threads = 14,
    [switch]$Smoke
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$status = "logs/g3_plan_t_arena_s$Seed.status"
function Fail([string]$why, [int]$code = 1) {
    "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status
    Write-Host "FEHLER: $why"
    exit $code
}
$allCells = @("b01", "b02", "b03", "b04", "b05", "b06", "b07", "b08")
# -File reicht "b01,b02" als EINE Zeichenkette durch: am Komma aufspalten
$Cells = @($Cells | ForEach-Object { $_ -split ',' } | ForEach-Object { $_.Trim() } | Where-Object { $_ -ne "" })
if ($Cells.Count -eq 0) { Fail "keine Zelle angefordert" 2 }
foreach ($c in $Cells) { if ($allCells -notcontains $c) { Fail "unbekannte Zelle: $c (erlaubt: $($allCells -join ', '))" 2 } }
$arenaSeeds = @{ 1 = @(20261351, 20261352); 2 = @(20261353, 20261354) }[$Seed]
$refName = "g2-b87s$Seed"
$refModel = "models/alphazero_$($refName)_leafeu.onnx"
$refSpec = "models/$refName.spec.json"

$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" 2 }
$busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|self_play\.py' })
if ($busy.Count -gt 0) { Fail "andere Arena oder Erzeugung laeuft (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" 2 }
$missing = @()
foreach ($f in @($refModel, $refSpec)) { if (-not (Test-Path $f)) { $missing += $f } }
foreach ($c in $Cells) {
    foreach ($f in @("models/alphazero_g3-$($c)s$($Seed)_leafeu.onnx", "models/g3-$($c)s$($Seed).spec.json")) {
        if (-not (Test-Path $f)) { $missing += $f }
    }
}
if ($missing.Count -gt 0) { Fail "fehlt: $($missing -join ', ')" 2 }
$env:MOSAIC_ENTITY_NATIVE = "1"

# Spec-Variante je Seite: Kopie der Quell-Spec plus single_pass_other_val (1 = Einpass, 0 = zwei Paesse)
function New-PassSpec([string]$name) {
    $dir = "evaluations/artifacts/plan_t_specs"
    New-Item -ItemType Directory -Force $dir | Out-Null
    $dst = "$dir/p$($Passes)_$name.spec.json"
    $flag = if ($Passes -eq 1) { 1 } else { 0 }
    & python -X utf8 -c "import json,sys; d=json.load(open(sys.argv[1],encoding='utf-8')); d['single_pass_other_val']=int(sys.argv[3]); json.dump(d,open(sys.argv[2],'w',encoding='utf-8'),indent=2)" "models/$name.spec.json" $dst $flag
    if ($LASTEXITCODE -ne 0) { Fail "Spec-Variante $name ($LASTEXITCODE)" $LASTEXITCODE }
    return $dst
}
function Invoke-Arena([string]$name, [string]$out, [int]$pairs, [int]$arenaSeed) {
    $model = "models/alphazero_$($name)_leafeu.onnx"
    $spec = New-PassSpec $name
    $refSpecP = New-PassSpec $refName
    & python -X utf8 -u tools/paired_gating.py --model-a $refModel --model-b $model --name-a $refName --name-b $name `
        --spec-a $refSpecP --spec-b $spec --max-pairs $pairs --fixed-length --sims 400 --c-puct 1.5 --block-size 5 `
        --h1 0.65 --seed $arenaSeed --threads $Threads --board-calls sequential --log-games --no-promote-winner --out $out
    if ($LASTEXITCODE -ne 0) { Fail "Arena $name endete mit Code $LASTEXITCODE" $LASTEXITCODE }
}

$t0 = Get-Date
if ($Smoke) {
    $name = "g3-$($Cells[0])s$Seed"
    $out = "evaluations/artifacts/smoke_plan_t_p$($Passes)_$($name)_vs_$($refName)_s$($arenaSeeds[0]).json"
    if (Test-Path $out) { Fail "liegt schon: $out" 2 }
    "laeuft smoke seit $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== $(Get-Date -Format s) Smoke (Passes $Passes): $name gegen $refName, 5 Paare, Seed $($arenaSeeds[0])"
    Invoke-Arena $name $out 5 $arenaSeeds[0]
    "fertig smoke $(Get-Date -Format s) wanduhr_s $([int]((Get-Date) - $t0).TotalSeconds)" | Set-Content $status
    exit 0
}

foreach ($c in $Cells) {
    $name = "g3-$($c)s$Seed"
    $tag = "t$(34 + [array]::IndexOf($allCells, $c) + 8 * ($Seed - 1))"
    foreach ($arenaSeed in $arenaSeeds) {
        $out = "evaluations/artifacts/plan_t_$($tag)_p$($Passes)_$($name)_vs_$($refName)_s$($arenaSeed)_fixed200.json"
        if (Test-Path $out) { Write-Host "=== $name Seed $arenaSeed liegt schon: $out, uebersprungen"; continue }
        "laeuft $name Tag $tag Arena-Seed $arenaSeed seit $(Get-Date -Format s)" | Set-Content $status
        Write-Host "=== $(Get-Date -Format s) $name (Tag $tag) gegen $refName, Arena-Seed $arenaSeed"
        Invoke-Arena $name $out 200 $arenaSeed
        $base = "evaluations/artifacts/plan_t_$($tag)_p$($Passes)_$($name)_s$($arenaSeed)"
        & python -X utf8 tools/probes/arena_round_breakdown.py $out --out "$($base)_rounds.json"
        if ($LASTEXITCODE -ne 0) { Fail "Rundenauswertung $name ($LASTEXITCODE)" $LASTEXITCODE }
        & python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "$($base)_columns.json"
        if ($LASTEXITCODE -ne 0) { Fail "Spaltensonde $name ($LASTEXITCODE)" $LASTEXITCODE }
        & python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "$($base)_plate_points.json"
        if ($LASTEXITCODE -ne 0) { Fail "Plattenpunkte $name ($LASTEXITCODE)" $LASTEXITCODE }
    }
}
"fertig $(Get-Date -Format s) Zellen $($Cells -join ',') Trainings-Seed $Seed wanduhr_s $([int]((Get-Date) - $t0).TotalSeconds)" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) Plan-T-Arenen Trainings-Seed $Seed fertig"
