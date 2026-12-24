# Policy-Klasse mit umgebautem Weg C fuer g4-b18, g4-b06 und g4-b07 (evaluations/PREREG_entity_g4_experiment_plan.md
# par.12e; Bauform PREREG_deviation_diversity_rebuild.md). Rezept models/entity_g4_redraw_generation.recipe.json: wie Klasse
# compare-s1-policy des Vergleichskorpus, Unterschiede: MOSAIC_DEVIATE_MIN_LEGAL 3 und eigene Seeds ab 20420000. Ausgabe data/compare_g4_nost_redraw.
# Start erst nach bestandener Abnahme des Umbaus; ein Wheel ohne den Knopf bricht an `expect_engine_config` vor der ersten Partie ab.
# Statusdatei logs/g4_redraw_generation.status. Ohne Pipe, ohne Umleitung.
# Fortsetzen: -ResumeGames <Rest> -ResumeSeed <20420000 + fertige Chunks>.
#   pwsh -NoProfile -File tools/chains/entity_g4_redraw_generation.ps1 [-Threads 16] [-DryRun]
param([int]$ResumeGames = 0, [int]$ResumeSeed = 0, [int]$Threads = 0, [int]$Chunk = 0, [switch]$DryRun)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$recipe = "models/entity_g4_redraw_generation.recipe.json"
$outDir = "data/compare_g4_nost_redraw"
$status = "logs/g4_redraw_generation.status"
$order = @("policy")
$ResumeClass = if ($ResumeGames -gt 0 -or $ResumeSeed -gt 0) { "policy" } else { "" }
$versions = @{ policy = "g3-b31s1-policy-nost-redraw" }
if ($Threads -lt 0 -or ($Chunk -ne 0 -and ($Chunk -lt 10 -or $Chunk % 10 -ne 0))) { Write-Host "ABBRUCH: -Threads >= 0, -Chunk 0 oder ein Vielfaches von 10"; exit 2 }
if ($ResumeClass) {
    if ($ResumeGames -le 0 -or $ResumeSeed -le 0) { Write-Host "ABBRUCH: -ResumeGames und -ResumeSeed nur zusammen"; exit 2 }
}
$problems = @()
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { $problems += "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ')" }
$busy = @(Get-CimInstance Win32_Process | Where-Object { ($_.Name -match 'python' -and $_.CommandLine -match 'self_play|paired_|arena|probe|train\.py|unittest|export_onnx') -or $_.Name -match '^(cargo|maturin|rustc)' })
if ($busy.Count -gt 0) { $problems += "Maschine belegt (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" }
foreach ($f in @($recipe, "models/alphazero_g3-b31s1_moments_leafeu.onnx", "models/g3-b31s1_s.spec.json")) {
    if (-not (Test-Path $f)) { $problems += "fehlt: $f" }
}
foreach ($k in $order) {
    if ($k -eq $ResumeClass) { continue }
    $have = @(Get-ChildItem $outDir -Filter "selfplay_$($versions[$k])_*.pkl" -ErrorAction SilentlyContinue)
    if ($have.Count -gt 0) { $problems += "Klasse $k hat schon $($have.Count) Dateien in $outDir (fortsetzen statt neu starten)" }
}
$free = (Get-PSDrive (Get-Location).Drive.Name).Free / 1GB
if ($free -lt 100) { $problems += "nur $([math]::Round($free)) GB frei" }
if ($problems.Count -gt 0) {
    foreach ($p in $problems) { Write-Host ($(if ($DryRun) { "WARNUNG: " } else { "ABBRUCH: " }) + $p) }
    if (-not $DryRun) { exit 2 }
}
foreach ($k in $order) {
    $cls = "redraw-s1-$k"
    $callArgs = @("-X", "utf8", "-u", "self_play.py", "--recipe", $recipe, "--class", $cls)
    if ($k -eq $ResumeClass) { $callArgs += @("--games", "$ResumeGames", "--seed", "$ResumeSeed") }
    if ($Threads -gt 0) { $callArgs += @("--threads", "$Threads") }
    if ($Chunk -gt 0) { $callArgs += @("--chunk", "$Chunk") }
    if ($DryRun) { Write-Host "[DryRun] python $($callArgs -join ' ')"; continue }
    "laeuft $cls seit $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== $(Get-Date -Format s) Start $cls ==="
    & python @callArgs
    if ($LASTEXITCODE -ne 0) { "FEHLER $cls $LASTEXITCODE $(Get-Date -Format s)" | Set-Content $status; Write-Host "FEHLER: $cls Code $LASTEXITCODE (nicht neu starten, fortsetzen)"; exit $LASTEXITCODE }
    Write-Host "=== $(Get-Date -Format s) Ende $cls ==="
}
if (-not $DryRun) { "fertig $(Get-Date -Format s)" | Set-Content $status }
