# g3-b14sN: S4-Eingang (ohne Loeser-Werte) in g3 pruefen, EIN Training von der Fensterliste bis zum exportierten Netz
# (evaluations/PREREG_entity_net_tiling.md, Abschnitt "S4-EINGANG IN g3 VERIFIZIEREN" in par.4i-f, darueber
# "S4-EINGANG GEBAUT"; Ablauf wie die Plan-T-Zelle g3-b01sN in tools/chains/entity_g3_plan_t.ps1).
# EINZIGER Unterschied zu g3-b01sN: MOSAIC_NO_SOLVER_INPUTS 1 (Eingang 798 statt 890, die 92 Loeser-Werte fallen weg) fuer
# ALLE Schritte (Cache, Rumpf, Rundenbloecke, Export, Paritaet), Warmstart MOSAIC_NO_SOLVER_WARMSTART slice.
# WARMSTART-QUELLE ist dieselbe wie bei g3-b01sN, naemlich --load g2-b87sN (NICHT g3-b01sN: sonst haette b14 vier
# Trainingsepochen mehr als der Bezug). train.py streicht beim Laden die 92 Spalten aus flat_branch.0.weight
# (train.py narrow_flat_input_weight, 890 -> 798) und uebernimmt den Rest.
# Die Rezeptklasse b14 (models/entity_g3_train.recipe.json) traegt die beiden Variablen im Klassen-env UND die Kette setzt
# dieselben Werte in der Shell, damit Cache-Bau, Export und Paritaet (ohne Rezept) sie ebenfalls sehen; gleicher Wert in
# beiden Quellen ist kein Konflikt (tools/recipe_config.py apply_env).
# Eigener Cache: data/.cache_g3_26k_chip0_nosolver.h5; der Marker nosolverinputs_v1 steht im Fenster- und im Block-Schluessel
# (engine/py/corpus_dataset.py, engine/py/file_cache_key.py), die Bloecke der Dateien werden darum NEU gebaut (Loeser entfaellt
# beim Merkmalsbau, der Bau ist billiger als der der Bezugsbloecke, gemessen ist das nicht).
# Schritte (Name g3-b14sN):
#   (0) Vorbedingungen, bricht ab (kein Reparieren, melden); mit -DryRun nur melden und die Befehle drucken
#   (1) Fenster-Cache aus den Datei-Bloecken bauen/fuegen (nur wenn die Datei fehlt; -NoMerge bricht dann ab)
#   (2) Rumpf: train.py, Klasse b14, Warmstart g2-b87sN slice, 4 Epochen, Rumpfstand = Checkpoint der Epoche 2
#   (3)-(6) A1, Stufe 1, Stufe 2, Export (leaf eu), native Paritaet: tools/chains/g3_block_stages.ps1, dieselben Stufen wie Plan T
# Spec models/g3-b14sN.spec.json = Kopie der Spec der Bezugszelle g3-b01sN (nur der Name aendert sich nicht im Inhalt).
# Status: logs/g3_b14_s<N>.status ("laeuft <Schritt> seit <Zeit>", "fertig <Zeit> wanduhr_s <n>" oder "FEHLER <Schritt> <Code>").
# Laufzeit-Artefakt: evaluations/artifacts/g3_b14_runtime_s<N>.json (wanduhr_s je Schritt und gesamt; cpu_s steht in den
# Manifesten der Schritte, hier nicht gemessen).
# Start im Terminal-Tab aus dem Projektordner, ohne Pipe und ohne Umleitung, NUR auf Wort des Nutzers:
#   pwsh -NoProfile -File tools/chains/entity_g3_b14.ps1 -Seed 1
# -DryRun prueft die Vorbedingungen (meldet Fehlendes als Warnung) und druckt nur die Befehle.
# -ResumeAfterBody: Fortsetzen ab A1, wenn der Rumpf schon durch ist (models/alphazero_<name>_p.pth und _p_ep2.pth liegen);
# Cache und Rumpf werden uebersprungen, alle Ziele ab A1 muessen fehlen. Anlass: g3-b14s1 brach am 2026-12-15 in A1 ab
# (flat_columns ohne S4-Breite, tools/probes/round_block_probe.py), der Rumpf war fertig.
# -ResumeAtParity: nur noch die native Paritaet (Schritt 6), wenn Rumpf, A1, Stufe 1, Stufe 2 und Export liegen und nur
# das Paritaets-Artefakt fehlt. Anlass: g3-b14s1 brach am 2026-12-15 in der Paritaet ab (Sonde reichte S4-Zeilen mit
# 3642 statt der von engine/src/lib.rs entity_native_eval_json verlangten 3732 Werte), alles davor war fertig.
# Die Belegt-Pruefung sperrt nur andere GPU-Laeufe; Cache-Bau und Erzeugung duerfen daneben laufen (CLAUDE.md, Stand 2026-12-05).
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [ValidateRange(1, 55)][int]$Bound = 30,
    [ValidateSet("cuda", "cpu")][string]$Device = "cuda",
    [switch]$NoMerge,
    [switch]$ResumeAfterBody,
    [switch]$ResumeAtParity,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$t0 = Get-Date
