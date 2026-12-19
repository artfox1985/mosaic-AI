# Kante Oktober-Tessa gegen prewega-Tessa (evaluations/PREREG_entity_net_tiling.md par.4i-h-11; Nutzer 2026-12-19:
# "Kante Oktober-prewega", nachdem die Zwillingspruefung 146 von 2.715 abweichende Drafting-Entscheidungen fand).
# Beide Seiten sind eingefrorene Artefakte mit eigenem Wheel und eigener venv; beide entscheiden Drafting, Tiling und
# Startsetzung selbst (Manifest-Feld protokoll). Seite A = models/frozen_champions/v35-b16_prewega (Wheel ea9c7466),
# Seite B = models/frozen_champions/v35-b16 (Oktober-Wheel cd8995bf). Handshake Cross-Aera (Vertrag 6ef829e5 gegen
# heute), darum --force-cross-era; der Golden-Selbsttest laeuft fuer beide Seiten.
# 200 Seeds (20264601-20264800, gegrept frei) je in beiden Sitzordnungen, 400 Sims beidseits, c_puct 1,5.
# Status: logs/tessa_october_vs_prewega.status. Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   pwsh -NoProfile -File tools/chains/tessa_october_vs_prewega.ps1 [-Workers 6] [-DryRun]
param([int]$Workers = 6, [switch]$DryRun)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$status = "logs/tessa_october_vs_prewega.status"
function Fail([string]$why, [int]$code = 1) {
    if (-not $DryRun) { "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"
    exit $code
}
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" 2 }
$a = "models/frozen_champions/v35-b16_prewega"
$b = "models/frozen_champions/v35-b16"
foreach ($d in @($a, $b)) {
    foreach ($f in @("model.onnx", "golden_probe.json", "venv/Scripts/python.exe")) { if (-not (Test-Path "$d/$f")) { Fail "fehlt: $d/$f" 2 } }
    $k = (Get-Content "$d/manifest.json" -Raw | ConvertFrom-Json).protokoll.kinds
    if (-not ($k -contains "tiling" -and $k -contains "start_placement")) { Fail "$d deklariert das erweiterte Protokoll nicht" 2 }
}
$out = "evaluations/artifacts/tessa_prewega_vs_october_s20264601.json"
if (Test-Path $out) { Fail "liegt schon: $out" 2 }
$seeds = (20264601..20264800 | ForEach-Object { $_; $_ }) -join ","
$cmd = @("-X", "utf8", "-u", "tools/frozen_referee_match.py", "--artifact-dir", $b, "--artifact-dir-a", $a,
    "--sims-a", "400", "--c-puct-a", "1.5", "--sims-worker", "400", "--c-puct-worker", "1.5",
    "--workers", "$Workers", "--force-cross-era", "--seeds", $seeds, "--out", $out)
if ($DryRun) { Write-Host "DRY-RUN: A=$a B=$b, 400 Partien, Seeds 20264601.., $Workers Prozesse, --out $out"; exit 0 }
$t0 = Get-Date
"laeuft $(Get-Date -Format s) prewega gegen Oktober-Tessa, 400 Partien, $Workers Prozesse" | Set-Content $status
& python @cmd
if ($LASTEXITCODE -ne 0) { Fail "frozen_referee_match Exit $LASTEXITCODE" $LASTEXITCODE }
& python -X utf8 -u tools/probes/referee_arena_summary.py $out --block 5 --out ($out -replace '\.json$', '_summary.json')
if ($LASTEXITCODE -ne 0) { Fail "Auswertung ($LASTEXITCODE)" $LASTEXITCODE }
"fertig $(Get-Date -Format s) wanduhr_s $([int]((Get-Date) - $t0).TotalSeconds)" | Set-Content $status
Write-Host "fertig: $out"
