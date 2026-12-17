# DAgger Runde 1, Nachtraining Variante A (g3-b25sN) und B (g3-b26sN) (evaluations/PREREG_entity_net_tiling.md par.4i-h-4):
# der Schueler g3-b20sN (ohne Loeser-Eingaenge) lernt mit 2 Epochen weiter auf 100 DAgger-Dateien (Lehrer-Policy, label_source
# "teacher") + 400 Fensterdateien; A = nur flat_branch und fusion trainierbar, B = volles Nachtraining. Seed gegen Seed.
# Herkunft und Bezug:
#   - Bauform wie tools/chains/entity_g3_b20.ps1 (Cache fuegen, Rumpf, Epochenwahl, Rundenbloecke ueber tools/chains/g3_block_stages.ps1
#     per Punkt-Quelltext, Export leaf eu, native Paritaet); Rezept models/entity_g3_dagger_r1_train.recipe.json (Klassen a1, a2, b1, b2 =
#     Variante und Seed; je Klasse eigene Dateiliste und eigener Cache, weil round_block_probe cache_file aus der Klasse liest).
#   - train.py --load g3-b20sN baut das Netz OHNE Rundenbloecke (Klasse faehrt --margin-round-blocks none, die margin_round_heads.* fallen beim
#     Laden weg); darum laufen die Rundenbloecke nach jedem Nachtraining neu (Rumpfstand = Epoche mit der kleinsten policy_val_loss).
#   - MOSAIC_NO_SOLVER_WARMSTART slice wirkt beim Laden des schon 828-breiten Checkpoints NICHT (train.py:2226-2229: der Zweig greift nur bei
#     Breite minus 92 gleich neuer Breite); die Klasse traegt die Variable trotzdem, damit das Klassen-env dem Rezept von b20 gleicht (Abgleich der Sonde).
# Ablauf (Netze in der Reihenfolge A s1, B s1, A s2, B s2):
#   (0) Vorbedingungen, bricht ab (kein Reparieren, melden); mit -DryRun nur melden und alle Befehle drucken
#   (1) Warten auf logs/dagger_r1_return.status mit "geprueft" (schreibt der Koordinator); dann je Seed: Listen (tools/build_dagger_r1_lists.py),
#       Cache (tools/build_cache_incremental.py mit der Umgebung von entity_g3_b20.ps1; CPU, darf neben einem GPU-Lauf), Label-Pruefung
#       (tools/probes/dagger_label_check.py, Exit != 0 = FEHLER)
#   (2) Warten auf D3 fertig (logs/d3_stage1.status mit "fertig") und freie GPU (kein train.py, export_onnx, round_block_probe,
#       checkpoint_val_eval, tiling_module_fidelity)
#   (3) Rumpf-Training je Netz (Name g3-b2XsN_p) mit Epochenwahl (kleinste policy_val_loss) -> evaluations/artifacts/g3_dagger_r1_<netz>_epoch_choice.json
#   (4) je Netz A1, Stufe 1, Stufe 2, Export (leaf eu), native Paritaet (g3_block_stages.ps1; entfaellt mit -NoBlocks); Spec = Kopie von models/g3-b20sN.spec.json
#   (5) K8a je Netz (tools/probes/value_tower_move_divergence.py, Argumente der Ausgangsmessung evaluations/artifacts/k8a_dagger_baseline_b20s1_vs_b18s1.json:
#       A = g3-b18sN-Leafeu, B = neues Netz, Spec g3-b18s1, Fenster data/window_entity_g3_val.txt, 400 Sims, --no-root-value; ohne S4-Variablen in der
#       Shell) -> evaluations/artifacts/k8a_dagger_r1_<netz>.json (entfaellt mit -NoK8a)
# Abbruch bei: MOSAIC_*-Variablen in der Shell (ausser MOSAIC_ENTITY_NATIVE), vorhandenen Zieldateien, fehlenden Eingaengen. Listen, Cache und
# Label-Pruefung werden uebersprungen, wenn sie schon liegen (Wiederaufnahme nach Abbruch); die Label-Pruefung liegt dann als Artefakt vor und wird gelesen.
# Variante f (g3-b28sN, par.4i-h-4 Punkt 3f): wie b (volles Nachtraining), aber VOLLES Fenster (data/window_dagger_r1f_sN.txt = g3-b20-Fenster plus die 100
# DAgger-Dateien, tools/build_dagger_r1_lists.py --full-window) und die DAgger-Zeilen per GEWICHT auf 20 Prozent der Gewichtssumme (train.py --file-weight-share,
# engine/py/file_row_weight.py) statt per gekuerzter Liste; eigener Cache data/.cache_g3_dagger_r1f_sN_nosolver.h5 aus data/window_dagger_r1f_sN_train.txt
# (5.200 Dateien ohne Val; die Datei-Bloecke liegen fast alle schon, der Bau ist dann nur das Zusammenfuegen). Sonst dieselben Schritte (3) bis (5).
# Parameter: -Seed (1,2), -Variant (a,b,p,f; p = g3-b27sN, wie a mit Policy-Verlust allein; f = g3-b28sN, volles Fenster mit Dateigewicht), -DryRun (nichts wartet, nichts laeuft), -SkipWait (nur mit -DryRun), -NoBlocks, -NoK8a.
# Ende-Signal: logs/g3_dagger_r1_train.status: "laeuft <netz> <schritt> seit <Zeit>", "wartet <worauf> seit <Zeit>", "fertig <Zeit> wanduhr_s ..." oder
# "FEHLER <Schritt> <Code> <Zeit>". Laufzeit: evaluations/artifacts/g3_dagger_r1_train_laufzeit.json (nicht im DryRun).
# Start im Terminal-Tab aus dem Projektordner, ohne Pipe und ohne Umleitung, NUR auf Wort des Nutzers:
#   pwsh -NoProfile -File tools/chains/entity_g3_dagger_r1_train.ps1
param(
    [ValidateSet(1, 2)][int[]]$Seed = @(1, 2),
    [ValidateSet("a", "b", "p", "f")][string[]]$Variant = @("a", "b"),
    [ValidateRange(1, 55)][int]$Bound = 30,
    [ValidateSet("cuda", "cpu")][string]$Device = "cuda",
    [switch]$DryRun,
    [switch]$SkipWait,
    [switch]$NoBlocks,
    [switch]$NoK8a
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$t0 = Get-Date
$status = "logs/g3_dagger_r1_train.status"
$returnStatus = "logs/dagger_r1_return.status"
$d3Status = "logs/d3_stage1.status"
$runtimeOut = "evaluations/artifacts/g3_dagger_r1_train_laufzeit_s$(($Seed | Sort-Object) -join '')$(if ($Variant -contains 'p') { '_p' })$(if ($Variant -contains 'f') { '_f' }).json"  # je Seed-Auswahl, damit ein Nachlauf -Seed 2 nicht abbricht
$recipePath = "models/entity_g3_dagger_r1_train.recipe.json"
$valList = "data/window_entity_g3_val.txt"
$gpuPattern = 'train\.py|export_onnx|round_block_probe|checkpoint_val_eval|tiling_module_fidelity'
if ($SkipWait -and -not $DryRun) { Write-Host "ABBRUCH: -SkipWait gilt nur mit -DryRun"; exit 2 }
New-Item -ItemType Directory -Force logs | Out-Null
$script:step = "start"
$script:cur = "g3-dagger-r1"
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

# Warten auf eine Bedingung (Scriptblock liefert $true), alle 60 s eine Fortschrittszeile; Status "wartet ..."
function Wait-Until([string]$what, [scriptblock]$cond) {
    $since = Get-Date -Format s
    "wartet $what seit $since" | Set-Content $status
    $n = 0
    while (-not (& $cond)) {
        $n++
        Write-Host "[wartet] $(Get-Date -Format s) $what (seit $since, Pruefung $n)"
        Start-Sleep -Seconds 60
    }
    Write-Host "[wartet] $(Get-Date -Format s) Bedingung erfuellt: $what"
}
function Test-StatusContains([string]$path, [string]$word) {
    if (-not (Test-Path $path)) { return $false }
    return ((Get-Content $path -Raw -Encoding utf8) -match $word)
}
function Get-GpuBusy { return @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match $gpuPattern }) }

