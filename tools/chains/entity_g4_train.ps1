# Trainingskette der g4-Zellen (evaluations/PREREG_entity_g4_experiment_plan.md par.12): je Seed Rumpf, Epochenwahl,
# Rundenbloecke, Export, native Paritaet. Ablauf wie tools/chains/entity_g3_b20.ps1 (Commit 9427b460^, g3-b31).
#   (0) Vorbedingungen, bricht ab (kein Reparieren, melden); mit -DryRun nur melden und die Befehle drucken
#   (1) Fenster-Cache aus den Datei-Bloecken fuegen (nur wenn die Datei fehlt; alle Zellen dieses Fensters teilen ihn)
#   (1b) Val-Cache aus denselben Bloecken fuegen und unter seinem Fenster-Schluessel ablegen (data/.cache_<Schluessel>.h5);
#        sonst baut train.py ihn dateiweise selbst. Geprueft 2026-12-23 an 4 Dateien: gleicher Schluessel, 21 Felder byte-gleich.
#   (2) Rumpf: train.py --recipe models/entity_g4_train.recipe.json --class <Cell> --load g3-b31sN --name g4-<Cell>sN_p
#   (2b) Epochenwahl: kleinste policy_val_loss, ohne Brier-Schranke, Gleichstand die fruehere Epoche (par.15.6 im g3-Fenster)
#   (3)-(6) A1, Stufe 1, Stufe 2, Export (leaf eu), Paritaet (entity_block_stages.ps1)
# Die Umgebung (loeserfrei, Merkmalsformel 2, Chip-Gedaechtnis, Zwischenstufen-Block) kommt aus dem Rezept und gilt fuer ALLE
# Schritte. Spec models/g4-<Cell>sN.spec.json = Suchform S ohne ST (evaluations/artifacts/g3_b31st_specs/p2_g3-b31sN_S.spec.json).
# Zelle b14 (Dosisstufe D26, par.11d Nr. 10) ist eine reine Offline-Messung: nur Rumpf und Epochenwahl, keine Bloecke, kein Export.
# Ein Aufruf mit nur EINEM Seed haengt _s<N> an Status, Epochenwahl und Laufzeit an.
# Status logs/g4_<Cell>_train.status ("laeuft ...", "fertig ...", "FEHLER ..."); Laufzeit g4_<Cell>_chain_laufzeit.json.
# Start im Terminal-Tab, ohne Pipe und Umleitung (ohne -Seed beide Seeds; "-Seed 1,2" kommt mit -File als 12 an):
#   pwsh -NoProfile -File tools/chains/entity_g4_train.ps1 -Cell b01 [-Seed 1] [-CacheOnly] [-DryRun]
# -SkipBody: Wiedereinstieg nach einem Abbruch in den Schritten (3)-(6): der Rumpf muss fertig liegen und wird nicht
#   trainiert; die Epochenwahl wird aus dem Manifest neu bestimmt und muss zu einer vorhandenen Wahl passen.
# -ResumeBody: Rumpf nach einem Abbruch am Zwischenstand models/alphazero_<Name>_p_resume.pth fortsetzen (train.py --resume);
#   Seeds ohne Zwischenstand laufen normal von vorn, die letzte Epoche darf noch nicht liegen.
# -StopAfterBody: Halt nach Rumpf und Epochenwahl (Laufzeit in g4_<Cell>_rumpf_laufzeit.json); weiter mit -SkipBody.
# Haltmarke logs/g4_train.hold: ein Aufruf, der sie beim Start findet, endet mit Code 3, ohne etwas anzufassen; so haelt eine mit &&
#   verkettete Reihe an der Grenze zwischen zwei Aufrufen. Ein laufender Aufruf bleibt unberuehrt.
# -CacheOnly: nur (0) bis (1b), dann Halt; fuer die Eingangs-Inventur des Netz-Audits vor dem ersten Training.
param(
    [Parameter(Mandatory = $true)][ValidateSet("b01", "b02", "b04", "b05", "b08", "b10", "b11", "b12", "b13", "b14", "b15", "b16", "b18", "b19", "b20", "b21", "b22", "b24", "b25")][string]$Cell,
    [ValidateSet(1, 2)][int[]]$Seed = @(1, 2),
    [ValidateRange(1, 55)][int]$Bound = 30,
    [ValidateSet("cuda", "cpu")][string]$Device = "cuda",
    [switch]$CacheOnly,
    [switch]$SkipBody,
    [switch]$ResumeBody,
    [switch]$StopAfterBody,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$t0 = Get-Date
$outArm = "g4-$Cell"
# Ein einzelner Seed schreibt eigene Dateien (_s<N>), damit die Seeds einer Zelle in getrennten Aufrufen laufen koennen
$tagSeed = if ($Seed.Count -eq 1) { "_s$($Seed[0])" } else { "" }
$status = "logs/g4_$($Cell)$($tagSeed)_train.status"
$choiceOut = "evaluations/artifacts/g4_$($Cell)$($tagSeed)_epoch_choice.json"
$runtimeOut = "evaluations/artifacts/g4_$($Cell)$($tagSeed)_chain_laufzeit.json"
New-Item -ItemType Directory -Force logs | Out-Null
if (-not $DryRun -and (Test-Path "logs/g4_train.hold")) { Write-Host "HALT: logs/g4_train.hold liegt, $outArm nicht gestartet"; exit 3 }
$script:step = "start"
$script:cur = $outArm
$script:stepStart = Get-Date
$script:stepTimes = [ordered]@{}
function Close-Step { if ($script:step -ne "start") { $script:stepTimes[$script:step] = [math]::Round(((Get-Date) - $script:stepStart).TotalSeconds, 1) } }
function Set-Step([string]$s) {
    Close-Step
    $script:step = "$($script:cur) $s"; $script:stepStart = Get-Date
    "laeuft $($script:cur) $s seit $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== $(Get-Date -Format s) $($script:cur) $s"
}
function Fail([string]$why, [int]$code = 1) {
    "FEHLER $($script:step) $code $(Get-Date -Format s)" | Set-Content $status
    Write-Host "FEHLER im Schritt $($script:step): $why"
    exit $code
}
function Assert-Ok([string]$what) { if ($LASTEXITCODE -ne 0) { Fail "$what fehlgeschlagen ($LASTEXITCODE); Kette haelt an (nicht reparieren, melden)" $LASTEXITCODE } }
function Format-Cmd([string[]]$pyArgs) { return "python " + ($pyArgs -join " ") }
. (Join-Path $PSScriptRoot "entity_block_stages.ps1")

# Epochenwahl wie entity_g3_b11.ps1 (par.15.6): kleinste policy_val_loss, Gleichstand die fruehere Epoche; liest das NEUESTE Manifest
function Get-BodyEpochChoice([string]$bodyName, [int]$expectEpochs) {
    $manifests = @(Get-ChildItem "models/manifest_train_$($bodyName)_*.json" -ErrorAction SilentlyContinue | Sort-Object Name)
    if ($manifests.Count -eq 0) { return [pscustomobject]@{ Ok = $false; Why = "fehlt: models/manifest_train_$($bodyName)_*.json" } }
    $man = $manifests[-1]
    $hist = @((Get-Content $man.FullName -Raw -Encoding utf8 | ConvertFrom-Json).epoch_history)
    if ($hist.Count -ne $expectEpochs) {
        return [pscustomobject]@{ Ok = $false; Why = "models/$($man.Name): epoch_history hat $($hist.Count) Epochen, Klasse erwartet $expectEpochs (Lauf unvollstaendig?)" }
    }
    $best = $null; $table = @()
    foreach ($h in $hist) {
        $table += [ordered]@{ epoch = [int]$h.epoch; policy_val_loss = [double]$h.policy_val_loss; value_val_brier = [double]$h.value_val_brier }
        if ($null -eq $best -or [double]$h.policy_val_loss -lt [double]$best.policy_val_loss) { $best = $h }
    }
    return [pscustomobject]@{ Ok = $true; Manifest = "models/$($man.Name)"; Epoch = [int]$best.epoch; Table = $table }
}

# ---- (0) Vorbedingungen ----
$problems = @()
# Zellen ab b20 und der lambda-Sweep b10 bis b13, b21 stehen in einer eigenen Rezeptdatei (g4-Plan par.12k)
$recipePath = if ($Cell -in @("b04", "b05", "b10", "b11", "b12", "b13", "b20", "b21", "b22", "b24", "b25")) { "models/entity_g4_train_late.recipe.json" } else { "models/entity_g4_train.recipe.json" }
if (-not (Test-Path $recipePath)) { Fail "fehlt: $recipePath" }
$recipe = Get-Content $recipePath -Raw -Encoding utf8 | ConvertFrom-Json
$cls = $recipe.classes.$Cell
if ($null -eq $cls) { Fail "Klasse $Cell fehlt im Rezept $recipePath" }
$fileList = [string]$(if ($cls.file_list) { $cls.file_list } else { $recipe.common.file_list })
$cacheFile = [string]$(if ($cls.cache_file) { $cls.cache_file } else { $recipe.common.cache_file })
$trainList = $fileList -replace '\.txt$', '_train.txt'
$bodyOnly = ($Cell -in @("b14")) -or $StopAfterBody
if ($StopAfterBody -and $SkipBody) { $problems += "-StopAfterBody und -SkipBody schliessen sich aus" }
if ($StopAfterBody) { $runtimeOut = $runtimeOut -replace "_chain_laufzeit", "_rumpf_laufzeit" }
$valList = "data/window_entity_g4_val.txt"
$parityGlob = "data/selfplay_g3-b31s1-dice-v2-r1_*.pkl"
$expectEpochs = [int]$(if ($null -ne $cls.epochs) { $cls.epochs } else { $recipe.common.epochs })

if ($cls.row_mask -and -not (Test-Path $cls.row_mask)) { $problems += "fehlt: $($cls.row_mask)" }
if ($cls.line_parts -and -not ((Test-Path $cls.line_parts) -and (Test-Path ($cls.line_parts -replace '\.npy$', '_round.npy')))) { $problems += "fehlt: $($cls.line_parts) oder die Rundendatei _round.npy daneben (tools/build_line_parts.py, PREREG_entity_line_parts_value_head.md par.9)" }
# Kaltstart (g4-Plan par.12t): Rumpf ohne --load, alles andere gleich
$coldStart = $Cell -in @("b04", "b05")
# Lehrer des Form-Ziels je Seed (g4-Plan par.12v): g4-b19 desselben Seeds; die uebrigen Lehrer-Knoepfe stehen im Rezept
function Get-TeacherArgs([int]$s) { if ($Cell -eq "b22") { return @("--margin-form-teacher", "g4-b19s$s") } else { return @() } }
$plan = @()
foreach ($s in $Seed) {
    $name = "$outArm" + "s$s"
    $load = "g3-b31s$s"
    $bodyName = "$($name)_p"
    # Platzhalter-Rumpfstand fuer Zieldateien und DryRun; der echte Stand folgt nach dem Rumpf aus der Epochenwahl
    $bpTargets = Get-EntityBlockPlan -Name $name -Ckpt "models/alphazero_$($bodyName)_ep<K>.pth" -RecipePath $recipePath -RecipeClass $Cell `
        -TrainList $trainList -ValList $valList -Device $Device -Bound $Bound -ParityGlob $parityGlob
    $specSrc = "evaluations/artifacts/g3_b31st_specs/p2_g3-b31s$($s)_S.spec.json"
    $spec = "models/$name.spec.json"
    $bodyTargets = @("models/alphazero_$bodyName.pth") + @(1..$expectEpochs | ForEach-Object { "models/alphazero_$($bodyName)_ep$_.pth" })
    if ($Cell -eq "b22" -and -not (Test-Path "models/alphazero_g4-b19s$s.pth")) { $problems += "fehlt: models/alphazero_g4-b19s$s.pth (Lehrer)" }
    foreach ($f in @($recipePath, $fileList, $trainList, $valList, $(if ($coldStart) { $recipePath } else { "models/alphazero_$load.pth" }), $specSrc)) { if (-not (Test-Path $f)) { $problems += "fehlt: $f" } }
    if ($SkipBody) { foreach ($f in $bodyTargets) { if (-not (Test-Path $f)) { $problems += "-SkipBody, aber Rumpf fehlt: $f" } } }
    $resumeThis = $ResumeBody -and -not $SkipBody -and (Test-Path "models/alphazero_$($bodyName)_resume.pth")
    $bodyAbsent = if ($SkipBody) { @() } elseif ($resumeThis) { @($bodyTargets[-1]) } else { $bodyTargets }
    $mustBeAbsent = (Get-EntityBlockTargets $bpTargets) + @($spec) + $bodyAbsent
    foreach ($f in $mustBeAbsent) { if (Test-Path $f) { $problems += "liegt schon: $f (nicht ueberschreiben, melden)" } }
    $plan += [pscustomobject]@{ Seed = $s; Name = $name; Load = $load; BodyName = $bodyName; Resume = $resumeThis; BpTargets = $bpTargets; SpecSrc = $specSrc; Spec = $spec }
}
if ($ResumeBody -and @($plan | Where-Object { $_.Resume }).Count -eq 0) { $problems += "-ResumeBody, aber kein Zwischenstand models/alphazero_${outArm}s<N>_p_resume.pth" }
if (-not $recipe.env.MOSAIC_VAL_POOL) { $problems += "Rezept ohne MOSAIC_VAL_POOL (tools/set_recipe_val_pool.py nach dem Fensterbau)" }
foreach ($f in $(if ($SkipBody) { @($runtimeOut) } else { @($choiceOut, $runtimeOut) })) { if (Test-Path $f) { $problems += "liegt schon: $f (nicht ueberschreiben, melden)" } }
# MOSAIC_*-Variablen in der Shell veraendern Cache-Schluessel und kollidieren mit dem Manifest-Abgleich der Sonden;
# die zwei Variablen dieser Kette setzt die Kette selbst NACH dieser Pruefung
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { $problems += "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" }
# Belegt-Pruefung: nur Python-Prozesse zaehlen (ein Wrapper traegt den Skripttext als Nutzlast); nur GPU-Laeufe sperren
$busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'train\.py|round_block_probe|export_onnx|checkpoint_val_eval' })
if ($busy.Count -gt 0) { $problems += "GPU belegt (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" }
if ($problems.Count -gt 0) {
    foreach ($p in $problems) { Write-Host ($(if ($DryRun) { "WARNUNG: " } else { "ABBRUCH: " }) + $p) }
    if (-not $DryRun) { Fail ($problems -join "; ") 2 }
}
# Nebenlast fuer die Laufzeit-Markierung (GEBREMST), nur Namen der Python-Prozesse mit bekannten Mess-Skripten
$sideLoad = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|arena|self_play|probe' } |
    ForEach-Object { ($_.CommandLine -replace '\s+', ' ').Substring(0, [math]::Min(120, ($_.CommandLine -replace '\s+', ' ').Length)) })

# Umgebung dieser Kette aus dem Rezept, fuer ALLE Schritte (Cache, Rumpf, Bloecke, Export, Paritaet)
$s4Env = [ordered]@{}
foreach ($k in @("MOSAIC_NO_SOLVER_INPUTS", "MOSAIC_NO_SOLVER_WARMSTART", "MOSAIC_FEATURE_FORMULA", "MOSAIC_PENDING_STAGE_FEATURES")) {
    if ($null -eq $recipe.env.$k) { Fail "Rezept ohne $k" 2 }
    $s4Env[$k] = [string]$recipe.env.$k
}
# (1) Cache: Umgebung wie der Block-Bau (entity_g4_cache_watch.ps1)
$mergeEnv = [ordered]@{
    MOSAIC_CACHE_MARGIN_DIST = "1"; MOSAIC_FEATURES_FROM_RUST = "1"; MOSAIC_IGNORE_POLICY_TARGET_VALID = "1"
    MOSAIC_MARGIN_NOW_BOOKED = "1"; MOSAIC_MASK_DICE_PHASE_VALUE = "1"; MOSAIC_MOON_TARGET_SOURCE = "label"
    MOSAIC_CACHE_ROOT_MARGIN_MOMENTS = "1"; MOSAIC_CHIP_MEMORY_FEATURES = "1"
}
foreach ($k in $s4Env.Keys) { $mergeEnv[$k] = $s4Env[$k] }
$mergeArgs = @("-X", "utf8", "-u", "tools/build_cache_incremental.py", "--data-dir", "data", "--encoder", "2d",
               "--value-target-variant", "nortv", "--workers", "4", "--file-list", $trainList, "--merge-out", $cacheFile)
$valTmp = "data/.cache_g4_val_merge_tmp.h5"
$valMergeArgs = @($mergeArgs[0..($mergeArgs.Count - 5)]) + @("--file-list", $valList, "--merge-out", $valTmp)
Write-Host "=== $(Get-Date -Format s) $outArm (Seeds $($Seed -join ','), Fenster $fileList, Cache $cacheFile, Geraet $Device); Nebenlast: $($sideLoad.Count) Prozess(e)"
if ($DryRun) {
    Write-Host "[DryRun] Umgebung aller Schritte: $(($s4Env.Keys | ForEach-Object { "$_=$($s4Env[$_])" }) -join ' ') (Shell-Variablen der Kette)"
    Write-Host "[DryRun] Cache fehlt: $(-not (Test-Path $cacheFile)); dann mit Umgebung $(($mergeEnv.Keys | ForEach-Object { "$_=$($mergeEnv[$_])" }) -join ' '):"
    Write-Host "[DryRun] $(Format-Cmd $mergeArgs)"
    Write-Host "[DryRun] $(Format-Cmd $valMergeArgs); dann umbenennen nach data/.cache_<Schluessel>.h5"
    Write-Host "[DryRun] Remove-Item Env:MOSAIC_ENTITY_NATIVE"
    foreach ($p in $plan) {
        $bodyArgs = @("-X", "utf8", "-u", "train.py", "--recipe", $recipePath, "--class", $Cell) + $(if ($coldStart) { @() } else { @("--load", $p.Load) }) + @("--name", $p.BodyName, "--seed", "$($p.Seed)") + @(Get-TeacherArgs $p.Seed) + $(if ($p.Resume) { @("--resume") } else { @() })
        Write-Host "[DryRun] $($p.Name): Rumpf:"
        Write-Host "[DryRun] $(Format-Cmd $bodyArgs)"
        Write-Host "[DryRun] $($p.Name): Epochenwahl (kleinste policy_val_loss aus epoch_history von models/manifest_train_$($p.BodyName)_*.json, nach dem Rumpf) -> $choiceOut; Stufen mit <K> = gewaehlte Epoche:"
        if ($bodyOnly) { Write-Host "[DryRun] nur Rumpf und Epochenwahl (Dosisstufe oder -StopAfterBody), keine Bloecke, kein Export"; continue }
        Write-EntityBlockDryRun $p.BpTargets
        Write-Host "[DryRun] Copy-Item $($p.SpecSrc) $($p.Spec)"
    }
    Write-Host "[DryRun] Status: $status; Laufzeit-Artefakt: $runtimeOut"
    exit 0
}

# S4-Variante in die Shell (alle folgenden Schritte erben sie; config.py bindet sie beim Import)
foreach ($k in $s4Env.Keys) { Set-Item -Path "Env:$k" -Value $s4Env[$k] }
# ---- (1) Cache (einmal, vor dem ersten Rumpf) ----
if (-not (Test-Path $cacheFile)) {
    $script:cur = $outArm
    Set-Step "cache"
    $extra = @($mergeEnv.Keys | Where-Object { -not $s4Env.Contains($_) })
    foreach ($k in $extra) { Set-Item -Path "Env:$k" -Value $mergeEnv[$k] }
    # erst Val, dann Training: der Train-Cache ist die Marke "Schritt fertig", ein Abbruch dazwischen wiederholt beides
    & python @valMergeArgs
    $rc = $LASTEXITCODE
    if ($rc -eq 0) {
        $valKey = & python -c "import h5py,sys; print(h5py.File(sys.argv[1], 'r').attrs['mosaic_cache_key'])" $valTmp
        $rc = $LASTEXITCODE
    }
    if ($rc -eq 0) {
        Move-Item $valTmp "data/.cache_$valKey.h5" -Force
        Write-Host "      Val-Cache data/.cache_$valKey.h5"
        & python @mergeArgs
        $rc = $LASTEXITCODE
    }
    foreach ($k in $extra) { Remove-Item "Env:$k" -ErrorAction SilentlyContinue }
    $LASTEXITCODE = $rc
    Assert-Ok "Cache fuegen"
    if (-not (Test-Path $cacheFile)) { Fail "Cache fuegen ohne Datei: $cacheFile" }
}
if ($CacheOnly) {
    Close-Step
    "fertig cache $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== Cache liegt, Halt vor dem Rumpf (-CacheOnly) ==="
    exit 0
}
Remove-Item Env:MOSAIC_ENTITY_NATIVE -ErrorAction SilentlyContinue

$choice = [ordered]@{
    tool = "tools/chains/entity_g4_train.ps1"; prereg = "evaluations/PREREG_entity_g4_experiment_plan.md par.12"
    regel = "Epoche mit kleinster policy_val_loss aus epoch_history des neuesten Manifests, ohne Brier-Schranke; Gleichstand: fruehere Epoche (wie g3-b18, PREREG_entity_g3_window.md par.15.6)"
    quelle = $outArm; rezeptklasse_der_sonde = $Cell; bound = $Bound; seeds = [ordered]@{ }
}
if ($SkipBody -and (Test-Path $choiceOut)) {
    foreach ($e in (Get-Content $choiceOut -Raw -Encoding utf8 | ConvertFrom-Json).seeds.PSObject.Properties) { $choice.seeds[$e.Name] = $e.Value }
}
$secs = [ordered]@{}
foreach ($p in $plan) {
    $script:cur = $p.Name
    $ts = Get-Date
    # ---- (2) Rumpf ----
    if (-not $SkipBody) {
    Set-Step "rumpf"
    $bodyArgs = @("-X", "utf8", "-u", "train.py", "--recipe", $recipePath, "--class", $Cell) + $(if ($coldStart) { @() } else { @("--load", $p.Load) }) + @("--name", $p.BodyName, "--seed", "$($p.Seed)") + @(Get-TeacherArgs $p.Seed) + $(if ($p.Resume) { @("--resume") } else { @() })
    & python @bodyArgs
    Assert-Ok "Rumpf $($p.BodyName)"
    }
    # ---- (2b) Epochenwahl ----
    Set-Step "epochenwahl"
    $ch = Get-BodyEpochChoice $p.BodyName $expectEpochs
    if (-not $ch.Ok) { Fail $ch.Why 2 }
    $ckpt = "models/alphazero_$($p.BodyName)_ep$($ch.Epoch).pth"
    if (-not (Test-Path $ckpt)) { Fail "Rumpfstand fehlt: $ckpt" 2 }
    $prior = $choice.seeds["seed$($p.Seed)"]
    if ($prior -and $prior.checkpoint_sha256 -ne (Get-FileHash $ckpt -Algorithm SHA256).Hash.ToLower()) { Fail "Epochenwahl passt nicht zur vorhandenen in $choiceOut" 2 }
    $choice.seeds["seed$($p.Seed)"] = [ordered]@{
        manifest = $ch.Manifest; gewaehlte_epoche = $ch.Epoch; checkpoint = $ckpt
        checkpoint_sha256 = (Get-FileHash $ckpt -Algorithm SHA256).Hash.ToLower(); epochen = $ch.Table
    }
    $choice | ConvertTo-Json -Depth 6 | Set-Content $choiceOut -Encoding utf8
    Write-Host "      Wahl Seed $($p.Seed): Epoche $($ch.Epoch) (kleinste policy_val_loss) -> $ckpt"
    if ($bodyOnly) {
        Close-Step
        $secs["seed$($p.Seed)"] = [math]::Round(((Get-Date) - $ts).TotalSeconds, 1)
        continue
    }
    # ---- (3) bis (6) A1, Stufe 1, Stufe 2, Export, Paritaet (tools/chains/entity_block_stages.ps1) ----
    $bp = Get-EntityBlockPlan -Name $p.Name -Ckpt $ckpt -RecipePath $recipePath -RecipeClass $Cell -TrainList $trainList -ValList $valList `
        -Device $Device -Bound $Bound -ParityGlob $parityGlob
    Invoke-EntityBlockStages $bp
    # der Export MUSS die Kennung tragen, sonst rechnet die Engine fuer dieses Netz Formel 1,
    # waehrend es auf Formel 2 trainiert ist (die Paritaets-Sonde fuettert beide Seiten mit denselben Merkmalen)
    if ($s4Env.Contains("MOSAIC_FEATURE_FORMULA")) {
        $onnxOut = "models/alphazero_$($p.Name)_leafeu.onnx"
        $meta = & python -c "import onnx,sys; m=onnx.load(sys.argv[1]); print(','.join(p.value for p in m.metadata_props if p.key=='mosaic.feature_formula'))" $onnxOut
        Assert-Ok "Kennung lesen $onnxOut"
        if ("$meta".Trim() -ne $s4Env["MOSAIC_FEATURE_FORMULA"]) { Fail "Export $onnxOut traegt mosaic.feature_formula='$meta', erwartet $($s4Env['MOSAIC_FEATURE_FORMULA'])" 2 }
        Write-Host "      Kennung mosaic.feature_formula=$meta in $onnxOut"
    }
    Copy-Item $p.SpecSrc $p.Spec
    Close-Step
    $secs["seed$($p.Seed)"] = [math]::Round(((Get-Date) - $ts).TotalSeconds, 1)
}
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
$art = [ordered]@{
    kette = "tools/chains/entity_g4_train.ps1"; prereg = "evaluations/PREREG_entity_g4_experiment_plan.md par.12"
    laufzeit = [ordered]@{ wanduhr_s = $wall; cpu_s = $null; threads = $null; s_je_partie = $null
                           hinweis = "cpu_s und threads je Schritt in den Manifesten (models/manifest_train_g4-bXXsN_p_*, round_block_posttrain_g4-bXXsN*); Kette misst nur die Wanduhr" }
    nur_wiedereinstieg_ohne_rumpf = [bool]$SkipBody
    rumpf_fortgesetzt = @($plan | Where-Object { $_.Resume } | ForEach-Object { $_.Name })
    wanduhr_s_je_seed = $secs; schritte_wanduhr_s = $script:stepTimes; geraet = $Device
    nebenlast_prozesse_beim_start = $sideLoad; gebremst = ($sideLoad.Count -gt 0)
}
$art | ConvertTo-Json -Depth 5 | Set-Content $runtimeOut -Encoding utf8
"fertig $(Get-Date -Format s) wanduhr_s $wall" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) $outArm fertig, Wanduhr $wall s (Laufzeiten: $runtimeOut, Manifeste, round_block_posttrain_g4-bXXsN*.json)"
