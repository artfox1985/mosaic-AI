# Ast W, Schattenlauf W0 (evaluations/PREREG_entity_search_knobs.md par.4b, Festlegung 2026-12-23; Nutzer 2026-12-23:
# "Ja, mitlaufen lassen"). Netz g3-b31sN, BEIDE Seiten dieselbe Spec: Suchform S ohne ST plus world_check 2. Gespielt wird
# der Zug der Basiswelt, die Zusatzwelten liefern nur den Beleg ([world_check] im Log). 50 Paare je Seed @400, Block 5,
# nativ, sequential. Danach EINE Auswertung ueber beide Seeds: Kipprate und Schwelle -> world_check_w0_g3-b31.json.
# Tags t114 (Seed 1) / t115 (Seed 2), Arena-Seeds 20261470/71. Kein Staerkevergleich, kein Elo-Eintrag.
# Status: logs/g4_world_check_w0.status. Start im Terminal-Tab, ohne Pipe und Umleitung:
#   pwsh -NoProfile -File tools/chains/entity_g4_world_check_w0.ps1 [-Threads 14] [-DryRun]
param([int]$Threads = 14, [switch]$DryRun)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$status = "logs/g4_world_check_w0.status"
function Fail([string]$why, [int]$code = 1) {
    if (-not $DryRun) { "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"; exit $code
}
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ')" 2 }
$dir = "evaluations/artifacts/g3_b31w_specs"
$evalOut = "evaluations/artifacts/world_check_w0_g3-b31.json"
$runs = @(@{ S = 1; Tag = "t114"; A = 20261470 }, @{ S = 2; Tag = "t115"; A = 20261471 })
$outs = @()
foreach ($r in $runs) {
    $r.Model = "models/alphazero_g3-b31s$($r.S)_moments_leafeu.onnx"
    $r.Spec = "$dir/p2_g3-b31s$($r.S)_S_W0.spec.json"
    $r.Out = "evaluations/artifacts/g4_wcheck_$($r.Tag)_w0_g3-b31s$($r.S)_s$($r.A)_fixed50.json"
    $outs += $r.Out
    foreach ($f in @($r.Model, $r.Spec)) { if (-not (Test-Path $f)) { Fail "fehlt: $f" 2 } }
    if (Test-Path $r.Out) { Fail "liegt schon: $($r.Out)" 2 }
}
if (Test-Path $evalOut) { Fail "liegt schon: $evalOut" 2 }
$env:MOSAIC_ENTITY_NATIVE = "1"
$t0 = Get-Date
foreach ($r in $runs) {
    $n = "g3-b31s$($r.S)_S_W0"
    $a = @("-X", "utf8", "-u", "tools/paired_gating.py", "--model-a", $r.Model, "--model-b", $r.Model,
        "--name-a", "$($n)a", "--name-b", "$($n)b", "--spec-a", $r.Spec, "--spec-b", $r.Spec,
        "--max-pairs", "50", "--fixed-length", "--sims", "400", "--c-puct", "1.5", "--block-size", "5", "--h1", "0.65",
        "--seed", "$($r.A)", "--threads", "$Threads", "--board-calls", "sequential", "--log-games", "--no-promote-winner", "--out", $r.Out)
    if ($DryRun) { Write-Host "[DryRun] python $($a -join ' ')"; continue }
    "laeuft W0 $($r.Tag) Seed $($r.S) seit $(Get-Date -Format s)" | Set-Content $status
    & python @a
    if ($LASTEXITCODE -ne 0) { Fail "Arena $($r.Tag) endete mit Code $LASTEXITCODE" $LASTEXITCODE }
}
$e = @("-X", "utf8", "-u", "tools/probes/world_check_shadow_eval.py", "eval", "--arena") + $outs + @("--out", $evalOut)
if ($DryRun) { Write-Host "[DryRun] python $($e -join ' ')"; exit 0 }
"laeuft Auswertung seit $(Get-Date -Format s)" | Set-Content $status
& python @e
if ($LASTEXITCODE -ne 0) { Fail "Auswertung ($LASTEXITCODE)" $LASTEXITCODE }
"fertig $(Get-Date -Format s) wanduhr_s $([int]((Get-Date) - $t0).TotalSeconds)" | Set-Content $status
