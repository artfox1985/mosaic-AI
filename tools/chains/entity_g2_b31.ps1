# g2-b31: Wert-Unterstichprobe auf Partie-Ebene (PREREG_entity_g2_window.md par.5b, Absatz "g2-b31").
# Rezept models/entity_g2_b31.recipe.json (wie g2-b25, einziger Unterschied margin_value_subsample_unit game).
# Beide Seeds nacheinander auf der GPU, 8 Epochen je Seed, Epochen-Checkpoints. Nur das Training; Auswertung und A1
# folgen getrennt. Laeuft daneben eine CPU-Arena, ist die Laufzeit im Manifest als GEBREMST zu lesen.
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:  & .\tools\chains\entity_g2_b31.ps1
param([int[]]$Seeds = @(1, 2))
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
function Assert-Ok($what) { if ($LASTEXITCODE -ne 0) { throw "$what fehlgeschlagen ($LASTEXITCODE)" } }
foreach ($s in $Seeds) {
    Write-Host "=== $(Get-Date -Format s) Training g2-b31s$($s)_p"
    python -X utf8 -u train.py --recipe models/entity_g2_b31.recipe.json --class base --name "g2-b31s$($s)_p" --seed $s
    Assert-Ok "Training g2-b31s$($s)_p"
}
Write-Host "=== $(Get-Date -Format s) Kette g2-b31 fertig"
