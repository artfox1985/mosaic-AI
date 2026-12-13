# g3-b13: Netz-Tiling S1 auf einem g3-Netz (PREREG_entity_net_tiling.md par.4i-f, Bauform par.4i-b/par.4i-e, Vorbild
# die geloeschte Kette tools/chains/entity_g2_b16.ps1, gelesen mit `git show e7cf9949:tools/chains/entity_g2_b16.ps1`).
# g3-b13sN = g3-b01sN (Warmstart, E7 in PREREG_entity_g3_experiment_plan.md par.10.7), NUR die 36 Zell-Zeilen
# (Policy-IDs 415-450, Gewicht und Bias der letzten Policy-Schicht) lernen, alles andere bitgleich. Der Policy-Kopf
# von g3-b01 ist schon 451 breit, die Zell-Zeilen sind exakt Null (das Werkzeug prueft das). KEINE Blockkette: die
# Rundenbloecke von g3-b01sN werden mitgenommen und von der Einfrier-Pruefung als unveraendert belegt.
# Schritte je Seed:
#   (0) Vorbedingungen (bricht ab, wenn eine Zieldatei schon liegt; die g3-b01-Spec muss tiling_value_select 1 tragen)
#   (1) Werkzeug tools/probes/tiling_cell_rows_train.py: baut (nur beim ersten Seed) den Monolithen der Trainingsliste
#       MIT MOSAIC_TILING_CELL_POLICY=1 (Datei-Bloecke plus Zusammenfuegen ueber tools/build_cache_incremental.py;
#       das Werkzeug setzt den Knopf selbst und holt die uebrige Umgebung aus dem Basis-Manifest von g3-b01sN_p),
#       trainiert die Zell-Zeilen (2 Epochen, Hold-out 10 Prozent der Dateien), waehlt die Epoche mit dem hoechsten
#       Offline-Treffer gegen S0, Einfrier-Pruefung vor dem Speichern -> models/alphazero_g3-b13sN.pth
#   (2) Export export_onnx.py --margin-leaf-mode eu, (3) native Paritaet
#   (4) Spec models/g3-b13sN.spec.json = Spec g3-b01sN plus "tiling_policy": 1 (Zahl)
# Danach (NICHT Teil der Kette, Messung, laeuft exklusiv): Gleichheits-Pruefung g3-b01 gegen g3-b13 unter S0, die
# Befehle druckt die Kette am Ende.
# Ende-Signal: logs/g3_b13_tiling.status ("laeuft <Schritt> seit <Zeit>", "fertig <Zeit> ..." oder "FEHLER <Schritt> <Code>").
# Laufzeit: je Seed im Artefakt des Werkzeugs (`laufzeit`-Block) und zusaetzlich in evaluations/artifacts/g3_b13_tiling_chain.json.
# Start im Terminal-Tab aus dem Projektordner, ohne Pipe und ohne Umleitung, NUR auf Wort des Nutzers:
#   pwsh -NoProfile -File tools/chains/entity_g3_b13_tiling.ps1
# -DryRun prueft die Vorbedingungen (meldet Fehlendes als Warnung) und druckt nur die Befehle.
param(
    [ValidateSet(1, 2)][int[]]$Seeds = @(1, 2),
    [ValidateSet("cuda", "cpu")][string]$Device = "cuda",
    [ValidateRange(1, 20)][int]$Epochs = 2,
    [string]$Cell = "b01",
    [int]$BuildWorkers = 0,
    [switch]$NoBuildCache,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$t0 = Get-Date
$status = "logs/g3_b13_tiling.status"
$chainOut = "evaluations/artifacts/g3_b13_tiling_chain.json"
$script:step = "start"
function Set-Step([string]$s) { $script:step = $s; "laeuft $s seit $(Get-Date -Format s)" | Set-Content $status; Write-Host "=== $(Get-Date -Format s) $s" }
function Fail([string]$why, [int]$code = 1) {
    "FEHLER $($script:step) $code $(Get-Date -Format s)" | Set-Content $status
    Write-Host "FEHLER im Schritt $($script:step): $why"
    exit $code
}
function Assert-Ok([string]$what) { if ($LASTEXITCODE -ne 0) { Fail "$what fehlgeschlagen ($LASTEXITCODE); Kette haelt an (nicht reparieren, melden)" $LASTEXITCODE } }
function Format-Cmd([string[]]$pyArgs) { return "python " + ($pyArgs -join " ") }

# ---- (0) Vorbedingungen ----
$recipePath = "models/entity_g3_train.recipe.json"   # nur als Abgleich gegen das Basis-Manifest (Klasse der Basis g3-b01)
$trainList = "data/window_entity_g3_26k_train.txt"
$problems = @()
foreach ($f in @($recipePath, $trainList)) { if (-not (Test-Path $f)) { $problems += "fehlt: $f" } }
$cmds = [ordered]@{}
foreach ($Seed in $Seeds) {
    $base = "g3-b01s$Seed"
    $version = "g3-b13s$Seed"
    $ckpt = "models/alphazero_$base.pth"
    $specSrc = "models/$base.spec.json"
    $target = "models/alphazero_$version.pth"
    $out = "evaluations/artifacts/tiling_cell_rows_$version.json"
    $onnx = "models/alphazero_$($version)_leafeu.onnx"
    $parity = "evaluations/artifacts/entity_native_margin_parity_$version.json"
    $spec = "models/$version.spec.json"
    foreach ($f in @($ckpt, $specSrc)) { if (-not (Test-Path $f)) { $problems += "fehlt: $f" } }
    if (@(Get-ChildItem "models" -Filter "manifest_train_$($base)_p_*.json" -ErrorAction SilentlyContinue).Count -eq 0) {
        $problems += "fehlt: models/manifest_train_$($base)_p_*.json (Basis-Manifest, das Werkzeug findet es ueber den Checkpoint)"
    }
    foreach ($f in @($target, $out, $onnx, $parity, $spec)) {
        if (Test-Path $f) { $problems += "liegt schon: $f (nicht ueberschreiben, melden)" }
    }
    if (Test-Path $specSrc) {
        $specText = Get-Content $specSrc -Raw -Encoding utf8
        if ($specText -notmatch '"tiling_value_select"\s*:\s*1\s*[,}\r\n]') {
            $problems += "$($specSrc): traegt kein `"tiling_value_select`": 1 (S0-Seite); S1 setzt auf S0 auf"
        }
        if ($specText -match '"tiling_policy"') { $problems += "$($specSrc): traegt schon `"tiling_policy`"; die g3-b01-Spec ist die S0-Seite" }
    }
    # Das Werkzeug liest den Basis-Checkpoint, baut den Monolithen MIT Knopf (beim ersten Seed) und trainiert die Zeilen.
    $trainArgs = @("-X", "utf8", "-u", "tools/probes/tiling_cell_rows_train.py", "--checkpoint", $ckpt,
                   "--recipe", $recipePath, "--recipe-class", $Cell,
                   "--train-list", $trainList, "--seed", "$Seed", "--epochs", "$Epochs",
                   "--out", $out, "--save-checkpoint", $target, "--save-version", $version, "--device", $Device)
    if (-not $NoBuildCache) { $trainArgs += @("--build-cache") }
    if ($BuildWorkers -gt 0) { $trainArgs += @("--build-workers", "$BuildWorkers") }
    $exportArgs = @("-X", "utf8", "export_onnx.py", "--version", $version, "--margin-leaf-mode", "eu")
    $parityArgs = @("-X", "utf8", "-u", "tools/probes/entity_native_margin_parity.py", "--checkpoints", $target, "--out", $parity)
    $cmds["s$Seed"] = @{ version = $version; base = $base; target = $target; out = $out; parity = $parity; spec = $spec
                      specSrc = $specSrc; train = $trainArgs; export = $exportArgs; parityArgs = $parityArgs }
}
# MOSAIC_*-Variablen in der Shell veraendern Cache-Schluessel; das Werkzeug bricht bei einem Konflikt mit dem Manifest ab
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { $problems += "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" }
# Belegt-Pruefung: nur Python-Prozesse zaehlen; nur GPU-Laeufe sperren
$busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'train\.py|round_block_probe|export_onnx|checkpoint_val_eval|tiling_cell_rows_train' })
if ($busy.Count -gt 0) { $problems += "GPU belegt (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" }
# Platz: Datei-Bloecke mit Knopf plus Monolith, gemessene Groessenordnung des g3-26k-Monolithen 0,86 GB (data/.cache_g3_26k_chip0.h5)
$free = (Get-PSDrive -Name ((Get-Location).Path.Substring(0, 1))).Free
if ($free -lt 10GB) { $problems += "weniger als 10 GB frei ($([math]::Round($free / 1GB, 1)) GB)" }
if ($problems.Count -gt 0) {
    foreach ($p in $problems) { Write-Host ($(if ($DryRun) { "WARNUNG: " } else { "ABBRUCH: " }) + $p) }
    if (-not $DryRun) { Fail ($problems -join "; ") 2 }
}

