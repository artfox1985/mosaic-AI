# Sichtung der Wert-Kennzahlen ueber alle Tuerme-Staende (PREREG_entity_value_metric_validation.md par.7):
#   Schritt 1: je Familie und Seed alle 8 Epochen auf dem Tessa-Val-Satz auswerten und die Vorhersagen je Val-Zeile
#     nach -DumpDir schreiben (tools/checkpoint_val_eval.py --dump-predictions). Das Verzeichnis kommt vom Aufrufer,
#     weil die Dumps gross sind (rund 50 MB je Stand) und nicht in den Baum gehoeren.
#   Schritt 2: tools/probes/value_tower_metric_sweep.py ueber das Verzeichnis.
# Familien: g2-b35 Phase 1 und Phase 2, Breiten-Arme g2-b36 / b37 / b38, g2-b47 a bis d, g2-b48 a und b.
# Vorhandene Artefakte aus Schritt 1 werden uebersprungen (Neustart setzt fort). Laeuft auf der GPU. Start ohne Pipe:
#   & .\tools\chains\entity_g2_value_metric_sweep.ps1 -DumpDir <verzeichnis>
param([Parameter(Mandatory = $true)][string]$DumpDir, [ValidateSet(1, 2)][int[]]$Seeds = @(1, 2))
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$tessaList = "data/window_entity_g1_k12_val.txt"
$tessaEnv = "tools/chains/entity_g2_tessa_val_eval_env.json"
$t0 = Get-Date
foreach ($seed in $Seeds) {
    $versions = @("g2-b35s$($seed)_p1", "g2-b35s$($seed)_p2row", "g2-b36s$seed", "g2-b37s$seed", "g2-b38s$seed",
                  "g2-b48as$seed", "g2-b48bs$seed", "g2-b47as$seed", "g2-b47bs$seed", "g2-b47cs$seed", "g2-b47ds$seed")
    foreach ($version in $versions) {
        $out = "evaluations/artifacts/value_sweep_eval_$version.json"
        if (Test-Path $out) { Write-Host "=== $(Get-Date -Format s) $($version): liegt vor, uebersprungen"; continue }
        $ckpts = 1..8 | ForEach-Object {
            $c = "models/alphazero_$($version)_ep$_.pth"
            if (-not (Test-Path $c)) { throw "fehlt: $c" }
            $c
        }
        Write-Host ("=== {0} {1} ({2:N0} s seit Start)" -f (Get-Date -Format s), $version, ((Get-Date) - $t0).TotalSeconds)
        python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints @ckpts --val-list $tessaList --train-manifest $tessaEnv --device cuda --dump-predictions $DumpDir --out $out
        if ($LASTEXITCODE -ne 0) { throw "$version fehlgeschlagen ($LASTEXITCODE)" }
    }
}
python -X utf8 -u tools/probes/value_tower_metric_sweep.py --dumps $DumpDir --out evaluations/artifacts/value_tower_metric_sweep.json
if ($LASTEXITCODE -ne 0) { throw "Sichtung fehlgeschlagen ($LASTEXITCODE)" }
Write-Host ("=== {0} Sichtung fertig, {1:N0} s" -f (Get-Date -Format s), ((Get-Date) - $t0).TotalSeconds)
