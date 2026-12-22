# Hebel 1 der Erzeugungskosten: Profil-Chunk in vier Armen E / ST / S / ST+S (evaluations/PREREG_entity_generation_cost.md
# par.2, Bauform par.2a). Netz g3-b31s1 (Momente-Export), 50 Partien je Arm in EINEM Aufruf, 10 Threads, Seed 20400000
# (= erster Chunk der g4-Klasse s1-policy), native Inferenz, Env wie die g4-Klasse s1-policy (Manifest-Abgleich par.2a).
# Ein fuenfter Lauf ST+S mit MOSAIC_TILING_DUP_STATS=1 liefert die Zaehler par.2 Nr. 4 und den Zaehler-Aufschlag.
# Exklusiv, ohne Pipe. Statusdatei logs/entity_generation_cost_profile.status. Aufruf aus dem Projektordner:
#   pwsh -NoProfile -File tools/chains/entity_generation_cost_profile.ps1
param([int]$Games = 50, [int]$Threads = 10)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$status = "logs/entity_generation_cost_profile.status"
New-Item -ItemType Directory -Force logs | Out-Null
if (@(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" }).Count -gt 0) { Write-Host "ABBRUCH: MOSAIC_* in der Shell"; exit 2 }
$t0 = Get-Date
$common = @("--native", "--model", "models/alphazero_g3-b31s1_moments_leafeu.onnx", "--games", "$Games", "--chunk", "$Games",
    "--threads", "$Threads", "--seed", "20400000", "--env", "MOSAIC_SINGLE_PASS_OTHER_VAL=0", "--env", "MOSAIC_RECORD_PLAYED_ACTION=1")
$arms = @(
    @{ L = "g4cost_E"; S = "models/g3-b31s1.spec.json"; X = @() },
    @{ L = "g4cost_ST"; S = "models/g3-b31s1_st_onepass.spec.json"; X = @() },
    @{ L = "g4cost_S"; S = "models/g3-b31s1_s.spec.json"; X = @() },
    @{ L = "g4cost_STS"; S = "models/g3-b31s1_st.spec.json"; X = @() },
    @{ L = "g4cost_STS_dupstats"; S = "models/g3-b31s1_st.spec.json"; X = @("--env", "MOSAIC_TILING_DUP_STATS=1") }
)
foreach ($a in $arms) {
    "laeuft $($a.L) seit $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== $(Get-Date -Format s) $($a.L)"
    & python -X utf8 -u tools/probes/selfplay_cost_profile.py --label $a.L --spec $a.S @common @($a.X)
    if ($LASTEXITCODE -ne 0) { "FEHLER $($a.L) $LASTEXITCODE $(Get-Date -Format s)" | Set-Content $status; exit $LASTEXITCODE }
}
"fertig $(Get-Date -Format s) wanduhr_s $([math]::Round(((Get-Date) - $t0).TotalSeconds, 1))" | Set-Content $status
Write-Host "=== Profil-Chunk fertig ==="