Write-Host "=== $(Get-Date -Format s) g3-b13 (Seeds $($Seeds -join ', '), Basis g3-b01, Zell-Zeilen 415-450, $Epochs Epochen, $Device)"
if ($DryRun) {
    Write-Host "[DryRun] Remove-Item Env:MOSAIC_ENTITY_NATIVE"
    foreach ($Seed in $Seeds) {
        $c = $cmds["s$Seed"]
        Write-Host "[DryRun] --- Seed $Seed ($($c.base) -> $($c.version))"
        Write-Host "[DryRun] $(Format-Cmd $c.train)"
        Write-Host "[DryRun] Einfrier-Pruefung lesen: $($c.out) freeze_check.ok"
        Write-Host "[DryRun] $(Format-Cmd $c.export)"
        Write-Host "[DryRun] $(Format-Cmd $c.parityArgs)"
        Write-Host "[DryRun] Spec $($c.spec) = $($c.specSrc) plus `"tiling_policy`": 1"
    }
    Write-Host "[DryRun] Danach (Messung, exklusiv, nicht Teil der Kette): Gleichheit g3-b01 gegen g3-b13 unter S0, je Seed:"
    foreach ($Seed in $Seeds) {
        Write-Host "[DryRun]   python -X utf8 -u tools/probes/value_tower_move_divergence.py --model-a models/alphazero_g3-b01s$($Seed)_leafeu.onnx --model-b models/alphazero_g3-b13s$($Seed)_leafeu.onnx --spec models/g3-b01s$Seed.spec.json --threads $([Environment]::ProcessorCount) --out evaluations/artifacts/value_move_divergence_g3b01_g3b13_s0_s$Seed.json"
    }
    exit 0
}

New-Item -ItemType Directory -Force logs | Out-Null
Remove-Item Env:MOSAIC_ENTITY_NATIVE -ErrorAction SilentlyContinue
$perSeed = [ordered]@{}
foreach ($Seed in $Seeds) {
    $c = $cmds["s$Seed"]
    $ts = Get-Date
    # ---- (1) Training der Zell-Zeilen (mit Cache-Bau, falls der Monolith mit Knopf fehlt) ----
    Set-Step "zellzeilen_s$Seed"
    & python @($c.train)
    Assert-Ok "Training $($c.version)"
    if (-not (Test-Path $c.target)) { Fail "Training ohne Checkpoint: $($c.target) fehlt" }
    $art = Get-Content $c.out -Raw -Encoding utf8 | ConvertFrom-Json
    if (-not $art.freeze_check.ok) { Fail "$($c.out): Einfrier-Pruefung nicht bestanden; melden" }
    if (-not $art.round_blocks_loaded) { Fail "$($c.out): Rundenbloecke nicht mitgeladen; melden" }
    Write-Host ("   Offline-Treffer gegen S0 (Hold-out, Epoche {0}): {1:N4} +- {2:N4}, n {3}; Bezug g2-b16: 0,817 / 0,819" -f `
        $art.best_epoch, $art.result_best_epoch.total.rate, $art.result_best_epoch.total.se, $art.result_best_epoch.total.n)
    # ---- (2) Export, (3) Paritaet ----
    Set-Step "export_s$Seed"
    & python @($c.export)
    Assert-Ok "Export $($c.version)"
    Set-Step "paritaet_s$Seed"
    & python @($c.parityArgs)
    Assert-Ok "Paritaet $($c.version)"
    $par = Get-Content $c.parity -Raw -Encoding utf8 | ConvertFrom-Json
    if (-not $par.bestanden) { Fail "$($c.parity): Paritaet nicht bestanden; keine Arena, melden" }
    # ---- (4) Spec: g3-b01-Spec plus tiling_policy 1 (Text-Einfuegung, die uebrigen Bytes bleiben) ----
    Set-Step "spec_s$Seed"
    $specText = Get-Content $c.specSrc -Raw -Encoding utf8
    $body = $specText.TrimEnd()
    if (-not $body.EndsWith("}")) { Fail "$($c.specSrc): endet nicht auf }" }
    $newText = $body.Substring(0, $body.Length - 1).TrimEnd() + ",`n  `"tiling_policy`": 1`n}`n"
    $check = $newText | ConvertFrom-Json
    if ($check.tiling_policy -ne 1 -or $check.tiling_value_select -ne 1) { Fail "Spec-Pruefung nach dem Einfuegen fehlgeschlagen" }
    [System.IO.File]::WriteAllText((Join-Path (Get-Location) $c.spec), $newText, (New-Object System.Text.UTF8Encoding($false)))
    $perSeed["s$Seed"] = [ordered]@{ version = $c.version; wanduhr_s = [math]::Round(((Get-Date) - $ts).TotalSeconds, 1)
                                     tool_laufzeit = $art.laufzeit; cache_gebaut = $art.train_cache.built; cache_seconds = $art.train_cache.seconds }
}
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
$chainJson = [ordered]@{
    kette = "tools/chains/entity_g3_b13_tiling.ps1"; prereg = "PREREG_entity_net_tiling.md par.4i-f"; seeds = $Seeds; epochs = $Epochs
    device = $Device
    laufzeit = [ordered]@{ wanduhr_s = $wall; cpu_s = $null; threads = $null; s_je_partie = $null
                           hinweis = "cpu_s und threads je Seed im laufzeit-Block des Werkzeug-Artefakts (je_seed.<sN>.tool_laufzeit); die Kette spielt keine Partien" }
    je_seed = $perSeed
}
[System.IO.File]::WriteAllText((Join-Path (Get-Location) $chainOut), ($chainJson | ConvertTo-Json -Depth 8), (New-Object System.Text.UTF8Encoding($false)))
"fertig $(Get-Date -Format s) wanduhr_s $wall" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) g3-b13 fertig, Wanduhr $wall s (Laufzeiten: $chainOut und die Artefakte tiling_cell_rows_g3-b13sN.json)"
Write-Host "Danach, exklusiv (Messung): Gleichheit g3-b01 gegen g3-b13 unter S0, je Seed:"
foreach ($Seed in $Seeds) {
    Write-Host "  python -X utf8 -u tools/probes/value_tower_move_divergence.py --model-a models/alphazero_g3-b01s$($Seed)_leafeu.onnx --model-b models/alphazero_g3-b13s$($Seed)_leafeu.onnx --spec models/g3-b01s$Seed.spec.json --threads $([Environment]::ProcessorCount) --out evaluations/artifacts/value_move_divergence_g3b01_g3b13_s0_s$Seed.json"
}
