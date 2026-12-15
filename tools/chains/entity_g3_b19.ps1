# g3-b19sN: Loeser-Ziel-Kopf, EIN Training von der Fensterliste bis zum exportierten Netz
# (evaluations/PREREG_entity_solver_target_head.md par.3-par.5; Bau engine/py/solver_target_head.py, Rezeptklasse b19 in
# models/entity_g3_train.recipe.json). Ablauf wie g3-b14sN (tools/chains/entity_g3_b14.ps1); b19 ist b14 plus ein Hilfskopf NUR im Training.
# UNTERSCHIEDE zu b14:
#  * Der Rumpf liest den Bestands-Cache MIT Loeser-Werten (data/.cache_g3_26k_chip0.h5, Breite 890, Cache von g3-b01); das Netz hat
#    die Breite 798 und bekommt die 92 Loeser-Werte nur als Ziel des Kopfs. Darum KEIN Cache-Schritt: beide Caches muessen liegen
#    (der 890er fuer den Rumpf, der 798er data/.cache_g3_26k_chip0_nosolver.h5 von g3-b14 fuer die Folgestufen), sonst Abbruch.
#  * Der Rumpf laeuft OHNE MOSAIC_NO_SOLVER_INPUTS in der Shell; die Klasse b19 setzt MOSAIC_SOLVER_TARGET_HEAD 1 und
#    MOSAIC_NO_SOLVER_WARMSTART slice (die Kette prueft das vorab).
#  * Die Folgestufen (A1, Stufe 1, Stufe 2, Export, Paritaet; tools/chains/g3_block_stages.ps1) laufen auf dem 798er-Checkpoint
#    wie bei b14, also mit MOSAIC_NO_SOLVER_INPUTS 1 (die Kette setzt es NACH dem Rumpf in die Shell) und dem 798er-Cache.
#    Die Sonde round_block_probe.py nimmt den Cache sonst aus der Rezeptklasse (b19 = 890er) und gleicht Rezept und Manifest
#    ab; darum bekommt sie --train-cache-file (nur mit MOSAIC_SOLVER_TARGET_HEAD 1 im Manifest erlaubt). export_onnx.py und
#    die Paritaetssonde lesen kein Manifest.
# WARMSTART-QUELLE wie b14: --load g2-b87sN (slice, 890 -> 798). Spec models/g3-b19sN.spec.json = Kopie der Spec von g3-b01sN.
# Schritte (Name g3-b19sN):
#   (0) Vorbedingungen, bricht ab (kein Reparieren, melden); mit -DryRun nur melden und die Befehle drucken
#   (2) Rumpf: train.py, Klasse b19, 4 Epochen, Rumpfstand = Checkpoint der Epoche 2 (Kopf-Kennzahlen je Epoche im Log)
#   (3)-(6) A1, Stufe 1, Stufe 2, Export (leaf eu), native Paritaet: tools/chains/g3_block_stages.ps1
# Status: logs/g3_b19_s<N>.status ("laeuft <Schritt> seit <Zeit>", "fertig <Zeit> wanduhr_s <n>" oder "FEHLER <Schritt> <Code>").
# Laufzeit-Artefakt: evaluations/artifacts/g3_b19_runtime_s<N>.json (wanduhr_s je Schritt und gesamt).
# Start im Terminal-Tab aus dem Projektordner, ohne Pipe und ohne Umleitung, NUR auf Wort des Nutzers:
#   pwsh -NoProfile -File tools/chains/entity_g3_b19.ps1 -Seed 1
# -DryRun prueft die Vorbedingungen (meldet Fehlendes als Warnung) und druckt nur die Befehle.
# -ResumeAfterBody: Fortsetzen ab A1, wenn der Rumpf schon durch ist (models/alphazero_<name>_p.pth und _p_ep2.pth liegen).
# -ResumeAtParity: nur noch die native Paritaet (Schritt 6), wenn alles davor liegt und nur das Paritaets-Artefakt fehlt.
# Die Belegt-Pruefung sperrt nur andere GPU-Laeufe; Cache-Bau und Erzeugung duerfen daneben laufen (CLAUDE.md, Stand 2026-12-05).
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [ValidateRange(1, 55)][int]$Bound = 30,
    [ValidateSet("cuda", "cpu")][string]$Device = "cuda",
    [switch]$ResumeAfterBody,
    [switch]$ResumeAtParity,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$t0 = Get-Date
