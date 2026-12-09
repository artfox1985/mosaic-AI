# g2-b84 / g2-b85 Stufe 3 (PREREG_entity_brier_minimum_teacher.md par.3): A1 wie bei g2-b28 auf einem Epochenstand
# der Stufe 2 (g2-b82sN_p_epE fuer g2-b84sN, g2-b83sN_p_epE fuer g2-b85sN). Bauform von
# tools/chains/entity_g2_b28_remote.ps1 Zeile 36 (Rezept entity_g2_b25, Klasse base, kein --train-manifest, kein
# --seed, 4 Epochen, Lernrate des Rezepts), OHNE Derivat-Schalter: freie Logits, hartes Ziel. Der Stand unterscheidet
# sich von g2-b28sN damit in Rumpf, Policy und Hauptkopf, nicht in der Form der Rundenbloecke.
# Schritte: (1) Vorbedingungen, (2) A1, (3) Export export_onnx.py --margin-leaf-mode eu, (4) native Paritaet
# tools/probes/entity_native_margin_parity.py, (5) Spec als Kopie von models/g2-b28s<Seed>.spec.json.
# Welche Epoche -Base traegt, bestimmt die Standwahl-Regel der Prereg (par.3, Stufe 3); die Kette waehlt NICHT.
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   & .\tools\chains\entity_g2_stage3_a1.ps1 -Version g2-b84s1 -Seed 1 -Base g2-b82s1_p_ep6
#   & .\tools\chains\entity_g2_stage3_a1.ps1 -Version g2-b85s1 -Seed 1 -Base g2-b83s1_p_ep6
# -DryRun prueft die Vorbedingungen und druckt nur die Befehle.
param(
    [Parameter(Mandatory = $true)][ValidatePattern('^g2-b8[45]s[12]$')][string]$Version,
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [Parameter(Mandatory = $true)][ValidatePattern('^g2-b8[23]s[12]_p_ep[0-9]+$')][string]$Base,
    [ValidateSet("cuda", "cpu")][string]$Device = "cuda",
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$t0 = Get-Date
function Assert-Ok([string]$what) {
    if ($LASTEXITCODE -ne 0) { throw "$what fehlgeschlagen ($LASTEXITCODE); Kette haelt an (nicht reparieren, melden)" }
}
function Format-Cmd([string[]]$pyArgs) { return "python " + ($pyArgs -join " ") }

# ---- (1) Vorbedingungen ----
if (-not ($Version -match "s$Seed$")) { throw "-Version $Version passt nicht zu -Seed $Seed" }
# g2-b84 sitzt auf g2-b82 (mu 0,0), g2-b85 auf g2-b83 (mu 0,5), je derselbe Seed.
$expectedBase = $(if ($Version -match '^g2-b84') { "g2-b82s$($Seed)_p_ep" } else { "g2-b83s$($Seed)_p_ep" })
if (-not $Base.StartsWith($expectedBase)) { throw "-Base $Base passt nicht zu ${Version}: erwartet $expectedBase<E>" }
# Stufe 2 trug absichtlich weniger Epochen als das Rezept (8): Seed 1 sechs (Stufe 1 K = 2), Seed 2 fuenf (K = 3),
# PREREG_entity_brier_minimum_teacher.md par.9. Die Sonde prueft das Manifest der Basis gegen diesen Wert statt
# gegen das Rezept (--base-epochs); ohne ihn bricht A1 mit "epochs: Rezept 8, Manifest 6" ab.
$baseEpochs = $(if ($Seed -eq 1) { 6 } else { 5 })
$ckpt = "models/alphazero_$Base.pth"
$target = "models/alphazero_$Version.pth"
$a1Out = "evaluations/artifacts/round_block_posttrain_$Version.json"
$onnx = "models/alphazero_$($Version)_leafeu.onnx"
$parity = "evaluations/artifacts/entity_native_margin_parity_$Version.json"
$specSrc = "models/g2-b28s$Seed.spec.json"
$spec = "models/$Version.spec.json"
foreach ($f in @($ckpt, "models/entity_g2_b25.recipe.json", "data/window_entity_g2_train.txt",
                 "data/window_entity_g1_k12_val.txt", "data/.cache_fc527bedb0b2.h5", $specSrc)) {
    if (-not (Test-Path $f)) { throw "fehlt: $f" }
}
foreach ($f in @($target, $a1Out, $onnx, $parity)) {
    if (Test-Path $f) { throw "liegt schon: $f (nicht ueberschreiben, melden)" }
}
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Write-Host "WARNUNG: MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ')" }
Write-Host "=== $(Get-Date -Format s) Stufe 3: $ckpt -> $Version ($Device)"

# ---- (2) A1 ----
$a1Args = @("-X", "utf8", "-u", "tools/probes/round_block_probe.py", "--checkpoint", $ckpt,
            "--recipe", "models/entity_g2_b25.recipe.json", "--recipe-class", "base",
            "--train-list", "data/window_entity_g2_train.txt", "--val-list", "data/window_entity_g1_k12_val.txt",
            "--out", $a1Out, "--save-checkpoint", $target, "--save-version", $Version, "--device", $Device,
            "--base-epochs", "$baseEpochs")
# ---- (3) Export, (4) Paritaet ----
$exportArgs = @("-X", "utf8", "export_onnx.py", "--version", $Version, "--margin-leaf-mode", "eu")
$parityArgs = @("-X", "utf8", "-u", "tools/probes/entity_native_margin_parity.py", "--checkpoints", $target, "--out", $parity)
if ($DryRun) {
    Write-Host "[DryRun] Remove-Item Env:MOSAIC_ENTITY_NATIVE"
    Write-Host "[DryRun] $(Format-Cmd $a1Args)"
    Write-Host "[DryRun] $(Format-Cmd $exportArgs)"
    Write-Host "[DryRun] $(Format-Cmd $parityArgs)"
    Write-Host "[DryRun] Copy-Item $specSrc $spec (nur wenn sie fehlt)"
    exit 0
}
Remove-Item Env:MOSAIC_ENTITY_NATIVE -ErrorAction SilentlyContinue
& python @a1Args
Assert-Ok "A1 $Version"
if (-not (Test-Path $target)) { throw "A1 ohne Checkpoint: $target fehlt" }
& python @exportArgs
Assert-Ok "Export $Version"
& python @parityArgs
Assert-Ok "Paritaet $Version"
$par = Get-Content $parity -Raw -Encoding utf8 | ConvertFrom-Json
if (-not $par.bestanden) { throw "$($parity): Paritaet nicht bestanden; keine Arena, melden" }
# ---- (5) Spec ----
if (-not (Test-Path $spec)) { Copy-Item $specSrc $spec }
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
Write-Host "=== $(Get-Date -Format s) $Version fertig, Wanduhr $wall s (A1-Laufzeit steht im Artefakt $a1Out)"
