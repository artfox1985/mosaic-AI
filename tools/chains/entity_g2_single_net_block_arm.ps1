# Rundenkopf-Derivat am GEMEINSAMEN Netz (PREREG_entity_round_result_heads.md par.10, Kennungen g2-b72 ff.):
# A1 auf g2-b25sN Epoche 2 wie bei g2-b28 (tools/chains/entity_g2_b28_remote.ps1 Zeile 36: Rezept entity_g2_b25,
# Klasse base, kein --train-manifest, kein --seed, 4 Epochen, Lernrate des Rezepts), nur mit dem Schalter des
# Derivats. Der Stand unterscheidet sich von g2-b28sN damit NUR in den Rundenbloecken R1 bis R4.
# Schritte: (1) Vorbedingungen, (2) A1, (3) Export export_onnx.py --margin-leaf-mode eu, (4) native Paritaet
# tools/probes/entity_native_margin_parity.py, (5) Spec als Kopie von models/g2-b28s<Seed>.spec.json.
# Arme (-Arm):
#   soft          freie Logits, weiches Form-Ziel je Block; Breiten wie g2-b52 / g2-b57 (erste vier Werte von
#                 margin_form_sigma_by_round in models/entity_g2_b52.recipe.json: 5.10,4.91,4.51,3.73)
#   teacher       freie Logits, Lehrer-Ziel der Folgerunde; Lehrer g2-b28s<Seed>, Ausgang Rundenbloecke; -Mu Pflicht
#   logistic      parametrischer Kopf je Block (braucht den Export-Umbau, siehe Anweisung; sonst bricht Schritt 3 ab)
#   logistic2     dasselbe, zweiteilig
#   soft_logistic weiches Ziel plus parametrischer Kopf
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   & .\tools\chains\entity_g2_single_net_block_arm.ps1 -Version g2-b72s1 -Seed 1 -Arm soft
#   & .\tools\chains\entity_g2_single_net_block_arm.ps1 -Version g2-b73s1 -Seed 1 -Arm teacher -Mu 0.5
# -DryRun prueft die Vorbedingungen und druckt nur die Befehle.
param(
    [Parameter(Mandatory = $true)][ValidatePattern('^g2-b[0-9]+s[12]$')][string]$Version,
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [Parameter(Mandatory = $true)][ValidateSet("soft", "teacher", "logistic", "logistic2", "soft_logistic")][string]$Arm,
    [double]$Mu = -1.0,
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
$softSigmas = "5.10,4.91,4.51,3.73"
$ckpt = "models/alphazero_g2-b25s$($Seed)_p_ep2.pth"
$teacher = "models/alphazero_g2-b28s$Seed.pth"
$target = "models/alphazero_$Version.pth"
$a1Out = "evaluations/artifacts/round_block_posttrain_$Version.json"
$onnx = "models/alphazero_$($Version)_leafeu.onnx"
$parity = "evaluations/artifacts/entity_native_margin_parity_$Version.json"
$specSrc = "models/g2-b28s$Seed.spec.json"
$spec = "models/$Version.spec.json"
$need = @($ckpt, "models/entity_g2_b25.recipe.json", "data/window_entity_g2_train.txt",
          "data/window_entity_g1_k12_val.txt", "data/.cache_fc527bedb0b2.h5", $specSrc)
$extra = @()
switch ($Arm) {
    "soft"          { $extra = @("--block-target", "soft_form", "--block-form-sigma-by-round", $softSigmas) }
    "logistic"      { $extra = @("--block-head", "logistic") }
    "logistic2"     { $extra = @("--block-head", "logistic2") }
    "soft_logistic" { $extra = @("--block-head", "logistic", "--block-target", "soft_form", "--block-form-sigma-by-round", $softSigmas) }
    "teacher" {
        if ($Mu -lt 0.0 -or $Mu -gt 1.0) { throw "-Arm teacher braucht -Mu in [0, 1]" }
        $need += $teacher
        $extra = @("--block-target", "teacher_next_round", "--block-form-teacher", $teacher,
                   "--block-form-teacher-mu", $Mu.ToString([cultureinfo]::InvariantCulture),
                   "--block-form-teacher-output", "round_blocks")
    }
}
if ($Arm -ne "teacher" -and $Mu -ge 0.0) { throw "-Mu gilt nur mit -Arm teacher" }
foreach ($f in $need) { if (-not (Test-Path $f)) { throw "fehlt: $f" } }
foreach ($f in @($target, $a1Out, $onnx, $parity)) {
    if (Test-Path $f) { throw "liegt schon: $f (nicht ueberschreiben, melden)" }
}
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Write-Host "WARNUNG: MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ')" }
Write-Host "=== $(Get-Date -Format s) Rundenkopf-Derivat $($Arm): $ckpt -> $Version ($Device)"

# ---- (2) A1 ----
$a1Args = @("-X", "utf8", "-u", "tools/probes/round_block_probe.py", "--checkpoint", $ckpt,
            "--recipe", "models/entity_g2_b25.recipe.json", "--recipe-class", "base",
            "--train-list", "data/window_entity_g2_train.txt", "--val-list", "data/window_entity_g1_k12_val.txt",
            "--out", $a1Out, "--save-checkpoint", $target, "--save-version", $Version, "--device", $Device) + $extra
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
