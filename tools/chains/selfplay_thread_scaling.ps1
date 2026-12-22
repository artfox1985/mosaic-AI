# Thread-Skalierung der Entity-Erzeugung (evaluations/PREREG_entity_generation_cost.md par.15, Hebel 10 vorab).
# Dieselben 20 Partien mit 1, 5, 10 und 12 Threads ueber tools/probes/selfplay_cost_profile.py (native Inferenz, Profil),
# dazu systemweit Kontextwechsel/s und Seitenfehler/s alle 2 s. Exklusiv, ohne Pipe.
# Statusdatei logs/selfplay_thread_scaling.status. Aufruf aus dem Projektordner:
#   pwsh -NoProfile -File tools/chains/selfplay_thread_scaling.ps1
param([int[]]$ThreadArms = @(1, 5, 10, 12), [int]$Games = 20)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$status = "logs/selfplay_thread_scaling.status"
New-Item -ItemType Directory -Force logs | Out-Null
if (@(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" }).Count -gt 0) { Write-Host "ABBRUCH: MOSAIC_* in der Shell"; exit 2 }
$t0 = Get-Date
# Zaehlerpfade sind lokalisiert: englische zuerst, sonst deutsche; ohne beide laeuft die Messung ohne Zaehler.
$counters = $null
foreach ($c in @(@("\System\Context Switches/sec", "\Process V2(_Total)\Page Faults/sec"),
                 @("\System\Kontextwechsel/s", "\Prozess V2(_Total)\Seitenfehler/s"))) {
    try { Get-Counter -Counter $c -MaxSamples 1 -ErrorAction Stop | Out-Null; $counters = $c; break } catch {}
}
if (-not $counters) { Write-Host "WARNUNG: keine Zaehler (Kontextwechsel, Seitenfehler) lesbar" }
foreach ($t in $ThreadArms) {
    $label = "thread_scaling_t$t"
    "laeuft $label seit $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== $(Get-Date -Format s) $label"
    $job = $null
    if ($counters) {
        $job = Start-Job -ScriptBlock { param($c) Get-Counter -Counter $c -SampleInterval 2 -Continuous | ForEach-Object {
                $v = $_.CounterSamples | ForEach-Object { [math]::Round($_.CookedValue) }; "$($v -join ' ')" } } -ArgumentList (, $counters)
    }
    & python -X utf8 -u tools/probes/selfplay_cost_profile.py --native --label $label `
        --model models/alphazero_g3-b31s1_moments_leafeu.onnx --spec models/g3-b31s1_st.spec.json `
        --env MOSAIC_SINGLE_PASS_OTHER_VAL=0 --games $Games --chunk $Games --threads $t --seed 20269500
    $code = $LASTEXITCODE
    $rows = @()
    if ($job) {
        Stop-Job $job
        $rows = @(Receive-Job $job | ForEach-Object { , ([double[]]($_ -split ' ')) })
        Remove-Job $job
    }
    if ($rows.Count -gt 0) {
        $cs = ($rows | ForEach-Object { $_[0] } | Measure-Object -Average).Average
        $pf = ($rows | ForEach-Object { $_[1] } | Measure-Object -Average).Average
        $line = "{0} n={1} kontextwechsel_s={2:N0} seitenfehler_s={3:N0}" -f $label, $rows.Count, $cs, $pf
        Write-Host $line
        Add-Content "evaluations/artifacts/selfplay_thread_scaling_counters.txt" $line
    }
    if ($code -ne 0) { "FEHLER $label $code $(Get-Date -Format s)" | Set-Content $status; exit $code }
}
"fertig $(Get-Date -Format s) wanduhr_s $([math]::Round(((Get-Date) - $t0).TotalSeconds, 1))" | Set-Content $status
Write-Host "=== Thread-Skalierung fertig ==="
