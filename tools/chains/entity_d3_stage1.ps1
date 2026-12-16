# D3 Stufe 1 (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): Rest der Stufe nach dem laufenden Training g3-b24s1_t1.
# Ablauf:
#   (1) warten, bis kein train.py mit g3-b24s1_t1 mehr laeuft und models/alphazero_g3-b24s1_t1.pth liegt
#   (2) Training g3-b24s2_t1 (Rezept models/entity_g3_d3.recipe.json, Klasse t1, --load g3-b18s2, --seed 2)
#   (3) je Seed und je Stand (Epochen 1-3 und Endstand): Rundenbloecke von g3-b18sN einsetzen (tools/d3_graft_round_blocks.py,
#       Name <stand>rb), Treue-Sonde Teil A/B/C mit 20.000 Val-Zeilen (tools/probes/tiling_module_fidelity.py)
#   (4) je Seed Export des Endstands (export_onnx.py --margin-leaf-mode eu) und native Pruefung (Scratchpad-frei: Sonde unten)
# Statusdatei logs/d3_stage1.status ("laeuft <schritt> seit", "fertig <zeit>", "FEHLER <schritt> <code>"); auf "fertig"
# wartet tools/chains/entity_g3_dagger_r1_train.ps1. Start im Terminal-Tab, ohne Pipe:
#   pwsh -NoProfile -File tools/chains/entity_d3_stage1.ps1
param([switch]$DryRun)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$status = "logs/d3_stage1.status"
$t0 = Get-Date
function Set-Status([string]$s) { "$s seit $(Get-Date -Format s)" | Set-Content $status; Write-Host "=== $(Get-Date -Format s) $s" }
function Fail([string]$step, [int]$code) { "FEHLER $step $code $(Get-Date -Format s)" | Set-Content $status; Write-Host "FEHLER $step $code"; exit 1 }
function Run([string]$step, [string[]]$a) {
    Set-Status "laeuft $step"
    if ($DryRun) { Write-Host "[DryRun] python $($a -join ' ')"; return }
    & python @a
    if ($LASTEXITCODE -ne 0) { Fail $step $LASTEXITCODE }
}
$env:PYTHONUTF8 = "1"

# (1) Seed 1 abwarten
if (-not $DryRun) {
    while ($true) {
        $busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'train\.py' -and $_.CommandLine -match 'g3-b24s1_t1' })
        if ($busy.Count -eq 0 -and (Test-Path "models/alphazero_g3-b24s1_t1.pth")) { break }
        if ($busy.Count -eq 0) { Fail "warten-s1 (kein Training, kein Checkpoint)" 3 }
        Set-Status "wartet auf g3-b24s1_t1 (PID $($busy[0].ProcessId))"
        Start-Sleep 60
    }
}
# (2) Seed 2
if (Test-Path "models/alphazero_g3-b24s2_t1.pth") { Fail "s2-Ziel liegt schon" 2 }
Run "g3-b24s2_t1 Training" @("-X", "utf8", "-u", "train.py", "--recipe", "models/entity_g3_d3.recipe.json", "--class", "t1",
    "--load", "g3-b18s2", "--name", "g3-b24s2_t1", "--seed", "2")
# (3)+(4) Auswertung
foreach ($n in 1, 2) {
    foreach ($st in @("g3-b24s$($n)_t1_ep1", "g3-b24s$($n)_t1_ep2", "g3-b24s$($n)_t1_ep3", "g3-b24s$($n)_t1")) {
        if (-not $DryRun -and -not (Test-Path "models/alphazero_$st.pth")) { Write-Host "fehlt: $st (uebersprungen)"; continue }
        if (-not (Test-Path "models/alphazero_$($st)rb.pth")) {
            Run "$st Rundenbloecke" @("-X", "utf8", "tools/d3_graft_round_blocks.py", "--combined", $st, "--base", "g3-b18s$n", "--out", "$($st)rb")
        }
        Run "$st Treue-Sonde" @("-X", "utf8", "-u", "tools/probes/tiling_module_fidelity.py", "--combined", "$($st)rb", "--base", "g3-b18s$n",
            "--base2", "g3-b18s$(3 - $n)", "--n", "20000", "--device", "cuda", "--out", "evaluations/artifacts/tiling_module_fidelity_$($st)rb.json")
    }
    $env:MOSAIC_CHIP_MEMORY_FEATURES = "1"
    Run "g3-b24s$($n)_t1rb Export" @("-X", "utf8", "export_onnx.py", "--version", "g3-b24s$($n)_t1rb", "--margin-leaf-mode", "eu")
    Remove-Item Env:MOSAIC_CHIP_MEMORY_FEATURES
}
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
if (-not $DryRun) {
    [ordered]@{ kette = "entity_d3_stage1.ps1"; laufzeit = @{ wanduhr_s = $wall; threads = $null; s_je_partie = $null; hinweis = "Training s2, Einsetzen, Sonden, Export" } } |
        ConvertTo-Json -Depth 4 | Set-Content "evaluations/artifacts/d3_stage1_chain_laufzeit.json" -Encoding utf8
    "fertig $(Get-Date -Format s) wanduhr_s $wall" | Set-Content $status
}
Write-Host "fertig nach $wall s"
