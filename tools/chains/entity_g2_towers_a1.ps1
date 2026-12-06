# A1 fuer einen Tuerme-Stand (PREREG_entity_shared_base_towers.md par.9 "Neue Bauform" und par.10, Kennungen
# g2-b53 ff.): vier Rundenbloecke R1-R4 auf eingefrorenem Rumpf nachtrainieren, mit A1 und Blatt eu exportieren,
# Paritaet pruefen, Spec anlegen. Bauform des einzigen frueheren Tuerme-A1 (g2-b41sN = g2-b35sN_p2row_ep1 nach A1,
# par.5; Aufruf belegt in evaluations/artifacts/round_block_posttrain_g2-b41s{1,2}.json: Rezept und Klasse des
# Basistrainings, Seed = Trainings-Seed, 4 Epochen (Werkzeug-Default), Geraet cuda, keine Thread-Vorgabe).
# Schritte:
#   (1) Vorbedingungen: Quelle models/alphazero_<Source>.pth da, Ziel models/alphazero_<Version>.pth NICHT da
#       (ebenso A1-Artefakt, Export und Paritaets-Artefakt der neuen Version); Trainings-Manifest der Quelle wird
#       ausdruecklich bestimmt (juengstes models/manifest_train_<Lauf>_<Datum>_<Zeit>.json, Lauf = Source ohne
#       _epN/_best/_brierbest) und gegen -Recipe, -RecipeClass und -Seed geprueft.
#   (2) A1: tools/probes/round_block_probe.py (das Werkzeug gleicht Rezept und Manifest selbst ab und uebernimmt
#       die MOSAIC_*-Umgebung des Manifests; MOSAIC_ENTITY_NATIVE wird dafuer aus der Shell genommen, damit die
#       Umgebung wie bei g2-b41 keine fremden MOSAIC_*-Variablen traegt).
#   (3) Export tools/export_towers_onnx.py --margin-leaf-mode eu: die Rundenbloecke kommen ueber den Puffer
#       margin_round_mode des A1-Checkpoints in den Graphen (Ausgaenge margin_round_logits, margin_leaf_logits).
#   (4) Paritaet tools/probes/towers_parity.py --leaf eu mit MOSAIC_ENTITY_NATIVE "0" (prueft tract UND nativ).
#   (5) Spec models/<Version>.spec.json als Kopie von models/g2-b28s<Seed>.spec.json, nur wenn sie fehlt.
# A1 liest den Trainings-Monolithen und rechnet auf -Device (Default cuda wie g2-b41); neben einem GPU-Training
# teilt es sich die GPU. Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   & .\tools\chains\entity_g2_towers_a1.ps1 -Source g2-b38s1_ep2 -Version g2-b53s1 -Recipe models/entity_g2_b35.recipe.json -RecipeClass phase2_w128 -Seed 1
# -DryRun prueft die Vorbedingungen und druckt nur die Befehle.
param(
    [Parameter(Mandatory = $true)][ValidatePattern('^g2-b[0-9]+[a-z]?s[12](_[A-Za-z0-9]+)*$')][string]$Source,
    [Parameter(Mandatory = $true)][ValidatePattern('^g2-b[0-9]+s[12]$')][string]$Version,
    [Parameter(Mandatory = $true)][string]$Recipe,
    [Parameter(Mandatory = $true)][string]$RecipeClass,
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [ValidateSet("cuda", "cpu")][string]$Device = "cuda",
    # Form der Rundenbloecke (par.10): parametrischer Kopf je Block bzw. weiches Form-Ziel je Block.
    [ValidateSet("free", "logistic", "logistic2")][string]$BlockHead = "free",
    [ValidateSet("hard", "soft_form")][string]$BlockTarget = "hard",
    # Lernrate der Bloecke ausdruecklich; noetig, wenn die Phase 2 mit einer ueberschriebenen Lernrate lief
    # (g2-b51, g2-b52: Rezept 5e-05, Manifest 1,5e-05). 0 = Lernrate des Rezepts.
    [double]$BlockLr = 0.0,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$t0 = Get-Date

function Assert-Ok([string]$what) {
    if ($LASTEXITCODE -ne 0) { throw "$what fehlgeschlagen ($LASTEXITCODE); Kette haelt an (nicht reparieren, melden)" }
}
function Format-Cmd([string[]]$pyArgs) { return "python " + ($pyArgs -join " ") }
function ConvertTo-RepoPath([string]$p) { return (($p -replace '\\', '/') -replace '^\./', '') }

# ---- (1) Vorbedingungen ----
if (-not ($Version -match "s$($Seed)$")) { throw "-Version $Version passt nicht zu -Seed $Seed" }
$ckpt = "models/alphazero_$Source.pth"
$target = "models/alphazero_$Version.pth"
$a1Out = "evaluations/artifacts/round_block_posttrain_$Version.json"
$onnx = "models/alphazero_$($Version)_leafeu.onnx"
$parity = "evaluations/artifacts/towers_parity_$($Version)_leafeu.json"
$specSrc = "models/g2-b28s$Seed.spec.json"
$spec = "models/$Version.spec.json"
$trainList = "data/window_entity_g2_train.txt"
$valList = "data/window_entity_g1_k12_val.txt"
foreach ($f in @($ckpt, $Recipe, $trainList, $valList, $specSrc)) {
    if (-not (Test-Path $f)) { throw "fehlt: $f" }
}
foreach ($f in @($target, $a1Out, $onnx, $parity)) {
    if (Test-Path $f) { throw "liegt schon: $f (nicht ueberschreiben, melden)" }
}
# Trainings-Manifest ausdruecklich: das Werkzeug saehe sonst ueber das Feld 'version' des Checkpoints und den
# lockeren Glob manifest_train_<version>_*.json (round_block_probe.py find_train_manifest) auch Manifeste
# anderer Laeufe mit demselben Praefix.
$run = $Source -replace '_(ep[0-9]+|best|brierbest)$', ''
$manRx = '^manifest_train_' + [regex]::Escape($run) + '_[0-9]{8}_[0-9]{6}\.json$'
$mans = @(Get-ChildItem "models" -Filter "manifest_train_$($run)_*.json" | Where-Object { $_.Name -match $manRx } | Sort-Object Name)
if ($mans.Count -eq 0) { throw "kein Trainings-Manifest models/manifest_train_$($run)_<Datum>_<Zeit>.json" }
if ($mans.Count -gt 1) { Write-Host "Hinweis: $($mans.Count) Manifeste fuer $run, genommen wird das juengste ($($mans[-1].Name))" }
$manifest = "models/$($mans[-1].Name)"
$man = Get-Content $manifest -Raw -Encoding utf8 | ConvertFrom-Json
if ($man.version -ne $run) { throw "$manifest traegt version $($man.version), erwartet $run" }
if ((ConvertTo-RepoPath $man.recipe.path) -ne (ConvertTo-RepoPath $Recipe)) {
    throw "Rezept $Recipe weicht vom Manifest ab ($($man.recipe.path))"
}
if ($man.recipe.class -ne $RecipeClass) { throw "Rezeptklasse $RecipeClass weicht vom Manifest ab ($($man.recipe.class))" }
if ([int]$man.cli_args.seed -ne $Seed) { throw "-Seed $Seed weicht vom Trainings-Seed des Manifests ab ($($man.cli_args.seed))" }
$extra = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($extra.Count -gt 0) { Write-Host "WARNUNG: MOSAIC_*-Variablen in der Shell: $($extra -join ', ') (A1 bricht bei Widerspruch zum Manifest ab, sonst nur Warnung im Artefakt)" }
Write-Host "=== $(Get-Date -Format s) A1-Kette $Source -> $Version (Rezept $Recipe, Klasse $RecipeClass, Seed $Seed, Manifest $manifest, $Device)"

# ---- (2) A1 ----
$a1Args = @("-X", "utf8", "-u", "tools/probes/round_block_probe.py", "--checkpoint", $ckpt, "--recipe", $Recipe,
            "--recipe-class", $RecipeClass, "--train-list", $trainList, "--val-list", $valList,
            "--train-manifest", $manifest, "--seed", "$Seed", "--out", $a1Out, "--save-checkpoint", $target,
            "--save-version", $Version, "--device", $Device)
if ($BlockHead -ne "free") { $a1Args += @("--block-head", $BlockHead) }
if ($BlockTarget -ne "hard") { $a1Args += @("--block-target", $BlockTarget) }
if ($BlockLr -gt 0.0) { $a1Args += @("--block-lr", $BlockLr.ToString([cultureinfo]::InvariantCulture)) }
if ($DryRun) {
    Write-Host "[DryRun] Remove-Item Env:MOSAIC_ENTITY_NATIVE"
    Write-Host "[DryRun] $(Format-Cmd $a1Args)"
} else {
    Remove-Item Env:MOSAIC_ENTITY_NATIVE -ErrorAction SilentlyContinue
    Write-Host "=== $(Get-Date -Format s) A1 $ckpt -> $target"
    & python @a1Args
    Assert-Ok "A1 $Version"
    if (-not (Test-Path $target)) { throw "A1 ohne Checkpoint: $target fehlt" }
}

# ---- (3) Export mit A1, Blatt eu ----
$exportArgs = @("-X", "utf8", "tools/export_towers_onnx.py", "--version", $Version, "--margin-leaf-mode", "eu")
# ---- (4) Paritaet ----
$parityArgs = @("-X", "utf8", "-u", "tools/probes/towers_parity.py", "--version", $Version, "--leaf", "eu", "--out", $parity)
if ($DryRun) {
    Write-Host '[DryRun] $env:MOSAIC_ENTITY_NATIVE = "0"'
    Write-Host "[DryRun] $(Format-Cmd $exportArgs)"
    Write-Host "[DryRun] $(Format-Cmd $parityArgs)"
} else {
    $env:MOSAIC_ENTITY_NATIVE = "0"
    Write-Host "=== $(Get-Date -Format s) Export $Version (Blatt eu, mit A1)"
    & python @exportArgs
    Assert-Ok "Export $Version"
    $sources = Get-Content "$onnx.sources.json" -Raw -Encoding utf8 | ConvertFrom-Json
    if (-not ($sources.ausgaenge -contains "margin_round_logits" -and $sources.ausgaenge -contains "margin_leaf_logits")) {
        throw "Export $onnx ohne Rundenausgaenge ($($sources.ausgaenge -join ', ')); Kette haelt an"
    }
    Write-Host "=== $(Get-Date -Format s) Paritaet $Version"
    & python @parityArgs
    Assert-Ok "Paritaet $Version"
}

# ---- (5) Spec ----
if (Test-Path $spec) {
    if ((Get-FileHash $spec -Algorithm SHA256).Hash -ne (Get-FileHash $specSrc -Algorithm SHA256).Hash) {
        Write-Host "WARNUNG: $spec liegt schon und weicht von $specSrc ab (bleibt unveraendert)"
    } else {
        Write-Host "$spec liegt schon (gleich $specSrc)"
    }
} elseif ($DryRun) {
    Write-Host "[DryRun] Copy-Item $specSrc $spec"
} else {
    Copy-Item $specSrc $spec
    Write-Host "Spec $spec aus $specSrc"
}
Write-Host ("=== {0} A1-Kette {1} -> {2} fertig{3}, {4:N0} s" -f (Get-Date -Format s), $Source, $Version,
            $(if ($DryRun) { " (DryRun)" } else { "" }), ((Get-Date) - $t0).TotalSeconds)