# Epochenwahl wie entity_g3_b20.ps1 (par.15.6): kleinste policy_val_loss, Gleichstand die fruehere Epoche; liest das NEUESTE Manifest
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
if (-not (Test-Path $recipePath)) { Fail "fehlt: $recipePath" }
$recipe = Get-Content $recipePath -Raw -Encoding utf8 | ConvertFrom-Json
$expectEpochs = [int]$recipe.common.epochs
$chip = $true
foreach ($f in @("tools/build_dagger_r1_lists.py", "tools/probes/dagger_label_check.py", "tools/build_cache_incremental.py", "data/window_entity_g3_52k_train.txt", $valList)) {
    if (-not (Test-Path $f)) { $problems += "fehlt: $f" }
}
if (-not $NoK8a -and -not (Test-Path "tools/probes/value_tower_move_divergence.py")) { $problems += "fehlt: tools/probes/value_tower_move_divergence.py" }
# Umgebung der Kette: S4-Variante (alle Schritte) und Cache-Umgebung wie entity_g3_b20.ps1
$s4Env = [ordered]@{ MOSAIC_NO_SOLVER_INPUTS = "1"; MOSAIC_NO_SOLVER_WARMSTART = "slice" }
$mergeEnv = [ordered]@{
    MOSAIC_CACHE_MARGIN_DIST = "1"; MOSAIC_FEATURES_FROM_RUST = "1"; MOSAIC_IGNORE_POLICY_TARGET_VALID = "1"
    MOSAIC_MARGIN_NOW_BOOKED = "1"; MOSAIC_MASK_DICE_PHASE_VALUE = "1"; MOSAIC_MOON_TARGET_SOURCE = "label"
    MOSAIC_CACHE_ROOT_MARGIN_MOMENTS = "1"; MOSAIC_CHIP_MEMORY_FEATURES = "1"
}
foreach ($k in $s4Env.Keys) { $mergeEnv[$k] = $s4Env[$k] }

