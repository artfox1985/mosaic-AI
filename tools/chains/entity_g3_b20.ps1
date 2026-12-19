# g3-b20sN (evaluations/PREREG_entity_net_tiling.md par.4i-h): Schueler "g3-b18 ohne Loeser-Eingaben". EIN Lauf je Seed von der
# Fensterliste bis zum exportierten Netz: Rumpf-Training Klasse b20, danach die Rundenbloecke `d` direkt auf dem Rumpfstand.
# Herkunft und Bezug:
#   - Rumpf wie g3-b16sN (Rezeptklasse b16 in models/entity_g3_train.recipe.json: Fenster 52.000, Chip-Gedaechtnis, parametrischer
#     Wert-Hauptkopf, warm aus g2-b87sN, 4 Epochen), Ablauf wie tools/chains/entity_g3_plan_t.ps1 -Cell b16 (Cache fuegen, Rumpf).
#   - Rundenbloecke wie g3-b18 = tools/chains/entity_g3_b11.ps1 -SourceCell b16: Rumpfstand = Epoche mit der KLEINSTEN
#     `policy_val_loss` aus `epoch_history` des NEUESTEN Manifests models/manifest_train_g3-b20sN_p_*.json, OHNE Brier-Schranke,
#     Gleichstand: die fruehere Epoche (PREREG_entity_g3_window.md par.15.6; bei g3-b18 fiel die Wahl auf Epoche 4,
#     evaluations/artifacts/g3_b18_epoch_choice.json). Keine Lehrerstufe g3-b17, keine Stufe-2-Regel (wie g3-b18).
#     Checkpoint models/alphazero_g3-b20sN_p_epK.pth (train.py save_epoch_models). Die Stufen (A1, Stufe 1, Stufe 2, Export leaf eu,
#     native Paritaet) kommen aus tools/chains/g3_block_stages.ps1 (Punkt-Quelltext, nicht kopiert); Rezeptklasse der Sonde: b20.
#   - EINZIGER Unterschied zu g3-b16/g3-b18: MOSAIC_NO_SOLVER_INPUTS 1 (die 92 Loeser-Eingaben fallen weg) fuer ALLE Schritte, Warmstart
#     MOSAIC_NO_SOLVER_WARMSTART slice (train.py streicht beim Laden die 92 Spalten aus flat_branch.0.weight), genau wie g3-b14 gegenueber
#     g3-b01 (tools/chains/entity_g3_b14.ps1). Dazu ohne epoch_snapshots (Klasse b20): die Zwischenstaende dienten b16 nur der
#     Stufe-2-Regel, die g3-b18 nicht nutzt.
#   - Die Klasse b20 traegt beide S4-Variablen im Klassen-env UND die Kette setzt sie in der Shell, damit Cache-Bau, Export und
#     Paritaet (ohne Rezept) sie ebenfalls sehen (gleicher Wert in beiden Quellen ist kein Konflikt, tools/recipe_config.py apply_env).
#     Der Chip-Faktor kommt wie bei b16 aus dem Klassen-env (und im Cache-Bau aus der Umgebung des Merge-Schritts).
#   - Eigener Cache data/.cache_g3_52k_chip1_nosolver.h5 (Marker nosolverinputs_v1 in beiden Schluesseln; die Datei-Bloecke der
#     5.100 Dateien werden NEU gebaut, Loeser entfaellt beim Merkmalsbau).
# Spec models/g3-b20sN.spec.json = Kopie von models/g3-b18sN.spec.json.
# Schritte je Seed (Name g3-b20sN), Seeds nacheinander, der Cache wird einmal gebaut:
#   (0) Vorbedingungen, bricht ab (kein Reparieren, melden); mit -DryRun nur melden und die Befehle drucken
#   (1) Fenster-Cache aus den Datei-Bloecken bauen/fuegen (nur wenn die Datei fehlt)
#   (2) Rumpf: train.py, Klasse b20, --load g2-b87sN, 4 Epochen, --name g3-b20sN_p
#   (2b) Epochenwahl (kleinste policy_val_loss) -> evaluations/artifacts/g3_b20_epoch_choice.json
#   (3)-(6) A1, Stufe 1, Stufe 2, Export (leaf eu), native Paritaet mit Chip-Korpus (g3_block_stages.ps1)
# Abbruch bei: MOSAIC_*-Variablen in der Shell (ausser MOSAIC_ENTITY_NATIVE), belegter GPU (train.py, round_block_probe, export_onnx,
# checkpoint_val_eval), vorhandenen Zieldateien, fehlenden Eingaengen. Mit -DryRun bleibt das bei Warnungen, es werden nur die Befehle
# gedruckt (und nichts geschrieben). Die Belegt-Pruefung sperrt nur andere GPU-Laeufe (CLAUDE.md, Stand 2026-12-05).
# -Cell b31 (par.4i-h-11): Klasse b31 = b30 plus MOSAIC_FEATURE_FORMULA 2, eigener Cache, Namen g3-b31sN.
# -Cell b30 (par.4i-h-8 Schritt B): Rezeptklasse b30 = b20 plus Reihen-Info auf dem Zell-Token, Namen g3-b30sN, Status
# logs/g3_b30.status, Artefakte g3_b30_*; sonst derselbe Ablauf.
# Ende-Signal: logs/g3_b20.status: "laeuft g3-b20sN <Schritt> seit <Zeit>", "fertig <Zeit> wanduhr_s ..." oder "FEHLER <Schritt> <Code> <Zeit>".
# Laufzeit: evaluations/artifacts/g3_b20_chain_laufzeit.json (nicht im DryRun); je Schritt zusaetzlich in den Manifesten und im Artefakt
# der Sonde (round_block_posttrain_g3-b20sN*.json).
# Start im Terminal-Tab aus dem Projektordner, ohne Pipe und ohne Umleitung, NUR auf Wort des Nutzers:
#   pwsh -NoProfile -File tools/chains/entity_g3_b20.ps1
param(
    [ValidateSet("b20", "b30", "b31")][string]$Cell = "b20",
    [ValidateSet(1, 2)][int[]]$Seed = @(1, 2),
    [ValidateRange(1, 55)][int]$Bound = 30,
    [ValidateSet("cuda", "cpu")][string]$Device = "cuda",
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$t0 = Get-Date
$outArm = "g3-$Cell"
$status = "logs/g3_$Cell.status"
$choiceOut = "evaluations/artifacts/g3_$($Cell)_epoch_choice.json"
$runtimeOut = "evaluations/artifacts/g3_$($Cell)_chain_laufzeit.json"
New-Item -ItemType Directory -Force logs | Out-Null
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
. (Join-Path $PSScriptRoot "g3_block_stages.ps1")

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
$recipePath = "models/entity_g3_train.recipe.json"
if (-not (Test-Path $recipePath)) { Fail "fehlt: $recipePath" }
$recipe = Get-Content $recipePath -Raw -Encoding utf8 | ConvertFrom-Json
$cls = $recipe.classes.$Cell
if ($null -eq $cls) { Fail "Klasse $Cell fehlt im Rezept $recipePath" }
$fileList = [string]$cls.file_list
$cacheFile = [string]$cls.cache_file
if ($fileList -notmatch 'window_entity_g3_52k\.txt$') { Fail "file_list der Klasse $Cell ist nicht die 52k-Fensterliste von g3-b16: $fileList" }
if ($cls.env.MOSAIC_NO_SOLVER_INPUTS -ne "1" -or $cls.env.MOSAIC_NO_SOLVER_WARMSTART -ne "slice") {
    Fail "Klasse $Cell traegt MOSAIC_NO_SOLVER_INPUTS 1 und MOSAIC_NO_SOLVER_WARMSTART slice nicht (Rezept geaendert?)"
}
if ($cls.env.MOSAIC_CHIP_MEMORY_FEATURES -ne "1") { Fail "Klasse $Cell traegt MOSAIC_CHIP_MEMORY_FEATURES 1 nicht (Rezept geaendert?)" }
$chip = $true
$trainList = "data/window_entity_g3_52k_train.txt"
$valList = "data/window_entity_g3_val.txt"
$expectEpochs = [int]$(if ($null -ne $cls.epochs) { $cls.epochs } else { $recipe.common.epochs })

$plan = @()
foreach ($s in $Seed) {
    $name = "$outArm" + "s$s"
    $load = "g2-b87s$s"
    $bodyName = "$($name)_p"
    # Platzhalter-Rumpfstand fuer Zieldateien und DryRun; der echte Stand folgt nach dem Rumpf aus der Epochenwahl
    $bpTargets = Get-G3BlockPlan -Name $name -Ckpt "models/alphazero_$($bodyName)_ep<K>.pth" -RecipePath $recipePath -RecipeClass $Cell `
        -TrainList $trainList -ValList $valList -Device $Device -Bound $Bound -Chip $chip
    $specSrc = "models/g3-b18s$s.spec.json"
    $spec = "models/$name.spec.json"
    $bodyTargets = @("models/alphazero_$bodyName.pth") + @(1..$expectEpochs | ForEach-Object { "models/alphazero_$($bodyName)_ep$_.pth" })
    foreach ($f in @($recipePath, $fileList, $trainList, $valList, "models/alphazero_$load.pth", $specSrc)) { if (-not (Test-Path $f)) { $problems += "fehlt: $f" } }
    foreach ($f in ((Get-G3BlockTargets $bpTargets) + @($spec) + $bodyTargets)) { if (Test-Path $f) { $problems += "liegt schon: $f (nicht ueberschreiben, melden)" } }
    $plan += [pscustomobject]@{ Seed = $s; Name = $name; Load = $load; BodyName = $bodyName; BpTargets = $bpTargets; SpecSrc = $specSrc; Spec = $spec }
}
foreach ($f in @($choiceOut, $runtimeOut)) { if (Test-Path $f) { $problems += "liegt schon: $f (nicht ueberschreiben, melden)" } }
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

# Umgebung dieser Kette: S4-Variante fuer ALLE Schritte (Cache, Rumpf, Bloecke, Export, Paritaet)
$s4Env = [ordered]@{ MOSAIC_NO_SOLVER_INPUTS = "1"; MOSAIC_NO_SOLVER_WARMSTART = "slice" }
# -Cell b31 (par.4i-h-11): Merkmalsformel 2 aus der Klasse, ebenfalls fuer ALLE Schritte (Cache-Schluessel +ff2,
# Rumpf, Bloecke, Export mit Kennung mosaic.feature_formula, Paritaet)
if ($null -ne $cls.env.MOSAIC_FEATURE_FORMULA) { $s4Env["MOSAIC_FEATURE_FORMULA"] = [string]$cls.env.MOSAIC_FEATURE_FORMULA }
# (1) Cache: Umgebung wie der Block-Bau (entity_g3_plan_t.ps1) plus Chip-Faktor, plus S4-Variante
$mergeEnv = [ordered]@{
    MOSAIC_CACHE_MARGIN_DIST = "1"; MOSAIC_FEATURES_FROM_RUST = "1"; MOSAIC_IGNORE_POLICY_TARGET_VALID = "1"
    MOSAIC_MARGIN_NOW_BOOKED = "1"; MOSAIC_MASK_DICE_PHASE_VALUE = "1"; MOSAIC_MOON_TARGET_SOURCE = "label"
    MOSAIC_CACHE_ROOT_MARGIN_MOMENTS = "1"; MOSAIC_CHIP_MEMORY_FEATURES = "1"
}
foreach ($k in $s4Env.Keys) { $mergeEnv[$k] = $s4Env[$k] }
$mergeArgs = @("-X", "utf8", "-u", "tools/build_cache_incremental.py", "--data-dir", "data", "--encoder", "2d",
               "--value-target-variant", "nortv", "--workers", "4", "--file-list", $trainList, "--merge-out", $cacheFile)
Write-Host "=== $(Get-Date -Format s) $outArm (Rumpf wie g3-b16 ohne Loeser-Eingaben, Seeds $($Seed -join ','), Fenster 52k, Chip-Gedaechtnis $chip, Cache $cacheFile, Geraet $Device); Nebenlast: $($sideLoad.Count) Prozess(e)"
if ($DryRun) {
    Write-Host "[DryRun] Umgebung aller Schritte: $(($s4Env.Keys | ForEach-Object { "$_=$($s4Env[$_])" }) -join ' ') (Shell-Variablen der Kette)"
    Write-Host "[DryRun] Cache fehlt: $(-not (Test-Path $cacheFile)); dann mit Umgebung $(($mergeEnv.Keys | ForEach-Object { "$_=$($mergeEnv[$_])" }) -join ' '):"
    Write-Host "[DryRun] $(Format-Cmd $mergeArgs)"
    Write-Host "[DryRun] Remove-Item Env:MOSAIC_ENTITY_NATIVE"
    foreach ($p in $plan) {
        $bodyArgs = @("-X", "utf8", "-u", "train.py", "--recipe", $recipePath, "--class", $Cell, "--load", $p.Load, "--name", $p.BodyName, "--seed", "$($p.Seed)")
        Write-Host "[DryRun] $($p.Name): Rumpf:"
        Write-Host "[DryRun] $(Format-Cmd $bodyArgs)"
        Write-Host "[DryRun] $($p.Name): Epochenwahl (kleinste policy_val_loss aus epoch_history von models/manifest_train_$($p.BodyName)_*.json, nach dem Rumpf) -> $choiceOut; Stufen mit <K> = gewaehlte Epoche:"
        Write-G3BlockDryRun $p.BpTargets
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
    & python @mergeArgs
    $rc = $LASTEXITCODE
    foreach ($k in $extra) { Remove-Item "Env:$k" -ErrorAction SilentlyContinue }
    $LASTEXITCODE = $rc
    Assert-Ok "Cache fuegen"
    if (-not (Test-Path $cacheFile)) { Fail "Cache fuegen ohne Datei: $cacheFile" }
}
Remove-Item Env:MOSAIC_ENTITY_NATIVE -ErrorAction SilentlyContinue

$choice = [ordered]@{
    tool = "tools/chains/entity_g3_b20.ps1"; prereg = "evaluations/PREREG_entity_net_tiling.md par.4i-h"
    regel = "Epoche mit kleinster policy_val_loss aus epoch_history des neuesten Manifests, ohne Brier-Schranke; Gleichstand: fruehere Epoche (wie g3-b18, PREREG_entity_g3_window.md par.15.6)"
    quelle = $outArm; rezeptklasse_der_sonde = $Cell; bound = $Bound; seeds = [ordered]@{ }
}
$secs = [ordered]@{}
foreach ($p in $plan) {
    $script:cur = $p.Name
    $ts = Get-Date
    # ---- (2) Rumpf ----
    Set-Step "rumpf"
    $bodyArgs = @("-X", "utf8", "-u", "train.py", "--recipe", $recipePath, "--class", $Cell, "--load", $p.Load, "--name", $p.BodyName, "--seed", "$($p.Seed)")
    & python @bodyArgs
    Assert-Ok "Rumpf $($p.BodyName)"
    # ---- (2b) Epochenwahl ----
    Set-Step "epochenwahl"
    $ch = Get-BodyEpochChoice $p.BodyName $expectEpochs
    if (-not $ch.Ok) { Fail $ch.Why 2 }
    $ckpt = "models/alphazero_$($p.BodyName)_ep$($ch.Epoch).pth"
    if (-not (Test-Path $ckpt)) { Fail "Rumpfstand fehlt: $ckpt" 2 }
    $choice.seeds["seed$($p.Seed)"] = [ordered]@{
        manifest = $ch.Manifest; gewaehlte_epoche = $ch.Epoch; checkpoint = $ckpt
        checkpoint_sha256 = (Get-FileHash $ckpt -Algorithm SHA256).Hash.ToLower(); epochen = $ch.Table
    }
    $choice | ConvertTo-Json -Depth 6 | Set-Content $choiceOut -Encoding utf8
    Write-Host "      Wahl Seed $($p.Seed): Epoche $($ch.Epoch) (kleinste policy_val_loss) -> $ckpt"
    # ---- (3) bis (6) A1, Stufe 1, Stufe 2, Export, Paritaet (tools/chains/g3_block_stages.ps1) ----
    $bp = Get-G3BlockPlan -Name $p.Name -Ckpt $ckpt -RecipePath $recipePath -RecipeClass $Cell -TrainList $trainList -ValList $valList `
        -Device $Device -Bound $Bound -Chip $chip
    Invoke-G3BlockStages $bp
    # b31 (par.4i-h-11): der Export MUSS die Kennung tragen, sonst rechnet die Engine fuer dieses Netz Formel 1,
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
    kette = "tools/chains/entity_g3_b20.ps1"; prereg = "evaluations/PREREG_entity_net_tiling.md par.4i-h"
    laufzeit = [ordered]@{ wanduhr_s = $wall; cpu_s = $null; threads = $null; s_je_partie = $null
                           hinweis = "cpu_s und threads je Schritt in den Manifesten (models/manifest_train_g3-b20sN_p_*, round_block_posttrain_g3-b20sN*); Kette misst nur die Wanduhr" }
    wanduhr_s_je_seed = $secs; schritte_wanduhr_s = $script:stepTimes; geraet = $Device
    nebenlast_prozesse_beim_start = $sideLoad; gebremst = ($sideLoad.Count -gt 0)
}
$art | ConvertTo-Json -Depth 5 | Set-Content $runtimeOut -Encoding utf8
"fertig $(Get-Date -Format s) wanduhr_s $wall" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) $outArm fertig, Wanduhr $wall s (Laufzeiten: $runtimeOut, Manifeste, round_block_posttrain_g3-b20sN*.json)"
