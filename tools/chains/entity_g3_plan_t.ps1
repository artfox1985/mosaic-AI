# g3 Plan T: EIN Training (Zelle x Seed) von der Fensterliste bis zum exportierten Netz
# (evaluations/PREREG_entity_g3_experiment_plan.md par.3, par.8 Nr. 2/3/5, par.10; Bauform der Blockkette wie
# tools/chains/entity_g2_b87.ps1, geloescht im Commit 3e87761b, dort gelesen mit `git show 3e87761b^:...`).
# Schritte (Namen: Zelle g3-bXX, Seed N):
#   (0) Vorbedingungen, bricht ab (kein Reparieren, melden); mit -DryRun nur melden und die Befehle drucken
#   (1) Fenster-Cache aus den Datei-Bloecken fuegen (nur wenn die Datei fehlt; -NoMerge bricht dann ab)
#   (2) Rumpf: train.py, Rezept models/entity_g3_train.recipe.json, Klasse bXX, Warmstart g2-b87sN, 4 Epochen
#       (E1), Rumpfstand = Checkpoint der Epoche 2 (Plan par.8 Nr. 2): models/alphazero_g3-bXXsN_p_ep2.pth
#   (3) A1 (Lehrer): Rundenbloecke auf dem Rumpf der Epoche 2 nachtrainiert, wie g2-b28 -> models/alphazero_g3-bXXsN_a1.pth
#   (4) Stufe 1: Rundenverteilung je Block (round_margin, Grenze b) -> models/round_margin_blocks_g3-bXXsN_r.pth (nicht spielbar)
#   (5) Stufe 2: Bloecke in Bestandsform, Ziel = Faltung Stufe 1 mit Lehrer A1, mu 0 -> models/alphazero_g3-bXXsN.pth
#   (6) Export (export_onnx.py --margin-leaf-mode eu), native Paritaet, Spec als Kopie von g2-b87sN
# Val-Satz der Bloecke (Plan par.8 Nr. 5, E4): data/window_entity_g3_val.txt, NICHT der Tessa-Val-Satz.
# Die Belegt-Pruefung sperrt nur andere GPU-Laeufe (train.py, round_block_probe, export_onnx): Erzeugung und
# Cache-Bau duerfen daneben laufen (CLAUDE.md, Stand 2026-12-05 und Praezisierung 2026-08-31, Plan par.10.1 Nr. 4).
# Ende-Signal: logs/g3_plan_t_g3-bXXsN.status ("laeuft <Schritt> seit <Zeit>", "fertig <Zeit> ..." oder "FEHLER <Schritt> <Code>").
# Zelle b16 (Kopf-Ast auf 52.000 mit Chip-Gedaechtnis, PREREG_entity_g4_experiment_plan.md par.9): gleiche Kette wie b09, Daten und
# Chip-Eingang aus der Klasse (Fenster 52.000, Cache chip1, Eingang 920, Paritaet mit Chip-Korpus), Warmstart g2-b87sN wie b06.
# Zelle b21 (Hilfskoepfe ohne Gradient, PREREG_entity_aux_heads.md par.7): wie b16, einziger Unterschied points_weight 0.0
# (Rezeptklasse b21); die Rundenbloecke dieser Kette sind nicht das Spielnetz, das macht entity_g3_b11.ps1 -SourceCell b21 (g3-b23).
# Start im Terminal-Tab aus dem Projektordner, ohne Pipe und ohne Umleitung, NUR auf Wort des Nutzers:
#   pwsh -NoProfile -File tools/chains/entity_g3_plan_t.ps1 -Cell b01 -Seed 1
# -DryRun prueft die Vorbedingungen (meldet Fehlendes als Warnung) und druckt nur die Befehle.
param(
    [Parameter(Mandatory = $true)][ValidateSet("b01", "b02", "b03", "b04", "b05", "b06", "b07", "b08", "b09", "b16", "b21")][string]$Cell,
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [ValidateRange(1, 55)][int]$Bound = 30,
    [ValidateSet("cuda", "cpu")][string]$Device = "cuda",
    [switch]$NoMerge,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$t0 = Get-Date
$arm = "g3-$Cell"
$name = "$arm" + "s$Seed"
$status = "logs/g3_plan_t_$name.status"
New-Item -ItemType Directory -Force logs | Out-Null
$script:step = "start"
function Set-Step([string]$s) { $script:step = $s; "laeuft $s seit $(Get-Date -Format s)" | Set-Content $status; Write-Host "=== $(Get-Date -Format s) $name $s" }
function Fail([string]$why, [int]$code = 1) {
    "FEHLER $($script:step) $code $(Get-Date -Format s)" | Set-Content $status
    Write-Host "FEHLER im Schritt $($script:step): $why"
    exit $code
}
function Assert-Ok([string]$what) { if ($LASTEXITCODE -ne 0) { Fail "$what fehlgeschlagen ($LASTEXITCODE); Kette haelt an (nicht reparieren, melden)" $LASTEXITCODE } }
function Format-Cmd([string[]]$pyArgs) { return "python " + ($pyArgs -join " ") }
# Block-/Export-Stufen (A1, Stufe 1/2, Export, Paritaet) gemeinsam mit g3-b11
. (Join-Path $PSScriptRoot "g3_block_stages.ps1")

# ---- (0) Vorbedingungen ----
$problems = @()
$recipePath = "models/entity_g3_train.recipe.json"
if (-not (Test-Path $recipePath)) { Fail "fehlt: $recipePath" }
$recipe = Get-Content $recipePath -Raw -Encoding utf8 | ConvertFrom-Json
$cls = $recipe.classes.$Cell
if ($null -eq $cls) { Fail "Klasse $Cell fehlt im Rezept $recipePath" }
# Fenster, Cache und Chip-Faktor kommen aus dem Rezept (eine Quelle)
$fileList = [string]$cls.file_list
$cacheFile = [string]$cls.cache_file
if ($fileList -notmatch 'window_entity_g3_(26k|52k)\.txt$') { Fail "file_list der Klasse $Cell ist keine g3-Fensterliste: $fileList" }
$win = $Matches[1]
$trainList = "data/window_entity_g3_$($win)_train.txt"
$valList = "data/window_entity_g3_val.txt"
$chip = ($null -ne $cls.env) -and ($cls.env.PSObject.Properties.Name -contains "MOSAIC_CHIP_MEMORY_FEATURES")

$load = "g2-b87s$Seed"
$bodyName = "$($name)_p"
$ckpt = "models/alphazero_$($bodyName)_ep2.pth"
$bp = Get-G3BlockPlan -Name $name -Ckpt $ckpt -RecipePath $recipePath -RecipeClass $Cell -TrainList $trainList -ValList $valList `
    -Device $Device -Bound $Bound -Chip $chip
$target = $bp.Target
$onnx = $bp.Onnx
$parity = $bp.Parity
$specSrc = "models/g2-b87s$Seed.spec.json"
$spec = "models/$name.spec.json"

$need = @($recipePath, $fileList, $trainList, $valList, "models/alphazero_$load.pth", $specSrc)
foreach ($f in $need) { if (-not (Test-Path $f)) { $problems += "fehlt: $f" } }
if (-not (Test-Path $cacheFile) -and $NoMerge) { $problems += "fehlt: $cacheFile (und -NoMerge)" }
# Zieldateien duerfen noch nicht liegen (kein Neustart ohne Aufraeumen); der Rumpf prueft train.py selbst, hier die Blockkette
foreach ($f in ((Get-G3BlockTargets $bp) + @($spec, "models/alphazero_$bodyName.pth", $ckpt))) {
    if (Test-Path $f) { $problems += "liegt schon: $f (nicht ueberschreiben, melden)" }
}
# MOSAIC_*-Variablen in der Shell veraendern Cache-Schluessel und kollidieren mit dem Manifest-Abgleich der Sonden
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { $problems += "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" }
# Belegt-Pruefung: nur Python-Prozesse zaehlen (ein Wrapper traegt den Skripttext als Nutzlast); nur GPU-Laeufe sperren
$busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'train\.py|round_block_probe|export_onnx|checkpoint_val_eval' })
if ($busy.Count -gt 0) { $problems += "GPU belegt (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" }
if ($problems.Count -gt 0) {
    foreach ($p in $problems) { Write-Host ($(if ($DryRun) { "WARNUNG: " } else { "ABBRUCH: " }) + $p) }
    if (-not $DryRun) { Fail ($problems -join "; ") 2 }
}

# (1) Cache fuegen: Umgebung wie der Block-Bau (tools/chains/entity_g3_cache_blocks_main.ps1) plus Chip-Faktor der Zelle
$mergeEnv = [ordered]@{
    MOSAIC_CACHE_MARGIN_DIST = "1"; MOSAIC_FEATURES_FROM_RUST = "1"; MOSAIC_IGNORE_POLICY_TARGET_VALID = "1"
    MOSAIC_MARGIN_NOW_BOOKED = "1"; MOSAIC_MASK_DICE_PHASE_VALUE = "1"; MOSAIC_MOON_TARGET_SOURCE = "label"
    MOSAIC_CACHE_ROOT_MARGIN_MOMENTS = "1"
}
if ($chip) { $mergeEnv["MOSAIC_CHIP_MEMORY_FEATURES"] = "1" }
$mergeArgs = @("-X", "utf8", "-u", "tools/build_cache_incremental.py", "--data-dir", "data", "--encoder", "2d",
               "--value-target-variant", "nortv", "--workers", "4", "--file-list", $trainList, "--merge-out", $cacheFile)
# (2) Rumpf: Rezept, Warmstart und Seed per Kommandozeile (protokolliert als overrides im Manifest)
$bodyArgs = @("-X", "utf8", "-u", "train.py", "--recipe", $recipePath, "--class", $Cell, "--load", $load,
              "--name", $bodyName, "--seed", "$Seed")
Write-Host "=== $(Get-Date -Format s) $name (Zelle $Cell, Fenster $win, Chip-Gedaechtnis $chip, Cache $cacheFile, Geraet $Device)"
if ($DryRun) {
    Write-Host "[DryRun] Cache fehlt: $(-not (Test-Path $cacheFile)); dann mit Umgebung $(($mergeEnv.Keys | ForEach-Object { "$_=$($mergeEnv[$_])" }) -join ' '):"
    Write-Host "[DryRun] $(Format-Cmd $mergeArgs)"
    Write-Host "[DryRun] Remove-Item Env:MOSAIC_ENTITY_NATIVE"
    Write-Host "[DryRun] $(Format-Cmd $bodyArgs)"
    Write-G3BlockDryRun $bp
    Write-Host "[DryRun] Copy-Item $specSrc $spec"
    exit 0
}

# ---- (1) Cache ----
if (-not (Test-Path $cacheFile)) {
    Set-Step "cache"
    foreach ($k in $mergeEnv.Keys) { Set-Item -Path "Env:$k" -Value $mergeEnv[$k] }
    & python @mergeArgs
    $rc = $LASTEXITCODE
    foreach ($k in $mergeEnv.Keys) { Remove-Item "Env:$k" -ErrorAction SilentlyContinue }
    $LASTEXITCODE = $rc
    Assert-Ok "Cache fuegen"
    if (-not (Test-Path $cacheFile)) { Fail "Cache fuegen ohne Datei: $cacheFile" }
}
Remove-Item Env:MOSAIC_ENTITY_NATIVE -ErrorAction SilentlyContinue
# ---- (2) Rumpf ----
Set-Step "rumpf"
& python @bodyArgs
Assert-Ok "Rumpf $bodyName"
if (-not (Test-Path $ckpt)) { Fail "Rumpf ohne Checkpoint der Epoche 2: $ckpt fehlt" }
# ---- (3) bis (6) A1, Stufe 1, Stufe 2, Export, Paritaet (tools/chains/g3_block_stages.ps1) ----
Invoke-G3BlockStages $bp
Copy-Item $specSrc $spec
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
"fertig $(Get-Date -Format s) wanduhr_s $wall" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) $name fertig, Wanduhr $wall s (Laufzeiten in den Manifesten und $($bp.A1Out), $($bp.Stage1Out), $($bp.FinalOut))"