$Cell = "b19"
$name = "g3-$Cell" + "s$Seed"
$refName = "g3-b01s$Seed"
$status = "logs/g3_b19_s$Seed.status"
$runtimeOut = "evaluations/artifacts/g3_b19_runtime_s$Seed.json"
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
if (-not (Test-Path $recipePath)) { Fail "fehlt: $recipePath" }
$recipe = Get-Content $recipePath -Raw -Encoding utf8 | ConvertFrom-Json
$cls = $recipe.classes.$Cell
if ($null -eq $cls) { Fail "Klasse $Cell fehlt im Rezept $recipePath" }
$fileList = [string]$cls.file_list
$cacheFile = [string]$cls.cache_file
if ($fileList -notmatch 'window_entity_g3_(26k|52k)\.txt$') { Fail "file_list der Klasse $Cell ist keine g3-Fensterliste: $fileList" }
$win = $Matches[1]
if ($win -ne "26k") { Fail "g3-b19 ist auf das 26k-Fenster der Bezugszelle g3-b01 festgelegt, Klasse nennt $win" }
if ($cls.env.MOSAIC_SOLVER_TARGET_HEAD -ne "1" -or $cls.env.MOSAIC_NO_SOLVER_WARMSTART -ne "slice" -or $null -ne $cls.env.MOSAIC_NO_SOLVER_INPUTS) {
    Fail "Klasse $Cell traegt MOSAIC_SOLVER_TARGET_HEAD 1 und MOSAIC_NO_SOLVER_WARMSTART slice nicht (oder MOSAIC_NO_SOLVER_INPUTS, das hier fehlen muss; Rezept geaendert?)"
}
$s4Cache = "data/.cache_g3_26k_chip0_nosolver.h5"   # Cache der Folgestufen (798, von g3-b14)
$trainList = "data/window_entity_g3_$($win)_train.txt"
$valList = "data/window_entity_g3_val.txt"
$chip = $false   # Faktor D (Chip-Gedaechtnis) ist wie bei g3-b01 aus: Eingang 890 -> 798

