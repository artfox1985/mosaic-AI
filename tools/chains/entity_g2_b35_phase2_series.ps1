# Reihe der Phase-2-Laeufe auf der eingefrorenen Basis von g2-b35 (PREREG_entity_shared_base_towers.md par.5, par.5b):
# je Arm und Seed erst train2, dann eval2, strikt nacheinander, ueber tools/chains/entity_g2_b35.ps1. Die Basis-Epoche
# ist Pflicht (Wahl des Koordinators, in der Prereg eingetragen) und gilt fuer alle Arme der Reihe, weil sie alle auf
# g2-b35sN_p1 aufsetzen. Ein Schritt, dessen Ergebnis schon liegt, wird UEBERSPRUNGEN (End-Checkpoint bzw. Artefakt),
# damit die Reihe nach einem Abbruch an derselben Stelle weiterlaeuft; ein Fehler haelt die Reihe an.
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   & .\tools\chains\entity_g2_b35_phase2_series.ps1 -BaseEpoch 8
#   & .\tools\chains\entity_g2_b35_phase2_series.ps1 -BaseEpoch 8 -Arms b36,b37
# Ziel-Arme g2-b47 (weiches Form-Ziel, par.5d): wie g2-b38 mit Wert-Fusion 128 kalt (Rezeptklassen phase2_b47a ..
# phase2_b47d), Version g2-b47asN .. g2-b47dsN:
#   & .\tools\chains\entity_g2_b35_phase2_series.ps1 -BaseEpoch 8 -Arms b47a,b47b,b47c,b47d
param(
    [Parameter(Mandatory = $true)][int]$BaseEpoch,
    [ValidateSet("b35", "b36", "b37", "b38", "b11", "b48a", "b48b", "b47a", "b47b", "b47c", "b47d")][string[]]$Arms = @("b35", "b36", "b37", "b38"),
    [ValidateSet(1, 2)][int[]]$Seeds = @(1, 2)
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$chain = Join-Path $PSScriptRoot "entity_g2_b35.ps1"
$t0 = Get-Date
foreach ($arm in $Arms) {
    foreach ($seed in $Seeds) {
        if ($arm -eq "b35") { $version = "g2-b35s$($seed)_p2row" } else { $version = "g2-$($arm)s$($seed)" }
        if (Test-Path "models/alphazero_$version.pth") {
            Write-Host "=== $(Get-Date -Format s) Reihe: $version train2 liegt vor, uebersprungen"
        } else {
            & $chain -Seed $seed -Step train2 -BaseEpoch $BaseEpoch -Mask row -Arm $arm
        }
        if (Test-Path "evaluations/artifacts/towers_val_eval_$version.json") {
            Write-Host "=== $(Get-Date -Format s) Reihe: $version eval2 liegt vor, uebersprungen"
        } else {
            & $chain -Seed $seed -Step eval2 -Mask row -Arm $arm
        }
        Write-Host ("=== {0} Reihe: {1} fertig, {2:N0} s seit Start der Reihe" -f (Get-Date -Format s), $version, ((Get-Date) - $t0).TotalSeconds)
    }
}
Write-Host ("=== {0} Reihe fertig, {1:N0} s" -f (Get-Date -Format s), ((Get-Date) - $t0).TotalSeconds)