# Netze in der Reihenfolge Seed-aussen, Variante-innen: A s1, B s1, A s2, B s2
$plan = @()
foreach ($s in ($Seed | Sort-Object)) {
    foreach ($v in @("a", "b", "p", "f")) {
        if ($Variant -notcontains $v) { continue }
        $arm = @{ "a" = "g3-b25"; "b" = "g3-b26"; "p" = "g3-b27"; "f" = "g3-b28" }[$v]  # p: wie a, nur Policy-Verlust (par.4i-h-4 Punkt 3e)
        $name = "$arm" + "s$s"
        $cls = "$v$s"
        $cc = $recipe.classes.$cls
        if ($null -eq $cc) { Fail "Klasse $cls fehlt im Rezept $recipePath" }
        if ($cc.env.MOSAIC_NO_SOLVER_INPUTS -ne "1" -or $cc.env.MOSAIC_CHIP_MEMORY_FEATURES -ne "1") { Fail "Klasse $cls traegt die b20-Umgebung nicht (Rezept geaendert?)" }
        if (($v -in @("a", "p")) -ne ($null -ne $cc.trainable_groups)) { Fail "Klasse $cls : trainable_groups passt nicht zur Variante $v" }
        $bodyName = "$($name)_p"
        $trainList = if ($v -eq "f") { "data/window_dagger_r1f_s$($s)_train.txt" } else { "data/window_dagger_r1_s$($s)_train.txt" }
        if ($v -eq "f" -and $cc.file_weight_share -notmatch "^selfplay_g3-b20s$s-dagger-r1_=") { Fail "Klasse $cls traegt file_weight_share fuer die DAgger-Dateien von Seed $s nicht" }
        $bp = Get-G3BlockPlan -Name $name -Ckpt "models/alphazero_$($bodyName)_ep<K>.pth" -RecipePath $recipePath -RecipeClass $cls `
            -TrainList $trainList -ValList $valList -Device $Device -Bound $Bound -Chip $chip
        $specSrc = "models/g3-b20s$s.spec.json"
        $spec = "models/$name.spec.json"
        $choiceOut = "evaluations/artifacts/g3_dagger_r1_$($name)_epoch_choice.json"
        $k8aOut = "evaluations/artifacts/k8a_dagger_r1_$name.json"
        $bodyTargets = @("models/alphazero_$bodyName.pth") + @(1..$expectEpochs | ForEach-Object { "models/alphazero_$($bodyName)_ep$_.pth" })
        foreach ($f in @("models/alphazero_g3-b20s$s.pth", $specSrc)) { if (-not (Test-Path $f)) { $problems += "fehlt: $f" } }
        if (-not $NoK8a) {
            foreach ($f in @("models/alphazero_g3-b18s$($s)_leafeu.onnx", "models/g3-b18s1.spec.json")) { if (-not (Test-Path $f)) { $problems += "fehlt: $f" } }
        }
        $targets = @($choiceOut, $runtimeOut) + $bodyTargets
        if (-not $NoBlocks) { $targets += @(Get-G3BlockTargets $bp) + @($spec) }
        if (-not $NoK8a) { $targets += @($k8aOut) }
        foreach ($f in $targets) { if (Test-Path $f) { $problems += "liegt schon: $f (nicht ueberschreiben, melden)" } }
        $plan += [pscustomobject]@{ Seed = $s; Variant = $v; Class = $cls; Name = $name; Load = "g3-b20s$s"; BodyName = $bodyName; TrainList = $trainList
                                    Bp = $bp; SpecSrc = $specSrc; Spec = $spec; ChoiceOut = $choiceOut; K8aOut = $k8aOut }
    }
}
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { $problems += "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" }
# DAgger-Eingaenge: im DryRun nur Warnung (die Partien kommen erst ueber die Rueckmeldung), sonst werden sie nach dem Warten geprueft
if ($DryRun) {
    if (-not (Test-Path $returnStatus)) { $problems += "fehlt noch: $returnStatus (der Koordinator schreibt es mit 'geprueft')" }
    $nd = @(Get-ChildItem "data/selfplay_g3-b20s*-dagger-r1_*.pkl" -ErrorAction SilentlyContinue).Count
    if ($nd -ne 200) { $problems += "DAgger-Dateien im Baum: $nd (erwartet 200 = 2 Seeds x 100)" }
    if (-not (Test-Path $d3Status)) { $problems += "fehlt noch: $d3Status (die D3-Sitzung schreibt es)" }
}
if ($problems.Count -gt 0) {
    foreach ($p in $problems) { Write-Host ($(if ($DryRun) { "WARNUNG: " } else { "ABBRUCH: " }) + $p) }
    if (-not $DryRun) { Fail ($problems -join "; ") 2 }
}
$sideLoad = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|arena|self_play|probe' } |
    ForEach-Object { ($_.CommandLine -replace '\s+', ' ').Substring(0, [math]::Min(120, ($_.CommandLine -replace '\s+', ' ').Length)) })

$listArgs = @("-X", "utf8", "-u", "tools/build_dagger_r1_lists.py", "--seed") + @($Seed | Sort-Object | ForEach-Object { "$_" })
$listArgsFull = $listArgs + @("--full-window")
$useR1 = [bool]($Variant | Where-Object { $_ -in @("a", "b", "p") })   # Listen/Cache der 500er-Fenster nur, wenn eine solche Variante laeuft
$useFull = $Variant -contains "f"
function Get-CacheArgs([int]$s, [string]$kind = "") {
    $lst = if ($kind -eq "f") { "data/window_dagger_r1f_s$($s)_train.txt" } else { "data/window_dagger_r1_s$($s)_train.txt" }
    $out = if ($kind -eq "f") { "data/.cache_g3_dagger_r1f_s$($s)_nosolver.h5" } else { "data/.cache_g3_dagger_r1_s$($s)_nosolver.h5" }
    return @("-X", "utf8", "-u", "tools/build_cache_incremental.py", "--data-dir", "data", "--encoder", "2d", "--value-target-variant", "nortv",
             "--workers", "4", "--file-list", $lst, "--merge-out", $out)
}
function Get-LabelArgs([int]$s) {
    return @("-X", "utf8", "-u", "tools/probes/dagger_label_check.py", "--seed", "$s", "--out", "evaluations/artifacts/dagger_r1_label_check_s$s.json")
}
function Get-TrainArgs([object]$p) {
    return @("-X", "utf8", "-u", "train.py", "--recipe", $recipePath, "--class", $p.Class, "--load", $p.Load, "--name", $p.BodyName, "--seed", "$($p.Seed)")
}
function Get-K8aArgs([object]$p) {
    return @("-X", "utf8", "-u", "tools/probes/value_tower_move_divergence.py", "--model-a", "models/alphazero_g3-b18s$($p.Seed)_leafeu.onnx",
             "--model-b", "models/alphazero_$($p.Name)_leafeu.onnx", "--spec", "models/g3-b18s1.spec.json", "--window", $valList,
             "--no-root-value", "--out", $p.K8aOut)
}

Write-Host "=== $(Get-Date -Format s) DAgger Runde 1: Netze $(($plan | ForEach-Object { $_.Name }) -join ', '); Geraet $Device; Nebenlast: $($sideLoad.Count) Prozess(e)"
if ($DryRun) {
    Write-Host "[DryRun] Umgebung aller Schritte: $(($s4Env.Keys | ForEach-Object { "$_=$($s4Env[$_])" }) -join ' ') (Shell-Variablen der Kette; vor K8a entfernt)"
    Write-Host "[DryRun] (1) Warten (60 s Takt): $returnStatus enthaelt 'geprueft'$(if ($SkipWait) { ' [-SkipWait: im DryRun nie gewartet]' })"
    if ($useR1) { Write-Host "[DryRun] Listen (falls fehlend): $(Format-Cmd $listArgs)" }
    if ($useFull) { Write-Host "[DryRun] Listen volles Fenster (falls fehlend): $(Format-Cmd $listArgsFull)" }
    foreach ($s in ($Seed | Sort-Object)) {
        foreach ($kind in @($(if ($useR1) { "" }), $(if ($useFull) { "f" })) | Where-Object { $null -ne $_ }) {
            Write-Host "[DryRun] Seed ${s}: Cache$(if ($kind -eq 'f') { ' (volles Fenster, Beilage .filerows.json)' }) (falls fehlend) mit Umgebung $(($mergeEnv.Keys | ForEach-Object { "$_=$($mergeEnv[$_])" }) -join ' '):"
            Write-Host "[DryRun] $(Format-Cmd (Get-CacheArgs $s $kind))"
        }
        Write-Host "[DryRun] Seed ${s}: Label-Pruefung (Exit != 0 = FEHLER; Artefakt liegt es schon, wird es gelesen):"
        Write-Host "[DryRun] $(Format-Cmd (Get-LabelArgs $s))"
    }
    Write-Host "[DryRun] (2) Warten (60 s Takt): $d3Status enthaelt 'fertig' UND kein python mit $gpuPattern"
    Write-Host "[DryRun] Remove-Item Env:MOSAIC_ENTITY_NATIVE"
    foreach ($p in $plan) {
        Write-Host "[DryRun] (3) $($p.Name) (Klasse $($p.Class)): Rumpf:"
        Write-Host "[DryRun] $(Format-Cmd (Get-TrainArgs $p))"
        Write-Host "[DryRun] $($p.Name): Epochenwahl (kleinste policy_val_loss aus epoch_history von models/manifest_train_$($p.BodyName)_*.json, $expectEpochs Epochen) -> $($p.ChoiceOut)"
    }
    if (-not $NoBlocks) {
        foreach ($p in $plan) {
            Write-Host "[DryRun] (4) $($p.Name): Rundenbloecke, Export, Paritaet (<K> = gewaehlte Epoche):"
            Write-G3BlockDryRun $p.Bp
            Write-Host "[DryRun] Copy-Item $($p.SpecSrc) $($p.Spec)"
        }
    }
    if (-not $NoK8a) {
        Write-Host "[DryRun] (5) Remove-Item Env:MOSAIC_NO_SOLVER_INPUTS, Env:MOSAIC_NO_SOLVER_WARMSTART"
        foreach ($p in $plan) { Write-Host "[DryRun] (5) $($p.Name): K8a:"; Write-Host "[DryRun] $(Format-Cmd (Get-K8aArgs $p))" }
    }
    Write-Host "[DryRun] Status: $status; Laufzeit-Artefakt: $runtimeOut"
    exit 0
}

# ---- (1) Warten auf die Rueckmeldung, dann Listen, Caches, Label-Pruefung ----
# "geprueft" gibt alle Seeds frei, "geprueft s1" nur Seed 1 (Koordinator, falls s2 spaeter kommt); jeder Seed von -Seed muss frei sein
function Test-ReturnReady {
    if (-not (Test-StatusContains $returnStatus "geprueft")) { return $false }
    $txt = Get-Content $returnStatus -Raw -Encoding utf8
    if ($txt -notmatch 'geprueft\s+s\d') { return $true }
    foreach ($s in $Seed) { if ($txt -notmatch "s$s\b") { return $false } }
    return $true
}
Wait-Until "$returnStatus enthaelt 'geprueft' fuer Seed $($Seed -join ',')" { Test-ReturnReady }
foreach ($s in ($Seed | Sort-Object)) {
    foreach ($f in @("data/window_dagger_r1_s$($s)_train.txt", "data/window_dagger_r1_s$s.txt")) {
        if ((Test-Path $f) -and -not (Test-Path "data/window_dagger_r1_s$($s)_train.txt")) { Fail "Liste $f liegt, die Gegenliste nicht (unvollstaendig, melden)" 2 }
    }
}
$missingLists = @($Seed | Where-Object { -not (Test-Path "data/window_dagger_r1_s$($_)_train.txt") })
if ($useR1 -and $missingLists.Count -gt 0) {
    $script:cur = "g3-dagger-r1"
    Set-Step "listen"
    & python @listArgs
    Assert-Ok "Listen bauen"
}
$missingFull = @($Seed | Where-Object { -not (Test-Path "data/window_dagger_r1f_s$($_)_train.txt") -or -not (Test-Path "data/window_dagger_r1f_s$($_).txt") })
if ($useFull -and $missingFull.Count -gt 0) {
    $script:cur = "g3-dagger-r1"
    Set-Step "listen-volles-fenster"
    & python @listArgsFull
    Assert-Ok "Listen volles Fenster bauen"
}
foreach ($k in $s4Env.Keys) { Set-Item -Path "Env:$k" -Value $s4Env[$k] }
foreach ($s in ($Seed | Sort-Object)) {
    $script:cur = "g3-dagger-r1-s$s"
    foreach ($kind in @($(if ($useR1) { "" }), $(if ($useFull) { "f" })) | Where-Object { $null -ne $_ }) {
        $cacheFile = "data/.cache_g3_dagger_r1$($kind)_s$($s)_nosolver.h5"
        if (-not (Test-Path $cacheFile)) {
            Set-Step "cache$kind"
            $extra = @($mergeEnv.Keys | Where-Object { -not $s4Env.Contains($_) })
            foreach ($k in $extra) { Set-Item -Path "Env:$k" -Value $mergeEnv[$k] }
            & python @(Get-CacheArgs $s $kind)
            $rc = $LASTEXITCODE
            foreach ($k in $extra) { Remove-Item "Env:$k" -ErrorAction SilentlyContinue }
            $LASTEXITCODE = $rc
            Assert-Ok "Cache fuegen Seed $s $kind"
            if (-not (Test-Path $cacheFile)) { Fail "Cache fuegen ohne Datei: $cacheFile" }
        }
        if ($kind -eq "f" -and -not (Test-Path "$cacheFile.filerows.json")) { Fail "Beilage fehlt: $cacheFile.filerows.json (Cache mit der aktuellen build_cache_incremental.py neu fuegen; Datei $cacheFile vorher nach Absprache entfernen)" 2 }
    }
    $labelOut = "evaluations/artifacts/dagger_r1_label_check_s$s.json"
    if (-not (Test-Path $labelOut)) {
        Set-Step "label-pruefung"
        & python @(Get-LabelArgs $s)
        Assert-Ok "Label-Pruefung Seed $s (Teacher-Anteil unter 50 Prozent oder Teacher-Zeilen ohne Policy-Gewicht)"
    } else {
        $lc = Get-Content $labelOut -Raw -Encoding utf8 | ConvertFrom-Json
        if (@($lc.durchgefallen).Count -gt 0 -or @($lc.probleme).Count -gt 0) { Fail "$labelOut meldet durchgefallen/probleme: $(@($lc.durchgefallen) + @($lc.probleme) -join '; ')" 2 }
    }
}

# ---- (2) Warten auf D3 und freie GPU ----
$script:cur = "g3-dagger-r1"
Wait-Until "$d3Status enthaelt 'fertig' und GPU frei" { (Test-StatusContains $d3Status "fertig") -and ((Get-GpuBusy).Count -eq 0) }
Remove-Item Env:MOSAIC_ENTITY_NATIVE -ErrorAction SilentlyContinue

# ---- (3) Rumpf-Trainings mit Epochenwahl ----
$ckpts = @{}
foreach ($p in $plan) {
    $script:cur = $p.Name
    Set-Step "rumpf"
    & python @(Get-TrainArgs $p)
    Assert-Ok "Rumpf $($p.BodyName)"
    Set-Step "epochenwahl"
    $ch = Get-BodyEpochChoice $p.BodyName $expectEpochs
    if (-not $ch.Ok) { Fail $ch.Why 2 }
    $ckpt = "models/alphazero_$($p.BodyName)_ep$($ch.Epoch).pth"
    if (-not (Test-Path $ckpt)) { Fail "Rumpfstand fehlt: $ckpt" 2 }
    $choice = [ordered]@{
        tool = "tools/chains/entity_g3_dagger_r1_train.ps1"; prereg = "evaluations/PREREG_entity_net_tiling.md par.4i-h-4"
        regel = "Epoche mit kleinster policy_val_loss aus epoch_history des neuesten Manifests, ohne Brier-Schranke; Gleichstand: fruehere Epoche (wie g3-b20, PREREG_entity_g3_window.md par.15.6)"
        netz = $p.Name; rezeptklasse = $p.Class; manifest = $ch.Manifest; gewaehlte_epoche = $ch.Epoch; checkpoint = $ckpt
        checkpoint_sha256 = (Get-FileHash $ckpt -Algorithm SHA256).Hash.ToLower(); epochen = $ch.Table
    }
    $choice | ConvertTo-Json -Depth 6 | Set-Content $p.ChoiceOut -Encoding utf8
    $ckpts[$p.Name] = $ckpt
    Write-Host "      Wahl $($p.Name): Epoche $($ch.Epoch) (kleinste policy_val_loss) -> $ckpt"
}

# ---- (4) Rundenbloecke, Export, Paritaet ----
if (-not $NoBlocks) {
    foreach ($p in $plan) {
        $script:cur = $p.Name
        $bp = Get-G3BlockPlan -Name $p.Name -Ckpt $ckpts[$p.Name] -RecipePath $recipePath -RecipeClass $p.Class -TrainList $p.TrainList -ValList $valList `
            -Device $Device -Bound $Bound -Chip $chip
        Invoke-G3BlockStages $bp
        Copy-Item $p.SpecSrc $p.Spec
        Close-Step
    }
}

