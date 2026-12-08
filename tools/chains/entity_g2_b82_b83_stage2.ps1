# g2-b82 / g2-b83 Stufe 2 (PREREG_entity_g2_window.md par.5b): vom gewaehlten Stand von g2-b81sN_p weiter bis zum
# Ende von Epoche 8 im selben Cosine-Plan (T_max 12, Beginn bei Epoche K), Lehrer = der gewaehlte Stand selbst
# (Quelle same, Ausgang main), Verlust ueber die GANZE Lehrer-Verteilung (--margin-form-teacher-scope full).
# g2-b82sN: mu 0,0; g2-b83sN: mu 0,5. Rezept und Klasse wie g2-b81 (entity_g2_b25, base, ohne Traeger-Maske).
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   & .\tools\chains\entity_g2_b82_b83_stage2.ps1 -Seed 1 -StartEpoch 2
# -DryRun druckt nur die Befehle.
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [Parameter(Mandatory = $true)][ValidateRange(1, 7)][int]$StartEpoch,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$start = "g2-b81s$($Seed)_p_ep$StartEpoch"   # Versionsname: --load und --margin-form-teacher lesen models/alphazero_<v>.pth
if (-not (Test-Path "models/alphazero_$start.pth")) { throw "fehlt: models/alphazero_$start.pth" }
$epochs = 8 - $StartEpoch
foreach ($arm in @(@{ Name = "g2-b82s$($Seed)_p"; Mu = "0.0" }, @{ Name = "g2-b83s$($Seed)_p"; Mu = "0.5" })) {
    $name = $arm.Name
    if (@(Get-ChildItem "models/alphazero_$($name)*.pth" -ErrorAction SilentlyContinue).Count -gt 0) {
        throw "${name}: es liegen schon Staende; nicht ueberschreiben, melden"
    }
    $a = @("-X", "utf8", "-u", "train.py", "--recipe", "models/entity_g2_b25.recipe.json", "--class", "base",
           "--name", $name, "--seed", "$Seed", "--load", $start,
           "--epochs", "$epochs", "--lr-schedule", "cosine", "--lr-t-max", "12",
           "--lr-schedule-start-epoch", "$StartEpoch",
           "--margin-form-teacher", $start, "--margin-form-teacher-mu", $arm.Mu,
           "--margin-form-teacher-source", "same", "--margin-form-teacher-output", "main",
           "--margin-form-teacher-scope", "full")
    Write-Host "=== $(Get-Date -Format s) python $($a -join ' ')"
    if ($DryRun) { continue }
    & python @a
    if ($LASTEXITCODE -ne 0) { throw "$name fehlgeschlagen ($LASTEXITCODE); Kette haelt an (nicht reparieren, melden)" }
}
Write-Host "=== $(Get-Date -Format s) Stufe 2 Seed $Seed fertig"
