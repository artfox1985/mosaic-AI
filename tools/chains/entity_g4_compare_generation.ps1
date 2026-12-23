# Vergleichskorpus OHNE ST bei gleicher Rechenzeit (evaluations/PREREG_entity_generation_cost.md par.14; Nutzer
# 2026-12-23: S behalten, nur ST weglassen). Erzeuger g3-b31s1, Rezept models/entity_g4_compare_generation.recipe.json,
# Klassen compare-s1-policy / -dice / -excursion nacheinander, Ausgabe data/compare_g4_nost (ausserhalb des Fenster-Globs).
# Abbruch bei: MOSAIC_*-Variablen in der Shell, belegter Maschine, vorhandenen Dateien einer Klasse (nicht neu starten,
# Rest ueber Chunk-Seed fortsetzen), fehlenden Eingaengen, weniger als 100 GB frei. Ohne Pipe, ohne Umleitung.
# Statusdatei logs/g4_compare_generation.status ("laeuft <Klasse> seit", "fertig", "FEHLER").
# -Threads / -Chunk: Maschinenanpassung (docs/additional_machine.md Abschnitt 0a), 0 = Rezeptwert.
# Fortsetzen: -ResumeClass <policy|dice|excursion> -ResumeGames <Rest> -ResumeSeed <Basis + fertige Chunks>.
#   pwsh -NoProfile -File tools/chains/entity_g4_compare_generation.ps1 [-Threads 16] [-DryRun]
param(
    [ValidateSet("", "policy", "dice", "excursion")][string]$ResumeClass = "",
    [int]$ResumeGames = 0, [int]$ResumeSeed = 0, [int]$Threads = 0, [int]$Chunk = 0, [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$recipe = "models/entity_g4_compare_generation.recipe.json"
$outDir = "data/compare_g4_nost"
$status = "logs/g4_compare_generation.status"
$order = @("policy", "dice", "excursion")
$versions = @{ policy = "g3-b31s1-policy-nost"; dice = "g3-b31s1-dice-v2-r1-nost"; excursion = "g3-b31s1-excursion-nost" }
if ($Threads -lt 0 -or ($Chunk -ne 0 -and ($Chunk -lt 10 -or $Chunk % 10 -ne 0))) { Write-Host "ABBRUCH: -Threads >= 0, -Chunk 0 oder ein Vielfaches von 10"; exit 2 }
if ($ResumeClass) {
    if ($ResumeGames -le 0 -or $ResumeSeed -le 0) { Write-Host "ABBRUCH: -ResumeClass braucht -ResumeGames und -ResumeSeed"; exit 2 }
    $order = $order[([array]::IndexOf($order, $ResumeClass))..2]
}
$problems = @()
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { $problems += "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ')" }
$busy = @(Get-CimInstance Win32_Process | Where-Object { ($_.Name -match 'python' -and $_.CommandLine -match 'self_play|paired_|arena|probe|train\.py|unittest|export_onnx') -or $_.Name -match '^(cargo|maturin|rustc)' })
if ($busy.Count -gt 0) { $problems += "Maschine belegt (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" }
foreach ($f in @($recipe, "models/alphazero_g3-b31s1_moments_leafeu.onnx", "models/g3-b31s1.spec.json", "models/g3-b31s1_s.spec.json")) {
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
    $cls = "compare-s1-$k"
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
