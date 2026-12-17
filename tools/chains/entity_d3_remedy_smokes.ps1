# D3 Abhilfe-Smokes nach der verfehlten Stufe 1 (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): je Variante
# 5 Prozent einer Epoche wie der lr-Smoke 1e-3 (Vergleichswert 9,09 % / RMS 0,195 auf 5.000 Val-Zeilen), danach
# Rundenbloecke einsetzen, Treue-Sonde und Wertgruppen-Sonde. Varianten (tiling_module.py Spec):
#   msenorm  mse_norm=1             Anker-MSE je Spalte normiert (gegen Kollaps auf wenige Richtungen)
#   wmse1    w_mse=1                MSE-Gewicht 10-fach
#   big      hidden=1024,layers=4   groesseres Modul
#   cells    cells=1                Modul je Feld (Transformer ueber 36 Feld-Token, nur Python; Standards im Modulkopf)
# Reihenfolge auf der Maschine wie entity_d3_trunk_smoke.ps1: Start je Variante nur bei freier GPU und wartender
# A/B-Kette; startet A/B im selben Takt, bricht die Variante sich ab. Statusdatei: logs/d3_remedy_smokes.status
param([switch]$DryRun, [string[]]$Only = @())
$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent (Split-Path -Parent $PSScriptRoot))
$status = "logs/d3_remedy_smokes.status"
$variants = [ordered]@{ "msenorm" = "mse_norm=1"; "wmse1" = "w_mse=1"; "big" = "hidden=1024,layers=4"; "cells" = "cells=1" }
$gpuPattern = 'train\.py|export_onnx|round_block_probe|checkpoint_val_eval|tiling_module_fidelity|tiling_module_value_ablation'
function Set-Status([string]$s) { "$s $(Get-Date -Format s)" | Set-Content $status -Encoding utf8; Write-Host "=== $s $(Get-Date -Format s)" }
function Get-GpuBusy { @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match $gpuPattern }) }
function Test-AbIdle {
    if (-not (Test-Path "logs/g3_dagger_r1_train.status")) { return $true }
    $t = Get-Content "logs/g3_dagger_r1_train.status" -Raw -Encoding utf8
    return ($t -match '^(wartet|fertig|FEHLER)')
}
$t0 = Get-Date
$done = @()
foreach ($v in $variants.Keys) {
    if ($Only.Count -gt 0 -and $Only -notcontains $v) { continue }
    $name = "g3-b24s1_t1smoke_$v"
    $trainArgs = @("-X", "utf8", "-u", "train.py", "--recipe", "models/entity_g3_d3.recipe.json", "--class", "t1smoke",
        "--load", "g3-b18s1", "--name", $name, "--seed", "1", "--lr", "0.001", "--lr-schedule-start-epoch", "0.95",
        "--tiling-module-spec", $variants[$v])
    $graftArgs = @("-X", "utf8", "tools/d3_graft_round_blocks.py", "--combined", $name, "--base", "g3-b18s1", "--out", "${name}rb")
    $probeArgs = @("-X", "utf8", "-u", "tools/probes/tiling_module_fidelity.py", "--combined", "${name}rb", "--base", "g3-b18s1",
        "--base2", "g3-b18s2", "--n", "5000", "--device", "cuda", "--out", "evaluations/artifacts/tiling_module_fidelity_${name}rb.json")
    $ablArgs = @("-X", "utf8", "-u", "tools/probes/tiling_module_value_ablation.py", "--combined", "${name}rb", "--n", "5000",
        "--out", "evaluations/artifacts/tiling_module_value_ablation_${name}rb.json")
    if ($DryRun) {
        foreach ($a in @($trainArgs, $graftArgs, $probeArgs, $ablArgs)) { Write-Host "[DryRun] python $($a -join ' ')" }
        if (Test-Path "models/alphazero_$name.pth") { Write-Host "WARNUNG: liegt schon: models/alphazero_$name.pth" }
        continue
    }
    if (Test-Path "evaluations/artifacts/tiling_module_value_ablation_${name}rb.json") { $done += $v; continue }
    Set-Status "wartet $v auf GPU frei und A/B-Kette wartend"
    while (-not ((Get-GpuBusy).Count -eq 0 -and (Test-AbIdle))) { Start-Sleep -Seconds 10 }
    Set-Status "laeuft $v Training"
    $p = Start-Process python -ArgumentList $trainArgs -NoNewWindow -PassThru
    $null = $p.Handle  # sonst bleibt ExitCode nach WaitForExit leer
    Start-Sleep -Seconds 45
    $rival = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'g3-b2[56]s\d' -and $_.CommandLine -match 'train\.py' })
    if ($rival.Count -gt 0) {
        Stop-Process -Id $p.Id -Force
        Set-Status "abgebrochen: A/B-Training startete im selben Takt (PID $($rival[0].ProcessId)) bei $v, GPU freigegeben"
        exit 3
    }
    $p.WaitForExit()
    if ($p.ExitCode -ne 0) { Set-Status "FEHLER $v Training $($p.ExitCode)"; exit 1 }
    foreach ($step in @(@("Rundenbloecke", $graftArgs), @("Treue-Sonde", $probeArgs), @("Wertgruppen", $ablArgs))) {
        Set-Status "laeuft $v $($step[0])"
        & python @($step[1])
        if ($LASTEXITCODE -ne 0) { Set-Status "FEHLER $v $($step[0]) $LASTEXITCODE"; exit 1 }
    }
    $done += $v
}
if ($DryRun) { exit 0 }
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds)
Set-Status "fertig $($done -join ',') wanduhr_s $wall (inkl. Warten)"
