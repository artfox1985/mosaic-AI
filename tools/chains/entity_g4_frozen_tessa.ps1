# g4-b01 und g3-b31 gegen die EINGEFRORENE Tessa (models/frozen_champions/v35-b16, eigenes Wheel) ueber den Referee
# (evaluations/PREREG_entity_g4_experiment_plan.md par.12d). Aufbau wie t106/t107: je Netz-Seed 200 Seeds in beiden
# Sitzordnungen = 400 Partien @400, Block 5 Seeds. Specs Form S ohne ST. Laeuft auf der zweiten Maschine
# (Anweisung tools/chains/entity_g4_frozen_tessa_remote.md).
# -Set envelope (par.12n): g4-b19 mit halber (t146/t147) und voller Huelle (t148/t149), dieselben Seeds
# (Anweisung tools/chains/entity_g4_frozen_tessa_envelope_remote.md).
#   pwsh -NoProfile -File tools/chains/entity_g4_frozen_tessa.ps1 [-Set envelope] [-Workers 16] [-Only t132] [-Smoke] [-DryRun]
param([ValidateSet("step", "envelope")][string]$Set = "step", [int]$Workers = 16, [string]$Only = "", [switch]$Smoke, [switch]$DryRun)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs, evaluations/artifacts | Out-Null
$status = if ($Set -eq "envelope") { "logs/entity_g4_frozen_tessa_envelope.status" } else { "logs/entity_g4_frozen_tessa.status" }
function Fail([string]$why) {
    if (-not ($DryRun -or $Smoke)) { "FEHLER $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"; exit 1
}
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" })
if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv.Name -join ', ')" }
$env:MOSAIC_ENTITY_NATIVE = "1"
# Reihenfolge = Rang: erst die beiden g4-Netze, dann ihr Vorgaenger auf DENSELBEN Seeds (gepaart lesbar).
$runs = @(
    @{ Tag = "t132"; Net = "g4-b01s1"; Model = "models/alphazero_g4-b01s1_leafeu.onnx"; First = 20264401 },
    @{ Tag = "t133"; Net = "g4-b01s2"; Model = "models/alphazero_g4-b01s2_leafeu.onnx"; First = 20264601 },
    @{ Tag = "t134"; Net = "g3-b31s1"; Model = "models/alphazero_g3-b31s1_moments_leafeu.onnx"; First = 20264401 },
    @{ Tag = "t135"; Net = "g3-b31s2"; Model = "models/alphazero_g3-b31s2_moments_leafeu.onnx"; First = 20264601 })
if ($Set -eq "envelope") {
    # Reihenfolge = Rang: erst die halbe Huelle (Champion-Vorschlag), dann der Bezug mit voller Huelle
    $half = "evaluations/artifacts/g4_s4_specs/S_envelope05.spec.json"
    $runs = @(
        @{ Tag = "t146"; Net = "g4-b19s1-env05"; Model = "models/alphazero_g4-b19s1_leafeu.onnx"; First = 20264401; Spec = $half; Envelope = 0.5 },
        @{ Tag = "t147"; Net = "g4-b19s2-env05"; Model = "models/alphazero_g4-b19s2_leafeu.onnx"; First = 20264601; Spec = $half; Envelope = 0.5 },
        @{ Tag = "t148"; Net = "g4-b19s1"; Model = "models/alphazero_g4-b19s1_leafeu.onnx"; First = 20264401; Envelope = 1.0 },
        @{ Tag = "t149"; Net = "g4-b19s2"; Model = "models/alphazero_g4-b19s2_leafeu.onnx"; First = 20264601; Envelope = 1.0 })
}
if ($Only) { $runs = @($runs | Where-Object { $_.Tag -eq $Only }); if ($runs.Count -eq 0) { Fail "unbekannter Tag $Only" } }
$t0 = Get-Date
# --start-rule side_a: das Netz beginnt immer, wie in t132-t135; sonst waeren die Laeufe nicht mit ihnen gepaart lesbar (par.12n).
foreach ($r in $runs) {
    $spec = if ($r.Spec) { $r.Spec } else { "models/g4-b01s1.spec.json" }   # Form S ohne ST; ohne eigene Spec fuer alle Netze dieselbe Datei
    foreach ($f in @($r.Model, $spec, "models/frozen_champions/v35-b16/manifest.json")) { if (-not (Test-Path $f)) { Fail "fehlt: $f" } }
    if ($null -ne $r.Envelope -and (Get-Content $spec -Raw | ConvertFrom-Json).envelope_search_c -ne $r.Envelope) { Fail "$spec traegt nicht envelope_search_c $($r.Envelope)" }
    $first = $r.First; $n = 200; $out = "evaluations/artifacts/g4_frozen_tessa_$($r.Tag)_$($r.Net)_vs_v35-b16_frozen_s$($first).json"
    if ($Smoke) { $first = 20269911; $n = 1; $out = "evaluations/artifacts/g4_frozen_tessa_smoke_$($r.Net).json" }
    elseif (Test-Path $out) { Write-Host "liegt schon, uebersprungen: $out"; continue }
    $seeds = (0..($n - 1) | ForEach-Object { "$($first + $_)"; "$($first + $_)" }) -join ","
    $refArgs = @("-X", "utf8", "-u", "tools/frozen_referee_match.py", "--artifact-dir", "models/frozen_champions/v35-b16",
        "--model-a", $r.Model, "--spec-a", $spec, "--sims-a", "400", "--sims-worker", "400",
        "--n-games", "$(2 * $n)", "--seeds", $seeds, "--force-cross-era", "--start-rule", "side_a", "--workers", "$Workers", "--out", $out)
    if ($DryRun) { Write-Host "DRY-RUN $($r.Tag): $($r.Net), $(2 * $n) Partien, Seeds $first bis $($first + $n - 1), $spec, $out"; continue }
    if (-not $Smoke) { "laeuft $($r.Net) gegen v35-b16_frozen Tag $($r.Tag) seit $(Get-Date -Format s)" | Set-Content $status }
    Write-Host "=== $(Get-Date -Format s) $($r.Tag) $($r.Net) gegen v35-b16_frozen"
    & python @refArgs
    if ($LASTEXITCODE -ne 0) { Fail "Referee $($r.Tag) Code $LASTEXITCODE" }
    if ($Smoke) { break }
}
if ($DryRun -or $Smoke) { exit 0 }
"fertig $(Get-Date -Format s) wanduhr_s $([int]((Get-Date) - $t0).TotalSeconds)" | Set-Content $status
