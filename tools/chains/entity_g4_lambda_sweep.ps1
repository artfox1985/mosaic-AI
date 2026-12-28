# lambda-Sweep g4 auf der zweiten Maschine (evaluations/PREREG_entity_g4_lambda_sweep.md par.7, Zusatzpunkt b21 par.9): ruft je Zelle und Seed die
# Bestandsketten auf, hier steht nur die Reihenfolge. Anweisung: tools/chains/entity_g4_lambda_sweep_remote.md.
#   -Part fetch -Source \\HAUPTMASCHINE\mosaic-AI : fehlende Dateien nach Liste holen, ALLE per sha256 pruefen (liest nur die Quelle)
#   -Part train : acht Trainings (GPU) nacheinander, tools/chains/entity_g4_train.ps1
#   -Part arena : acht Arenen (CPU) gegen g4-b19, jede wartet auf ihr Training, tools/chains/entity_g4_cell_arena.ps1
# -Only b22 (g4-Plan par.12v, Bootstrap-Ziel im Hauptkopf): Anweisung tools/chains/entity_g4_b22_remote.md, eigene -FileTable.
# train und arena in zwei Terminals nebeneinander. Fertige Schritte werden uebersprungen; der erste Fehler haelt den Teil an.
# Laeuft unter Windows PowerShell 5.1 und PowerShell 7, im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools/chains/entity_g4_lambda_sweep.ps1 -Part train [-DryRun]
param(
    [Parameter(Mandatory = $true)][ValidateSet("fetch", "train", "arena")][string]$Part,
    [string]$Source = "", [int]$Threads = 14, [string]$FileTable = "data/g4_lambda_remote_transfer.sha256", [string]$Only = "", [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$shell = (Get-Process -Id $PID).Path

if ($Part -eq "fetch") {
    if (-not $Source) { Write-Host "FEHLER: -Source fehlt"; exit 2 }
    if (-not $DryRun) { Copy-Item (Join-Path $Source $FileTable) $FileTable -Force }
    $table = if ($DryRun) { Join-Path $Source $FileTable } else { $FileTable }
    $copied = 0; $same = 0; $bad = @(); $i = 0
    foreach ($line in [IO.File]::ReadAllLines((Resolve-Path $table).ProviderPath)) {
        if (-not $line.Trim()) { continue }
        $hash, $size, $path = $line -split '  ', 3
        $i++
        if ($i % 250 -eq 0) { Write-Host "$(Get-Date -Format s) $i Dateien, kopiert $copied, schon da $same, Abweichung $($bad.Count)" }
        $isNew = -not (Test-Path $path)
        if ($isNew) {
            $copied++
            if ($DryRun) { continue }
            New-Item -ItemType Directory -Force (Split-Path $path) | Out-Null
            Copy-Item (Join-Path $Source $path) $path
        } else { $same++ }
        # eine vorhandene Datei mit anderem Inhalt wird NICHT ueberschrieben, nur gemeldet
        if ((Get-Item $path).Length -ne [long]$size -or (Get-FileHash $path -Algorithm SHA256).Hash.ToLower() -ne $hash) { $bad += $path }
    }
    Write-Host "=== $i Dateien, kopiert $copied, schon da $same, Abweichung $($bad.Count)"
    foreach ($b in $bad) { Write-Host "ABWEICHUNG: $b" }
    if ($bad.Count -gt 0) { exit 1 }
    exit 0
}

# Reihenfolge = Rang: erst die beiden Achsen einzeln, dann zusammen, dann der gleichmaessige Punkt,
# zuletzt der Zusatzpunkt b21; je Zelle beide Seeds. -Only <Zelle> faehrt nur diese (b22: g4-Plan par.12v)
$cells = if ($Only) { @($Only) } else { @("b10", "b11", "b12", "b13", "b21") }
foreach ($cell in $cells) {
    foreach ($seed in @(1, 2)) {
        $trainStatus = "logs/g4_$($cell)_s$($seed)_train.status"
        $own = if ($Part -eq "train") { $trainStatus } else { "logs/g4_$($cell)_arena_s$seed.status" }
        if ((Test-Path $own) -and ((Get-Content $own -Raw) -like "fertig*")) { Write-Host "=== g4-$($cell)s$seed $Part schon fertig"; continue }
        $call = if ($Part -eq "train") { @("tools/chains/entity_g4_train.ps1", "-Cell", $cell, "-Seed", "$seed") }
                else { @("tools/chains/entity_g4_cell_arena.ps1", "-Cell", $cell, "-Seed", "$seed", "-Threads", "$Threads", "-WaitFor", $trainStatus) }
        if ($DryRun) { $call += "-DryRun" }
        Write-Host "=== $(Get-Date -Format s) $($call -join ' ')"
        & $shell -NoProfile -ExecutionPolicy Bypass -File @call
        if ($LASTEXITCODE -ne 0 -and -not $DryRun) { Write-Host "HALT: g4-$($cell)s$seed $Part endete mit Code $LASTEXITCODE (nicht reparieren, melden)"; exit $LASTEXITCODE }
    }
}
Write-Host "=== $(Get-Date -Format s) lambda-Sweep Teil $Part fertig"
