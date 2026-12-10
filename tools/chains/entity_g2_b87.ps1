# g2-b87: Zielquelle `d` am GEMEINSAMEN Netz (PREREG_entity_round_result_heads.md par.11), Vorbild
# tools/chains/entity_g2_single_net_block_arm.ps1. Basis wie g2-b28 und g2-b72 bis g2-b77: g2-b25sN Epoche 2,
# Rezept entity_g2_b25, Klasse base, kein --train-manifest, kein --seed, 4 Epochen, Lernrate des Rezepts.
# Schritte:
#   (1) Vorbedingungen (bricht ab, wenn eine Zieldatei schon liegt)
#   (2) Stufe 1: Bloecke R1-R4 lernen den Rundenrest ab dem Zustand als Verteilung (2b+1 Klassen, -Bound b);
#       Checkpoint models/round_margin_blocks_g2-b87s<Seed>_r.pth, NUR Bloecke, NICHT spielbar (kein model_state)
#   (3) Stufe 2: Bloecke in Bestandsform, Ziel = Faltung Stufe 1 mit Lehrer g2-b28s<Seed> (Ausgang Rundenbloecke,
#       Quelle Folgerunde, wie g2-b73); Verlust = Kreuzentropie ueber alle Bereiche gegen die Faltung
#       (full_distribution, ohne Seiten-Zerlegung), mu entfaellt (par.11: mu 0, keine Mischterme)
#   (4) Export export_onnx.py --margin-leaf-mode eu, (5) native Paritaet, (6) Spec als Kopie von g2-b28s<Seed>
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   & .\tools\chains\entity_g2_b87.ps1 -Seed 1
# -DryRun prueft die Vorbedingungen und druckt nur die Befehle.
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2, 3)][int]$Seed,
    [ValidateRange(1, 55)][int]$Bound = 30,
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
$Version = "g2-b87s$Seed"
$VersionR = "g2-b87s$($Seed)_r"
$ckpt = "models/alphazero_g2-b25s$($Seed)_p_ep2.pth"
$teacher = "models/alphazero_g2-b28s$Seed.pth"
$stage1 = "models/round_margin_blocks_$VersionR.pth"
$stage1Out = "evaluations/artifacts/round_block_posttrain_$VersionR.json"
$target = "models/alphazero_$Version.pth"
$a1Out = "evaluations/artifacts/round_block_posttrain_$Version.json"
$onnx = "models/alphazero_$($Version)_leafeu.onnx"
$parity = "evaluations/artifacts/entity_native_margin_parity_$Version.json"
$specSrc = "models/g2-b28s$Seed.spec.json"
$spec = "models/$Version.spec.json"
$need = @($ckpt, $teacher, "models/entity_g2_b25.recipe.json", "data/window_entity_g2_train.txt",
          "data/window_entity_g1_k12_val.txt", "data/.cache_fc527bedb0b2.h5", $specSrc)
foreach ($f in $need) { if (-not (Test-Path $f)) { throw "fehlt: $f" } }
foreach ($f in @($stage1, $stage1Out, $target, $a1Out, $onnx, $parity, $spec)) {
    if (Test-Path $f) { throw "liegt schon: $f (nicht ueberschreiben, melden)" }
}
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Write-Host "WARNUNG: MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ')" }
Write-Host "=== $(Get-Date -Format s) g2-b87 Seed $($Seed): $ckpt -> $VersionR (Stufe 1, b = $Bound) -> $Version ($Device)"

$common = @("--checkpoint", $ckpt, "--recipe", "models/entity_g2_b25.recipe.json", "--recipe-class", "base",
            "--train-list", "data/window_entity_g2_train.txt", "--val-list", "data/window_entity_g1_k12_val.txt",
            "--device", $Device)
# ---- (2) Stufe 1 ----
$s1Args = @("-X", "utf8", "-u", "tools/probes/round_block_probe.py") + $common + @(
            "--out", $stage1Out, "--save-checkpoint", $stage1, "--save-version", $VersionR,
            "--block-target", "round_margin", "--block-round-margin-bound", "$Bound")
# ---- (3) Stufe 2 ----
$s2Args = @("-X", "utf8", "-u", "tools/probes/round_block_probe.py") + $common + @(
            "--out", $a1Out, "--save-checkpoint", $target, "--save-version", $Version,
            "--block-target", "round_dist_convolved", "--block-round-dist-source", $stage1,
            "--block-form-teacher", $teacher,
            "--block-form-teacher-output", "round_blocks")
# ---- (4) Export, (5) Paritaet ----
$exportArgs = @("-X", "utf8", "export_onnx.py", "--version", $Version, "--margin-leaf-mode", "eu")
$parityArgs = @("-X", "utf8", "-u", "tools/probes/entity_native_margin_parity.py", "--checkpoints", $target, "--out", $parity)
if ($DryRun) {
    Write-Host "[DryRun] Remove-Item Env:MOSAIC_ENTITY_NATIVE"
    Write-Host "[DryRun] $(Format-Cmd $s1Args)"
    Write-Host "[DryRun] $(Format-Cmd $s2Args)"
    Write-Host "[DryRun] $(Format-Cmd $exportArgs)"
    Write-Host "[DryRun] $(Format-Cmd $parityArgs)"
    Write-Host "[DryRun] Copy-Item $specSrc $spec"
    exit 0
}
Remove-Item Env:MOSAIC_ENTITY_NATIVE -ErrorAction SilentlyContinue
& python @s1Args
Assert-Ok "Stufe 1 $VersionR"
if (-not (Test-Path $stage1)) { throw "Stufe 1 ohne Checkpoint: $stage1 fehlt" }
& python @s2Args
Assert-Ok "Stufe 2 $Version"
if (-not (Test-Path $target)) { throw "Stufe 2 ohne Checkpoint: $target fehlt" }
& python @exportArgs
Assert-Ok "Export $Version"
& python @parityArgs
Assert-Ok "Paritaet $Version"
$par = Get-Content $parity -Raw -Encoding utf8 | ConvertFrom-Json
if (-not $par.bestanden) { throw "$($parity): Paritaet nicht bestanden; keine Arena, melden" }
# ---- (6) Spec ----
Copy-Item $specSrc $spec
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
Write-Host "=== $(Get-Date -Format s) $Version fertig, Wanduhr $wall s (Laufzeiten in $stage1Out und $a1Out)"