# ---- (5) K8a je fertigem Netz (ohne S4-Variablen in der Shell, wie die Ausgangsmessung) ----
if (-not $NoK8a -and -not $NoBlocks) {
    foreach ($k in $s4Env.Keys) { Remove-Item "Env:$k" -ErrorAction SilentlyContinue }
    foreach ($p in $plan) {
        $script:cur = $p.Name
        Set-Step "k8a"
        & python @(Get-K8aArgs $p)
        Assert-Ok "K8a $($p.Name)"
        if (-not (Test-Path $p.K8aOut)) { Fail "K8a ohne Artefakt: $($p.K8aOut)" }
    }
}
Close-Step
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
$art = [ordered]@{
    kette = "tools/chains/entity_g3_dagger_r1_train.ps1"; prereg = "evaluations/PREREG_entity_net_tiling.md par.4i-h-4"
    netze = @($plan | ForEach-Object { $_.Name })
    laufzeit = [ordered]@{ wanduhr_s = $wall; cpu_s = $null; threads = $null; s_je_partie = $null
                           hinweis = "enthaelt die Wartezeiten auf die Rueckmeldung und auf D3; cpu_s und threads je Schritt in den Manifesten (models/manifest_train_g3-b25sN_p_*, g3-b26sN_p_*), round_block_posttrain_* und k8a_dagger_r1_*; Kette misst nur die Wanduhr" }
    schritte_wanduhr_s = $script:stepTimes; geraet = $Device
    nebenlast_prozesse_beim_start = $sideLoad; gebremst = ($sideLoad.Count -gt 0)
}
$art | ConvertTo-Json -Depth 5 | Set-Content $runtimeOut -Encoding utf8
"fertig $(Get-Date -Format s) wanduhr_s $wall" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) DAgger Runde 1 fertig, Wanduhr $wall s (Laufzeiten: $runtimeOut, Manifeste, round_block_posttrain_*, k8a_dagger_r1_*)"
