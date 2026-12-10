# g2-b86 Stufe 1 (PREREG_entity_g2_window.md par.5b, "g2-b86"): wie g2-b81sN_p, aber Lernrate 1,5e-05 konstant
# und 4 Epochen, Zwischenstaende je Viertel-Epoche. Laeuft NACH g2-b81: die Kette wartet, bis kein Training von
# g2-b81 mehr laeuft. Fehlt dann ein Epochenstand von g2-b81 (Lauf vom Harness beendet), wird dieser Seed zuerst
# nachgeholt: mit --resume, wenn ein Zwischenstand liegt, sonst von vorn.
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   & .\tools\chains\entity_g2_b86_stage1.ps1
# -DryRun druckt nur die Befehle.
param([switch]$DryRun)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$recipe = "models/entity_g2_b25.recipe.json"
$snaps = "0.25,0.5,0.75"

function Get-TrainCount([string]$pattern) {
    return @(Get-CimInstance Win32_Process -Filter "Name = 'python.exe'" |
        Where-Object { $_.CommandLine -match "train\.py" -and $_.CommandLine -match $pattern }).Count
}
function Invoke-Train([string[]]$trainArgs) {
    $all = @("-X", "utf8", "-u", "train.py") + $trainArgs
    Write-Host "=== $(Get-Date -Format s) python $($all -join ' ')"
    if ($DryRun) { return }
    & python @all
    if ($LASTEXITCODE -ne 0) { throw "Training fehlgeschlagen ($LASTEXITCODE); Kette haelt an (nicht reparieren, melden)" }
}

# ---- (1) auf g2-b81 warten ----
if (-not $DryRun) {
    # Doppelt pruefen: zwischen Seed 1 und Seed 2 der laufenden Kette liegt ein kurzer Moment ohne Prozess.
    $idle = 0
    while ($idle -lt 2) {
        if ((Get-TrainCount "g2-b81s") -gt 0) {
            $idle = 0
            Write-Host "$(Get-Date -Format s) warte auf das Ende von g2-b81"
        } else { $idle += 1 }
        Start-Sleep 120
    }
}
# ---- (2) g2-b81 vervollstaendigen, falls ein Seed nicht bis Epoche 3 kam ----
foreach ($seed in 1, 2) {
    $name = "g2-b81s$($seed)_p"
    if (Test-Path "models/alphazero_$($name)_ep3.pth") { continue }
    $a = @("--recipe", $recipe, "--class", "base", "--name", $name, "--seed", "$seed",
           "--epochs", "3", "--epoch-snapshots", $snaps)
    if (Test-Path "models/alphazero_$($name)_resume.pth") { $a += "--resume" }
    elseif (@(Get-ChildItem "models/alphazero_$($name)_e*.pth" -ErrorAction SilentlyContinue).Count -gt 0) {
        throw "${name}: Zwischenstaende ohne Resume-Stand; nicht ueberschreiben, melden"
    }
    Invoke-Train $a
}
# ---- (3) g2-b86 ----
foreach ($seed in 1, 2) {
    $name = "g2-b86s$($seed)_p"
    if (Test-Path "models/alphazero_$($name)_ep4.pth") { Write-Host "$name liegt schon bis Epoche 4"; continue }
    $a = @("--recipe", $recipe, "--class", "base", "--name", $name, "--seed", "$seed",
           "--epochs", "4", "--lr", "1.5e-05", "--lr-schedule", "none", "--epoch-snapshots", $snaps)
    if (Test-Path "models/alphazero_$($name)_resume.pth") { $a += "--resume" }
    Invoke-Train $a
}
Write-Host "=== $(Get-Date -Format s) g2-b86 Stufe 1 fertig"