$Cell = "b14"
$name = "g3-$Cell" + "s$Seed"
$refName = "g3-b01s$Seed"
$status = "logs/g3_b14_s$Seed.status"
$runtimeOut = "evaluations/artifacts/g3_b14_runtime_s$Seed.json"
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
if ($win -ne "26k") { Fail "g3-b14 ist auf das 26k-Fenster der Bezugszelle g3-b01 festgelegt, Klasse nennt $win" }
if ($cls.env.MOSAIC_NO_SOLVER_INPUTS -ne "1" -or $cls.env.MOSAIC_NO_SOLVER_WARMSTART -ne "slice") {
    Fail "Klasse $Cell traegt MOSAIC_NO_SOLVER_INPUTS 1 und MOSAIC_NO_SOLVER_WARMSTART slice nicht (Rezept geaendert?)"
}
$trainList = "data/window_entity_g3_$($win)_train.txt"
$valList = "data/window_entity_g3_val.txt"
$chip = $false   # Faktor D (Chip-Gedaechtnis) ist wie bei g3-b01 aus: Eingang 890 -> 798

$load = "g2-b87s$Seed"
$bodyName = "$($name)_p"
$ckpt = "models/alphazero_$($bodyName)_ep2.pth"
$bp = Get-G3BlockPlan -Name $name -Ckpt $ckpt -RecipePath $recipePath -RecipeClass $Cell -TrainList $trainList -ValList $valList `
    -Device $Device -Bound $Bound -Chip $chip
$specSrc = "models/$refName.spec.json"
$spec = "models/$name.spec.json"

$need = @($recipePath, $fileList, $trainList, $valList, "models/alphazero_$load.pth", $specSrc)
foreach ($f in $need) { if (-not (Test-Path $f)) { $problems += "fehlt: $f" } }
if (-not (Test-Path $cacheFile) -and ($NoMerge -or $ResumeAfterBody)) { $problems += "fehlt: $cacheFile (und -NoMerge oder -ResumeAfterBody)" }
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
# die zwei Variablen dieser Kette setzt die Kette selbst NACH dieser Pruefung
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { $problems += "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" }
$busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'train\.py|round_block_probe|export_onnx|checkpoint_val_eval' })
if ($busy.Count -gt 0) { $problems += "GPU belegt (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" }
if ($problems.Count -gt 0) {
    foreach ($p in $problems) { Write-Host ($(if ($DryRun) { "WARNUNG: " } else { "ABBRUCH: " }) + $p) }
    if (-not $DryRun) { Fail ($problems -join "; ") 2 }
}

# Umgebung dieser Kette: S4-Variante fuer ALLE Schritte (Cache, Rumpf, Bloecke, Export, Paritaet)
$s4Env = [ordered]@{ MOSAIC_NO_SOLVER_INPUTS = "1"; MOSAIC_NO_SOLVER_WARMSTART = "slice" }
# (1) Cache: Umgebung wie der Block-Bau (tools/chains/entity_g3_cache_blocks_main.ps1), kein Chip-Faktor, plus S4-Variante
$mergeEnv = [ordered]@{
    MOSAIC_CACHE_MARGIN_DIST = "1"; MOSAIC_FEATURES_FROM_RUST = "1"; MOSAIC_IGNORE_POLICY_TARGET_VALID = "1"
    MOSAIC_MARGIN_NOW_BOOKED = "1"; MOSAIC_MASK_DICE_PHASE_VALUE = "1"; MOSAIC_MOON_TARGET_SOURCE = "label"
    MOSAIC_CACHE_ROOT_MARGIN_MOMENTS = "1"
}
foreach ($k in $s4Env.Keys) { $mergeEnv[$k] = $s4Env[$k] }
$mergeArgs = @("-X", "utf8", "-u", "tools/build_cache_incremental.py", "--data-dir", "data", "--encoder", "2d",
               "--value-target-variant", "nortv", "--workers", "4", "--file-list", $trainList, "--merge-out", $cacheFile)
# (2) Rumpf: Rezept, Warmstart und Seed per Kommandozeile (protokolliert als overrides im Manifest)
$bodyArgs = @("-X", "utf8", "-u", "train.py", "--recipe", $recipePath, "--class", $Cell, "--load", $load,
              "--name", $bodyName, "--seed", "$Seed")
Write-Host "=== $(Get-Date -Format s) $name (Bezug $refName, Fenster $win, Cache $cacheFile, Geraet $Device, Warmstart $load slice)"
if ($DryRun) {
    Write-Host "[DryRun] Umgebung aller Schritte: $(($s4Env.Keys | ForEach-Object { "$_=$($s4Env[$_])" }) -join ' ') (Shell-Variablen der Kette)"
    if ($ResumeAtParity) { Write-Host "[DryRun] -ResumeAtParity: nur Paritaet: $(Format-Cmd $bp.ParityArgs)" }
    if ($ResumeAfterBody) { Write-Host "[DryRun] -ResumeAfterBody: Cache und Rumpf werden uebersprungen (liegen: $($bodyTargets -join ', '))" }
    Write-Host "[DryRun] Cache fehlt: $(-not (Test-Path $cacheFile)); dann (Datei-Bloecke der neuen Variante werden gebaut) mit Umgebung $(($mergeEnv.Keys | ForEach-Object { "$_=$($mergeEnv[$_])" }) -join ' '):"
    Write-Host "[DryRun] $(Format-Cmd $mergeArgs)"
    Write-Host "[DryRun] Remove-Item Env:MOSAIC_ENTITY_NATIVE"
    Write-Host "[DryRun] $(Format-Cmd $bodyArgs)"
    Write-G3BlockDryRun $bp
    Write-Host "[DryRun] Copy-Item $specSrc $spec"
    Write-Host "[DryRun] Laufzeit-Artefakt: $runtimeOut"
    exit 0
}

# S4-Variante in die Shell (alle folgenden Schritte erben sie; config.py bindet sie beim Import)
foreach ($k in $s4Env.Keys) { Set-Item -Path "Env:$k" -Value $s4Env[$k] }
# ---- (1) Cache ----
if (-not (Test-Path $cacheFile)) {
    Set-Step "cache"
    $extra = @($mergeEnv.Keys | Where-Object { -not $s4Env.Contains($_) })
    foreach ($k in $extra) { Set-Item -Path "Env:$k" -Value $mergeEnv[$k] }
    & python @mergeArgs
    $rc = $LASTEXITCODE
    foreach ($k in $extra) { Remove-Item "Env:$k" -ErrorAction SilentlyContinue }
    $LASTEXITCODE = $rc
    Assert-Ok "Cache fuegen"
    if (-not (Test-Path $cacheFile)) { Fail "Cache fuegen ohne Datei: $cacheFile" }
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
    kette = "tools/chains/entity_g3_b14.ps1"; name = $name; bezug = $refName; warmstart = "$load (slice)"; fortgesetzt_ab_a1 = [bool]$ResumeAfterBody; fortgesetzt_ab_paritaet = [bool]$ResumeAtParity
    laufzeit = [ordered]@{ wanduhr_s = $wall; cpu_s = $null; threads = $null; s_je_partie = $null
                           hinweis = "cpu_s und threads je Schritt in den Manifesten (models/manifest_train_*, round_block_posttrain_*); Kette misst nur die Wanduhr" }
    schritte_wanduhr_s = $script:stepTimes
}
$rt | ConvertTo-Json -Depth 5 | Set-Content $runtimeOut -Encoding utf8
"fertig $(Get-Date -Format s) wanduhr_s $wall" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) $name fertig, Wanduhr $wall s (Laufzeiten: $runtimeOut, Manifeste, $($bp.A1Out), $($bp.Stage1Out), $($bp.FinalOut))"
