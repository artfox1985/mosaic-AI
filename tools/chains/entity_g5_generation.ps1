# g5-Erzeugung (evaluations/PREREG_entity_g5_plan.md par.2 und par.3; Rezept models/entity_g5_generation.recipe.json).
# Erzeuger g4-b20sN mit Momente-Export, Suchform des Champions. Je Seed: policy 18.000, dice 2.000, early4 5.000 Partien
# (early4 = Runde 1 und 2 mit vierfacher Suche). Die genannten Klassen laufen nacheinander; so laesst sich die Arbeit
# klassenweise auf zwei Maschinen verteilen. Jede Klasse darf nur auf EINER Maschine laufen (gleiche Seeds).
# START DER ERZEUGUNG NUR AUF AUSDRUECKLICHES WORT DES NUTZERS. Die Probe-Klassen (probe-s1-policy, probe-s1-dice,
# probe-s1-early4, je 50 Partien) schreiben nach data/probe_g5_chunk.
# Abbruch bei: MOSAIC_*-Variablen in der Shell, belegter Maschine, vorhandenen Dateien einer Klasse (nicht neu starten,
# sondern fortsetzen), fehlenden Eingaengen, weniger als 100 GB frei. Ohne Pipe, ohne Umleitung.
# Statusdatei logs/g5_generation_<Name>.status ("laeuft <Klasse> seit", "fertig", "FEHLER"); Laufzeit im Lauf-Manifest.
# Fortsetzen: -ResumeGames <Rest> -ResumeSeed <naechster freier Seed> gelten fuer die ERSTE genannte Klasse. Den Seed nennt
# python selfplay_seed_log.py <version> --data-dir <Ordner>; NICHT aus der Zahl fertiger Chunks rechnen (Retry verschiebt ihn).
# -Threads / -Chunk: Maschinenanpassung (docs/additional_machine.md Abschnitt 0a), 0 = Rezeptwert.
# -Gpu: Netzauswertung auf der Grafikkarte, nur Hauptmaschine (PREREG_gpu_selfplay_collector.md); ohne -Threads / -Chunk
# gelten dann 250 und 500. Vorher python tools/build_gpu_engine.py. Kein Training daneben.
#   powershell.exe -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g5_generation.ps1 -Classes "s1-policy,s1-dice" -Name main [-DryRun]
param(
    [Parameter(Mandatory = $true)][string]$Classes,
    [Parameter(Mandatory = $true)][ValidatePattern('^[a-z0-9_]+$')][string]$Name,
    [int]$ResumeGames = 0, [int]$ResumeSeed = 0, [int]$Threads = 0, [int]$Chunk = 0, [switch]$Gpu, [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$recipePath = "models/entity_g5_generation.recipe.json"
$status = "logs/g5_generation_$Name.status"
if ($Threads -lt 0 -or ($Chunk -ne 0 -and ($Chunk -lt 10 -or $Chunk % 10 -ne 0))) { Write-Host "ABBRUCH: -Threads >= 0, -Chunk 0 oder ein Vielfaches von 10"; exit 2 }
if ($Gpu) { if ($Threads -eq 0) { $Threads = 250 }; if ($Chunk -eq 0) { $Chunk = 500 } }
if (($ResumeGames -gt 0) -ne ($ResumeSeed -gt 0)) { Write-Host "ABBRUCH: -ResumeGames und -ResumeSeed nur zusammen"; exit 2 }
$recipe = Get-Content $recipePath -Raw -Encoding utf8 | ConvertFrom-Json
$order = @($Classes -split "," | ForEach-Object { $_.Trim() } | Where-Object { $_ })
$problems = @()
if ($order.Count -eq 0) { $problems += "keine Klasse genannt" }
if (@($order | Select-Object -Unique).Count -ne $order.Count) { $problems += "Klasse doppelt genannt" }
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { $problems += "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ')" }
$busy = @(Get-CimInstance Win32_Process | Where-Object { ($_.Name -match 'python' -and $_.CommandLine -match 'self_play|paired_|arena|probe|train\.py|unittest|export_onnx') -or $_.Name -match '^(cargo|maturin|rustc)' })
if ($busy.Count -gt 0) { $problems += "Maschine belegt (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" }
foreach ($k in $order) {
    $c = $recipe.classes.$k
    if (-not $c) { $problems += "Klasse $k fehlt im Rezept"; continue }
    foreach ($f in @($c.model, $c.spec)) { if (-not (Test-Path $f)) { $problems += "fehlt: $f" } }
    $dir = if ($c.env -and $c.env.MOSAIC_DATA_DIR) { $c.env.MOSAIC_DATA_DIR } else { "data" }
    if ($ResumeSeed -gt 0 -and $k -eq $order[0]) {
        $free = & python selfplay_seed_log.py $c.version --data-dir $dir
        if ($LASTEXITCODE -ne 0) { $problems += "Klasse ${k}: kein Seed-Protokoll in $dir, Fortsetzen nicht pruefbar" }
        elseif ([int]$free -ne $ResumeSeed) { $problems += "Klasse ${k}: -ResumeSeed $ResumeSeed, naechster freier Seed ist $free" }
        continue
    }
    $have = @(Get-ChildItem $dir -Filter "selfplay_$($c.version)_*.pkl" -ErrorAction SilentlyContinue)
    if ($have.Count -gt 0) { $problems += "Klasse $k hat schon $($have.Count) Dateien in $dir (fortsetzen statt neu starten)" }
}
$free = (Get-PSDrive (Get-Location).Drive.Name).Free / 1GB
if ($free -lt 100) { $problems += "nur $([math]::Round($free)) GB frei" }
if ($problems.Count -gt 0) {
    foreach ($p in $problems) { Write-Host ($(if ($DryRun) { "WARNUNG: " } else { "ABBRUCH: " }) + $p) }
    if (-not $DryRun) { exit 2 }
}
foreach ($k in $order) {
    $callArgs = @("-X", "utf8", "-u", "self_play.py", "--recipe", $recipePath, "--class", $k)
    if ($ResumeSeed -gt 0 -and $k -eq $order[0]) { $callArgs += @("--games", "$ResumeGames", "--seed", "$ResumeSeed") }
    if ($Threads -gt 0) { $callArgs += @("--threads", "$Threads") }
    if ($Chunk -gt 0) { $callArgs += @("--chunk", "$Chunk") }
    if ($Gpu) { $callArgs += "--gpu" }
    if ($DryRun) { Write-Host "[DryRun] python $($callArgs -join ' ')"; continue }
    "laeuft $k seit $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== $(Get-Date -Format s) Start $k ==="
    & python @callArgs
    if ($LASTEXITCODE -ne 0) { "FEHLER $k $LASTEXITCODE $(Get-Date -Format s)" | Set-Content $status; Write-Host "FEHLER: $k Code $LASTEXITCODE (nicht neu starten, fortsetzen)"; exit $LASTEXITCODE }
    Write-Host "=== $(Get-Date -Format s) Ende $k ==="
}
if (-not $DryRun) { "fertig $(Get-Date -Format s)" | Set-Content $status; Write-Host "=== g5-Erzeugung $Name fertig ===" }