$load = "g2-b87s$Seed"
$bodyName = "$($name)_p"
$ckpt = "models/alphazero_$($bodyName)_ep2.pth"
$bp = Get-G3BlockPlan -Name $name -Ckpt $ckpt -RecipePath $recipePath -RecipeClass $Cell -TrainList $trainList -ValList $valList `
    -Device $Device -Bound $Bound -Chip $chip -TrainCache $s4Cache
$specSrc = "models/$refName.spec.json"
$spec = "models/$name.spec.json"

$need = @($recipePath, $fileList, $trainList, $valList, "models/alphazero_$load.pth", $specSrc, $cacheFile, $s4Cache)
foreach ($f in $need) { if (-not (Test-Path $f)) { $problems += "fehlt: $f" } }
$bodyTargets = @("models/alphazero_$bodyName.pth", $ckpt)
if ($ResumeAfterBody -and $ResumeAtParity) { Fail "-ResumeAfterBody und -ResumeAtParity schliessen sich aus" }
if ($ResumeAtParity) {
    $before = $bodyTargets + @((Get-G3BlockTargets $bp) | Where-Object { $_ -ne $bp.Parity })
    foreach ($f in $before) { if (-not (Test-Path $f)) { $problems += "fehlt fuer -ResumeAtParity: $f (Stufen vor der Paritaet nicht durch)" } }
    $mustBeAbsent = @($bp.Parity, $spec, $runtimeOut)
} elseif ($ResumeAfterBody) {
    foreach ($f in $bodyTargets) { if (-not (Test-Path $f)) { $problems += "fehlt fuer -ResumeAfterBody: $f (Rumpf nicht durch)" } }
    $mustBeAbsent = (Get-G3BlockTargets $bp) + @($spec, $runtimeOut)
} else {
    $mustBeAbsent = (Get-G3BlockTargets $bp) + @($spec, $runtimeOut) + $bodyTargets
}
foreach ($f in $mustBeAbsent) {
    if (Test-Path $f) { $problems += "liegt schon: $f (nicht ueberschreiben, melden)" }
}
# MOSAIC_*-Variablen in der Shell veraendern Cache-Schluessel und kollidieren mit dem Manifest-Abgleich der Sonden;
# die Variable der Folgestufen setzt die Kette selbst NACH dem Rumpf
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { $problems += "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" }
$busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'train\.py|round_block_probe|export_onnx|checkpoint_val_eval' })
if ($busy.Count -gt 0) { $problems += "GPU belegt (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" }
if ($problems.Count -gt 0) {
    foreach ($p in $problems) { Write-Host ($(if ($DryRun) { "WARNUNG: " } else { "ABBRUCH: " }) + $p) }
    if (-not $DryRun) { Fail ($problems -join "; ") 2 }
}

# Umgebung der Folgestufen: S4-Variante (Bloecke, Export, Paritaet); der Rumpf laeuft ohne sie
$s4Env = [ordered]@{ MOSAIC_NO_SOLVER_INPUTS = "1" }   # NUR fuer die Folgestufen, nach dem Rumpf
# (2) Rumpf: Rezept, Warmstart und Seed per Kommandozeile (protokolliert als overrides im Manifest)
$bodyArgs = @("-X", "utf8", "-u", "train.py", "--recipe", $recipePath, "--class", $Cell, "--load", $load,
              "--name", $bodyName, "--seed", "$Seed")
Write-Host "=== $(Get-Date -Format s) $name (Bezug $refName, Fenster $win, Cache $cacheFile, Geraet $Device, Warmstart $load slice, Folgestufen-Cache $s4Cache)"
if ($DryRun) {
    if ($ResumeAtParity) { Write-Host "[DryRun] -ResumeAtParity: nur Paritaet mit Umgebung $(($s4Env.Keys | ForEach-Object { "$_=$($s4Env[$_])" }) -join ' '): $(Format-Cmd $bp.ParityArgs)" }
    if ($ResumeAfterBody) { Write-Host "[DryRun] -ResumeAfterBody: Rumpf wird uebersprungen (liegt: $($bodyTargets -join ', '))" }
    Write-Host "[DryRun] Rumpf ohne MOSAIC_NO_SOLVER_INPUTS; danach Shell: $(($s4Env.Keys | ForEach-Object { "$_=$($s4Env[$_])" }) -join ' ') (Folgestufen)"
    Write-Host "[DryRun] Remove-Item Env:MOSAIC_ENTITY_NATIVE"
    Write-Host "[DryRun] $(Format-Cmd $bodyArgs)"
    Write-G3BlockDryRun $bp
    Write-Host "[DryRun] Copy-Item $specSrc $spec"
    Write-Host "[DryRun] Laufzeit-Artefakt: $runtimeOut"
    exit 0
}

Remove-Item Env:MOSAIC_ENTITY_NATIVE -ErrorAction SilentlyContinue
# ---- (2) Rumpf ----
if ($ResumeAfterBody -or $ResumeAtParity) {
    Write-Host "=== $(Get-Date -Format s) $name Wiedereinstieg: Rumpf liegt ($ckpt), weiter $(if ($ResumeAtParity) { 'mit der Paritaet' } else { 'ab A1' })"
} else {
    Set-Step "rumpf"
    & python @bodyArgs
    Assert-Ok "Rumpf $bodyName"
    if (-not (Test-Path $ckpt)) { Fail "Rumpf ohne Checkpoint der Epoche 2: $ckpt fehlt" }
}
# S4-Variante fuer die Folgestufen in die Shell (config.py bindet sie beim Import; der Rumpf-Checkpoint hat Breite 798)
foreach ($k in $s4Env.Keys) { Set-Item -Path "Env:$k" -Value $s4Env[$k] }
# ---- (3) bis (6) A1, Stufe 1, Stufe 2, Export, Paritaet (tools/chains/g3_block_stages.ps1) ----
if ($ResumeAtParity) {
    # nur Schritt (6), wortgleich zum Ende von Invoke-G3BlockStages (tools/chains/g3_block_stages.ps1)
    Set-Step "paritaet"
    & python @($bp.ParityArgs)
    Assert-Ok "Paritaet $name"
    $par = Get-Content $bp.Parity -Raw -Encoding utf8 | ConvertFrom-Json
    if (-not $par.bestanden) { Fail "$($bp.Parity): Paritaet nicht bestanden; keine Arena, melden" }
} else {
    Invoke-G3BlockStages $bp
}
Copy-Item $specSrc $spec
Close-Step
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
$rt = [ordered]@{
    kette = "tools/chains/entity_g3_b19.ps1"; name = $name; bezug = $refName; warmstart = "$load (slice)"; fortgesetzt_ab_a1 = [bool]$ResumeAfterBody; fortgesetzt_ab_paritaet = [bool]$ResumeAtParity
    laufzeit = [ordered]@{ wanduhr_s = $wall; cpu_s = $null; threads = $null; s_je_partie = $null
                           hinweis = "cpu_s und threads je Schritt in den Manifesten (models/manifest_train_*, round_block_posttrain_*); Kette misst nur die Wanduhr" }
    schritte_wanduhr_s = $script:stepTimes
}
$rt | ConvertTo-Json -Depth 5 | Set-Content $runtimeOut -Encoding utf8
"fertig $(Get-Date -Format s) wanduhr_s $wall" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) $name fertig, Wanduhr $wall s (Laufzeiten: $runtimeOut, Manifeste, $($bp.A1Out), $($bp.Stage1Out), $($bp.FinalOut))"
