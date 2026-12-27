# Kaltstart-Zellen g4-b05 (4 Schichten) und g4-b04 (2 Schichten) nacheinander, evaluations/PREREG_entity_g4_experiment_plan.md par.12t.
# Status logs/entity_g4_cold_start.status; Einzelstatus schreibt entity_g4_train.ps1. Start im Terminal-Tab, ohne Pipe und Umleitung:
#   pwsh -NoProfile -File tools/chains/entity_g4_cold_start.ps1 [-DryRun]
param([switch]$DryRun)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$status = "logs/entity_g4_cold_start.status"
$t0 = Get-Date
foreach ($run in @(@("b05", 1), @("b04", 1), @("b05", 2), @("b04", 2))) {
    $label = "g4-$($run[0])s$($run[1])"
    if (Test-Path "models/$label.spec.json") { Write-Host "=== $label liegt schon"; continue }
    $call = @("tools/chains/entity_g4_train.ps1", "-Cell", $run[0], "-Seed", "$($run[1])")
    if ($DryRun) { $call += "-DryRun" } else { "laeuft $label seit $(Get-Date -Format s)" | Set-Content $status }
    & pwsh -NoProfile -File @call
    if ($LASTEXITCODE -ne 0) { if (-not $DryRun) { "FEHLER $(Get-Date -Format s) $label Code $LASTEXITCODE" | Set-Content $status }; exit 1 }
}
if (-not $DryRun) { "fertig $(Get-Date -Format s) wanduhr_s $([int]((Get-Date) - $t0).TotalSeconds)" | Set-Content $status }
