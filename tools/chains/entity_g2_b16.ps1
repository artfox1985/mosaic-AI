# g2-b16: Netz-Tiling S1 (PREREG_entity_net_tiling.md par.4i-b, par.4i-e). g2-b16sN = g2-b87sN mit auf 451
# aufgefuelltem Policy-Kopf, NUR die 36 Zell-Zeilen (Policy-IDs 415-450) lernen, alles andere bitgleich.
# Vorbild tools/chains/entity_g2_b87.ps1. Schritte:
#   (1) Vorbedingungen (bricht ab, wenn eine Zieldatei schon liegt; die b87-Spec muss tiling_value_select 1 tragen)
#   (2) Werkzeug tools/probes/tiling_cell_rows_train.py -> models/alphazero_g2-b16s<Seed>.pth (Einfrier-Pruefung
#       steckt im Werkzeug; der Monolith der Trainingsliste MIT MOSAIC_TILING_CELL_POLICY=1 muss vorab liegen,
#       -TrainCache gibt ihn ausdruecklich an, sonst sucht das Werkzeug ihn ueber den Fenster-Schluessel;
#       fehlt er, baut das Werkzeug ihn selbst (--build-cache, Default; -NoBuildCache schaltet das ab))
#   (3) Export export_onnx.py --margin-leaf-mode eu, (4) native Paritaet wie b87
#   (5) Spec: models/g2-b16s<Seed>.spec.json = Kopie der b87-Spec plus "tiling_policy": 1 (Zahl); die S0-Seite
#       (Seite A der Abnahme-Arena) bleibt die b87-Spec
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   & .\tools\chains\entity_g2_b16.ps1 -Seed 1
# -DryRun prueft die Vorbedingungen und druckt nur die Befehle.
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2, 3)][int]$Seed,
    [ValidateSet("cuda", "cpu")][string]$Device = "cuda",
    [ValidateRange(1, 20)][int]$Epochs = 2,
    [string]$TrainCache = "",
    [switch]$NoBuildCache,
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
$Version = "g2-b16s$Seed"
$ckpt = "models/alphazero_g2-b87s$Seed.pth"
$specSrc = "models/g2-b87s$Seed.spec.json"
$target = "models/alphazero_$Version.pth"
$out = "evaluations/artifacts/tiling_cell_rows_$Version.json"
$onnx = "models/alphazero_$($Version)_leafeu.onnx"
$parity = "evaluations/artifacts/entity_native_margin_parity_$Version.json"
$spec = "models/$Version.spec.json"
$need = @($ckpt, $specSrc, "models/entity_g2_b25.recipe.json", "data/window_entity_g2_train.txt")
if ($TrainCache -ne "") { $need += $TrainCache }
foreach ($f in $need) { if (-not (Test-Path $f)) { throw "fehlt: $f" } }
foreach ($f in @($target, $out, $onnx, $parity, $spec)) {
    if (Test-Path $f) { throw "liegt schon: $f (nicht ueberschreiben, melden)" }
}
$specText = Get-Content $specSrc -Raw -Encoding utf8
if ($specText -notmatch '"tiling_value_select"\s*:\s*1\s*[,}\r\n]') {
    throw "$($specSrc): traegt kein `"tiling_value_select`": 1 (S0-Seite); S1 setzt auf S0 auf, Abbruch (melden)"
}
if ($specText -match '"tiling_policy"') { throw "$($specSrc): traegt schon `"tiling_policy`"; die b87-Spec ist die S0-Seite, Abbruch (melden)" }
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Write-Host "WARNUNG: MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ')" }
Write-Host "=== $(Get-Date -Format s) g2-b16 Seed $($Seed): $ckpt -> $Version (Zell-Zeilen 415-450, $Epochs Epochen, $Device)"

# Das Basis-Manifest (b25) findet das Werkzeug selbst ueber round_block_posttrain.base_checkpoint des Checkpoints.
$trainArgs = @("-X", "utf8", "-u", "tools/probes/tiling_cell_rows_train.py", "--checkpoint", $ckpt,
               "--recipe", "models/entity_g2_b25.recipe.json", "--recipe-class", "base",
               "--train-list", "data/window_entity_g2_train.txt", "--seed", "$Seed", "--epochs", "$Epochs",
               "--out", $out, "--save-checkpoint", $target, "--save-version", $Version, "--device", $Device)
if ($TrainCache -ne "") { $trainArgs += @("--train-cache-file", $TrainCache) }
# Default AN: fehlt der Monolith MIT MOSAIC_TILING_CELL_POLICY=1, baut das Werkzeug ihn ueber
# tools/build_cache_incremental.py (Datei-Bloecke plus Zusammenfuegen); -NoBuildCache = Abbruch statt Bau.
if (-not $NoBuildCache) { $trainArgs += @("--build-cache") }
# ---- (3) Export, (4) Paritaet ----
$exportArgs = @("-X", "utf8", "export_onnx.py", "--version", $Version, "--margin-leaf-mode", "eu")
$parityArgs = @("-X", "utf8", "-u", "tools/probes/entity_native_margin_parity.py", "--checkpoints", $target, "--out", $parity)
if ($DryRun) {
    Write-Host "[DryRun] Remove-Item Env:MOSAIC_ENTITY_NATIVE"
    Write-Host "[DryRun] $(Format-Cmd $trainArgs)"
    Write-Host "[DryRun] $(Format-Cmd $exportArgs)"
    Write-Host "[DryRun] $(Format-Cmd $parityArgs)"
    Write-Host "[DryRun] Spec $spec = $specSrc plus `"tiling_policy`": 1"
    exit 0
}
Remove-Item Env:MOSAIC_ENTITY_NATIVE -ErrorAction SilentlyContinue
# ---- (2) Training der Zell-Zeilen ----
& python @trainArgs
Assert-Ok "Training $Version"
if (-not (Test-Path $target)) { throw "Training ohne Checkpoint: $target fehlt" }
$art = Get-Content $out -Raw -Encoding utf8 | ConvertFrom-Json
if (-not $art.freeze_check.ok) { throw "$($out): Einfrier-Pruefung nicht bestanden; melden" }
& python @exportArgs
Assert-Ok "Export $Version"
& python @parityArgs
Assert-Ok "Paritaet $Version"
$par = Get-Content $parity -Raw -Encoding utf8 | ConvertFrom-Json
if (-not $par.bestanden) { throw "$($parity): Paritaet nicht bestanden; keine Arena, melden" }
# ---- (5) Spec: b87-Spec plus tiling_policy 1 (Text-Einfuegung, die uebrigen Bytes bleiben) ----
$body = $specText.TrimEnd()
if (-not $body.EndsWith("}")) { throw "$($specSrc): endet nicht auf }" }
$newText = $body.Substring(0, $body.Length - 1).TrimEnd() + ",`n  `"tiling_policy`": 1`n}`n"
$check = $newText | ConvertFrom-Json
if ($check.tiling_policy -ne 1 -or $check.tiling_value_select -ne 1) { throw "Spec-Pruefung nach dem Einfuegen fehlgeschlagen" }
[System.IO.File]::WriteAllText((Join-Path (Get-Location) $spec), $newText, (New-Object System.Text.UTF8Encoding($false)))
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
Write-Host "=== $(Get-Date -Format s) $Version fertig, Wanduhr $wall s (Laufzeit und Treffer in $out)"
