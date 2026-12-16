# D3 Abhilfe-Smoke "Rumpf-Eingang" (evaluations/PREREG_entity_net_tiling.md par.4i-h-5): das Tiling-Modul liest
# zusaetzlich die Rumpfausgabe des eingefrorenen Basisnetzes (tiling_module.py, Spec trunk=1). Gleiche Bauform wie
# der lr-Smoke 1e-3 (5 Prozent einer Epoche, --lr-schedule-start-epoch 0.95), danach Rundenbloecke einsetzen und
# Treue-Sonde auf 5.000 Val-Zeilen wie die lr-Smokes.
#
# Reihenfolge auf der Maschine: wartet auf logs/d3_stage1.status "fertig", auf keine GPU-Python-Prozesse und darauf,
# dass die A/B-Kette (logs/g3_dagger_r1_train.status) gerade WARTET oder fertig ist (nicht mitten in Cache oder
# Training: ein D3-Training haelt rund 23 GB RAM). Startet die A/B-Kette trotzdem im selben Takt ein Training, bricht
# dieser Smoke sein eigenes Training ab und gibt die GPU frei.
# Statusdatei: logs/d3_trunk_smoke.status
param([switch]$DryRun)
$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent (Split-Path -Parent $PSScriptRoot))
$status = "logs/d3_trunk_smoke.status"
$name = "g3-b24s1_t1smoke_trunk"
$gpuPattern = 'train\.py|export_onnx|round_block_probe|checkpoint_val_eval|tiling_module_fidelity|tiling_module_value_ablation'
$trainArgs = @("-X", "utf8", "-u", "train.py", "--recipe", "models/entity_g3_d3.recipe.json", "--class", "t1smoke",
    "--load", "g3-b18s1", "--name", $name, "--seed", "1", "--lr", "0.001", "--lr-schedule-start-epoch", "0.95",
    "--tiling-module-spec", "trunk=1")
$graftArgs = @("-X", "utf8", "tools/d3_graft_round_blocks.py", "--combined", $name, "--base", "g3-b18s1", "--out", "${name}rb")
$probeArgs = @("-X", "utf8", "-u", "tools/probes/tiling_module_fidelity.py", "--combined", "${name}rb", "--base", "g3-b18s1",
    "--base2", "g3-b18s2", "--n", "5000", "--device", "cuda", "--out", "evaluations/artifacts/tiling_module_fidelity_${name}rb.json")
$ablArgs = @("-X", "utf8", "-u", "tools/probes/tiling_module_value_ablation.py", "--combined", "${name}rb", "--n", "5000",
    "--out", "evaluations/artifacts/tiling_module_value_ablation_${name}rb.json")
if ($DryRun) {
    foreach ($a in @($trainArgs, $graftArgs, $probeArgs, $ablArgs)) { Write-Host "[DryRun] python $($a -join ' ')" }
    foreach ($f in @("models/alphazero_$name.pth", "models/alphazero_${name}rb.pth")) { if (Test-Path $f) { Write-Host "WARNUNG: liegt schon: $f" } }
    exit 0
}
function Set-Status([string]$s) { "$s $(Get-Date -Format s)" | Set-Content $status -Encoding utf8; Write-Host "=== $s $(Get-Date -Format s)" }
function Get-GpuBusy { @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match $gpuPattern }) }
function Test-AbIdle {
    if (-not (Test-Path "logs/g3_dagger_r1_train.status")) { return $true }
    $t = Get-Content "logs/g3_dagger_r1_train.status" -Raw -Encoding utf8
    return ($t -match '^(wartet|fertig|FEHLER)')
}
$t0 = Get-Date
Set-Status "wartet auf D3 fertig, GPU frei, A/B-Kette wartend"
while (-not ((Get-Content "logs/d3_stage1.status" -Raw -Encoding utf8) -match '^fertig' -and (Get-GpuBusy).Count -eq 0 -and (Test-AbIdle))) {
    Start-Sleep -Seconds 10
}
Set-Status "laeuft Training $name"
$p = Start-Process python -ArgumentList $trainArgs -NoNewWindow -PassThru
$null = $p.Handle  # sonst bleibt ExitCode nach WaitForExit leer (bekannte Start-Process-Falle)
Start-Sleep -Seconds 45
$rival = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'g3-b2[56]s\d' -and $_.CommandLine -match 'train\.py' })
if ($rival.Count -gt 0) {
    Stop-Process -Id $p.Id -Force
    Set-Status "abgebrochen: A/B-Training startete im selben Takt (PID $($rival[0].ProcessId)), GPU freigegeben"
    exit 3
}
$p.WaitForExit()
if ($p.ExitCode -ne 0) { Set-Status "FEHLER Training $($p.ExitCode)"; exit 1 }
foreach ($step in @(@("Rundenbloecke", $graftArgs), @("Treue-Sonde", $probeArgs), @("Wertgruppen", $ablArgs))) {
    Set-Status "laeuft $($step[0])"
    & python @($step[1])
    if ($LASTEXITCODE -ne 0) { Set-Status "FEHLER $($step[0]) $LASTEXITCODE"; exit 1 }
}
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds)
Set-Status "fertig wanduhr_s $wall (inkl. Warten)"
