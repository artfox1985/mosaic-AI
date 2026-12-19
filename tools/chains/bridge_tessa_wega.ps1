# Bruecken-Kante ueber Weg A (evaluations/PREREG_entity_net_tiling.md par.4i-h-11; Nutzer 2026-12-19: "tessa mit einem
# wheel vor weg a gegen tessa nach weg a antreten lassen. dann bleibt der anker sauber erhalten"):
# Seite A = Tessa (models/alphazero_v35-b16_brierbest.onnx, Spec models/v35-b16_brierbest.spec.json) auf dem installierten
# Weg-A-Wheel, Seite B = eingefrorenes Artefakt models/frozen_champions/v35-b16_prewega (dasselbe Modell, Wheel aus ea9c7466,
# eigenes venv), ueber tools/frozen_referee_match.py. 200 Seeds 20261901-20262100, jeder in beiden Sitzordnungen
# (Partie 2k und 2k+1, first_player = Index mod 2), 400 Sims beidseits, c_puct 1,5, 6 Prozesse (wie die Champion-2-Kante
# von v35-b16; 14 Prozesse auf 12 logischen Kernen liefen 2026-12-19 rund dreimal langsamer, abgebrochen).
# Artefakt: evaluations/artifacts/bridge_tessa_wega_vs_prewega_s20261901.json. Status: logs/bridge_tessa_wega.status.
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   pwsh -NoProfile -File tools/chains/bridge_tessa_wega.ps1 [-Workers 6] [-DryRun]
param(
    [int]$Workers = 6,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$status = "logs/bridge_tessa_wega.status"
function Fail([string]$why, [int]$code = 1) {
    if (-not $DryRun) { "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"
    exit $code
}
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" 2 }
$artifact = "models/frozen_champions/v35-b16_prewega"
$modelA = "models/alphazero_v35-b16_brierbest.onnx"
$specA = "models/v35-b16_brierbest.spec.json"
foreach ($f in @("$artifact/venv/Scripts/python.exe", "$artifact/golden_probe.json", $modelA, $specA)) {
    if (-not (Test-Path $f)) { Fail "fehlt: $f" 2 }
}
$out = "evaluations/artifacts/bridge_tessa_wega_vs_prewega_s20261901.json"
if (Test-Path $out) { Fail "liegt schon: $out" 2 }
$seeds = (20261901..20262100 | ForEach-Object { $_; $_ }) -join ","
$cmd = @("-u", "tools/frozen_referee_match.py", "--artifact-dir", $artifact, "--model-a", $modelA, "--spec-a", $specA,
    "--sims-a", "400", "--c-puct-a", "1.5", "--sims-worker", "400", "--c-puct-worker", "1.5",
    "--workers", "$Workers", "--seeds", $seeds, "--out", $out)
if ($DryRun) { Write-Host "python $($cmd[0..2] -join ' ') ... --workers $Workers --out $out (400 Partien)"; exit 0 }
"laeuft $(Get-Date -Format s) 400 Partien, $Workers Prozesse" | Set-Content $status
$t0 = Get-Date
& python @cmd
if ($LASTEXITCODE -ne 0) { Fail "frozen_referee_match Exit $LASTEXITCODE" }
"fertig $(Get-Date -Format s) wanduhr_s $([int]((Get-Date) - $t0).TotalSeconds)" | Set-Content $status
Write-Host "fertig: $out"
