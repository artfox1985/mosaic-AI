# Nach der Bruecken-Kante (tools/chains/bridge_tessa_wega.ps1) beide Seeds g3-b30 gegen Tessa auf dem Weg-A-Wheel
# (Nutzer 2026-12-19: "beide seeds. ist ja eine kante"; PREREG_entity_net_tiling.md par.4i-h-11), nacheinander:
# tools/chains/entity_g3_b06_tessa_arena.ps1 -Candidate b30 -Seed 1 (t106), dann -Seed 2 (t107).
# Wartet auf "fertig" in logs/bridge_tessa_wega.status, Deckel 6 h; bei FEHLER der Bruecke oder Deckel: Abbruch.
# Status: logs/b30_tessa_wega_after_bridge.status. Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   pwsh -NoProfile -File tools/chains/b30_tessa_wega_after_bridge.ps1 [-Seeds 1]
# -Seeds 1: nur t106 hier, t107 auf der Zweitmaschine (tools/chains/entity_g3_b30_tessa_remote.md).
param([ValidateSet(1, 2)][int[]]$Seeds = @(1, 2))
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$status = "logs/b30_tessa_wega_after_bridge.status"
$bridge = "logs/bridge_tessa_wega.status"
$deadline = (Get-Date).AddHours(6)
"wartet $(Get-Date -Format s) auf $bridge" | Set-Content $status
while ($true) {
    $s = if (Test-Path $bridge) { (Get-Content $bridge -Raw).Trim() } else { "" }
    if ($s -like "fertig*") { break }
    if ($s -like "FEHLER*") { "FEHLER 2 $(Get-Date -Format s) Bruecke: $s" | Set-Content $status; exit 2 }
    if ((Get-Date) -gt $deadline) { "FEHLER 3 $(Get-Date -Format s) Deckel 6 h, Bruecke nicht fertig" | Set-Content $status; exit 3 }
    Start-Sleep -Seconds 60
}
foreach ($seed in $Seeds) {
    "laeuft $(Get-Date -Format s) g3-b30s$seed gegen Tessa" | Set-Content $status
    & pwsh -NoProfile -File tools/chains/entity_g3_b06_tessa_arena.ps1 -Candidate b30 -Seed $seed
    if ($LASTEXITCODE -ne 0) { "FEHLER 1 $(Get-Date -Format s) Seed $seed Exit $LASTEXITCODE" | Set-Content $status; exit 1 }
}
"fertig $(Get-Date -Format s) Seeds $($Seeds -join ',')" | Set-Content $status
