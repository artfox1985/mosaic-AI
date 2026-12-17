# g3-b29sN: Loeser-Ziel-Kopf, Rumpfstand EPOCHE 4 (evaluations/PREREG_entity_solver_target_head.md par.11). Kein Rumpftraining:
# der Rumpf ist der vorhandene Checkpoint models/alphazero_g3-b19sN_p_ep4.pth aus dem Lauf g3-b19 (4 Epochen, Kopf-Signal dort
# doppelt so stark wie in Epoche 2). Die Kette faehrt nur die Folgestufen wie g3-b19 (Vorbild: tools/chains/entity_g3_b19.ps1
# in 124d80ef^, nach dem negativen Verdikt zurueckgebaut):
#  * A1, Stufe 1, Stufe 2, Export (leaf eu), native Paritaet: tools/chains/g3_block_stages.ps1, mit MOSAIC_NO_SOLVER_INPUTS 1
#    und dem 798er-Cache data/.cache_g3_26k_chip0_nosolver.h5 (round_block_probe.py --train-cache-file; die Rezeptklasse b19
#    nennt den 890er-Cache des Rumpfs, die Sonde gleicht Rezept und Manifest ab).
#  * Rezeptklasse b19 in models/entity_g3_train.recipe.json (das Manifest des Rumpfs nennt sie).
#  * Spec models/g3-b29sN.spec.json = Kopie der Spec von g3-b19sN (die selbst eine Kopie von g3-b01sN ist).
# Status: logs/g3_b29_s<N>.status; Laufzeit-Artefakt: evaluations/artifacts/g3_b29_runtime_s<N>.json.
# Start im Terminal-Tab aus dem Projektordner, ohne Pipe und ohne Umleitung, NUR auf Wort des Koordinators (GPU-Freigabe):
#   pwsh -NoProfile -File tools/chains/entity_g3_b29.ps1 -Seed 1
# -DryRun prueft die Vorbedingungen (meldet Fehlendes als Warnung) und druckt nur die Befehle.
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [ValidateRange(1, 55)][int]$Bound = 30,
    [ValidateSet("cuda", "cpu")][string]$Device = "cuda",
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$t0 = Get-Date
$name = "g3-b29s$Seed"
$srcName = "g3-b19s$Seed"
$status = "logs/g3_b29_s$Seed.status"
$runtimeOut = "evaluations/artifacts/g3_b29_runtime_s$Seed.json"
New-Item -ItemType Directory -Force logs | Out-Null
$script:step = "start"
$script:stepStart = Get-Date
$script:stepTimes = [ordered]@{}
function Close-Step { if ($script:step -ne "start") { $script:stepTimes[$script:step] = [math]::Round(((Get-Date) - $script:stepStart).TotalSeconds, 1) } }
function Set-Step([string]$s) {
    Close-Step
    $script:step = $s; $script:stepStart = Get-Date
    "laeuft $s seit $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== $(Get-Date -Format s) $name $s"
}
function Fail([string]$why, [int]$code = 1) {
    "FEHLER $($script:step) $code $(Get-Date -Format s)" | Set-Content $status
    Write-Host "FEHLER im Schritt $($script:step): $why"
    exit $code
}
function Assert-Ok([string]$what) { if ($LASTEXITCODE -ne 0) { Fail "$what fehlgeschlagen ($LASTEXITCODE); Kette haelt an (nicht reparieren, melden)" $LASTEXITCODE } }
function Format-Cmd([string[]]$pyArgs) { return "python " + ($pyArgs -join " ") }
. (Join-Path $PSScriptRoot "g3_block_stages.ps1")

# ---- (0) Vorbedingungen ----
$problems = @()
$recipePath = "models/entity_g3_train.recipe.json"
$cell = "b19"
$recipe = Get-Content $recipePath -Raw -Encoding utf8 | ConvertFrom-Json
if ($null -eq $recipe.classes.$cell) { $problems += "Klasse $cell fehlt im Rezept $recipePath (Gastcode, PREREG_entity_solver_target_head par.11)" }
$ckpt = "models/alphazero_$($srcName)_p_ep4.pth"
$s4Cache = "data/.cache_g3_26k_chip0_nosolver.h5"
$trainList = "data/window_entity_g3_26k_train.txt"
$valList = "data/window_entity_g3_val.txt"
$bp = Get-G3BlockPlan -Name $name -Ckpt $ckpt -RecipePath $recipePath -RecipeClass $cell -TrainList $trainList -ValList $valList `
    -Device $Device -Bound $Bound -Chip $false -TrainCache $s4Cache
$specSrc = "models/$srcName.spec.json"
$spec = "models/$name.spec.json"
foreach ($f in @($recipePath, $ckpt, $s4Cache, $trainList, $valList, $specSrc)) { if (-not (Test-Path $f)) { $problems += "fehlt: $f" } }
foreach ($f in ((Get-G3BlockTargets $bp) + @($spec, $runtimeOut))) { if (Test-Path $f) { $problems += "liegt schon: $f (nicht ueberschreiben, melden)" } }
$probeSrc = Get-Content "tools/probes/round_block_probe.py" -Raw -Encoding utf8
if ($probeSrc -notmatch '--train-cache-file') { $problems += "round_block_probe.py kennt --train-cache-file nicht (Gastcode fehlt)" }
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { $problems += "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" }
$busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'train\.py|round_block_probe|export_onnx|checkpoint_val_eval' })
if ($busy.Count -gt 0) { $problems += "GPU belegt (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" }
if ($problems.Count -gt 0) {
    foreach ($p in $problems) { Write-Host ($(if ($DryRun) { "WARNUNG: " } else { "ABBRUCH: " }) + $p) }
    if (-not $DryRun) { Fail ($problems -join "; ") 2 }
}

$s4Env = [ordered]@{ MOSAIC_NO_SOLVER_INPUTS = "1" }
Write-Host "=== $(Get-Date -Format s) $name (Rumpf $ckpt, Klasse $cell, Folgestufen-Cache $s4Cache, Geraet $Device)"
if ($DryRun) {
    Write-Host "[DryRun] Shell: $(($s4Env.Keys | ForEach-Object { "$_=$($s4Env[$_])" }) -join ' '); Remove-Item Env:MOSAIC_ENTITY_NATIVE"
    Write-G3BlockDryRun $bp
    Write-Host "[DryRun] Copy-Item $specSrc $spec"
    Write-Host "[DryRun] Laufzeit-Artefakt: $runtimeOut"
    exit 0
}
Remove-Item Env:MOSAIC_ENTITY_NATIVE -ErrorAction SilentlyContinue
foreach ($k in $s4Env.Keys) { Set-Item -Path "Env:$k" -Value $s4Env[$k] }
Invoke-G3BlockStages $bp
Copy-Item $specSrc $spec
Close-Step
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
$rt = [ordered]@{
    kette = "tools/chains/entity_g3_b29.ps1"; name = $name; rumpf = $ckpt
    laufzeit = [ordered]@{ wanduhr_s = $wall; cpu_s = $null; threads = $null; s_je_partie = $null
                           hinweis = "cpu_s und threads je Schritt in den Artefakten round_block_posttrain_*; Kette misst nur die Wanduhr" }
    schritte_wanduhr_s = $script:stepTimes
}
$rt | ConvertTo-Json -Depth 5 | Set-Content $runtimeOut -Encoding utf8
"fertig $(Get-Date -Format s) wanduhr_s $wall" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) $name fertig, Wanduhr $wall s"
