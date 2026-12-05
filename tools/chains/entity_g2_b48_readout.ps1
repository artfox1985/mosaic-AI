# Auswertung von g2-b48 (Runden 1 und 2 duenner; PREREG_entity_shared_base_towers.md par.5d, Entscheidungsmetrik):
#   Teil A (gepaart, Tessa-Val-Satz): Bezug g2-b35sN_p2row an derselben Epoche (1, 2, 8), dagegen g2-b48asN und
#     g2-b48bsN. Datei-Bootstrap aus tools/checkpoint_val_eval.py. Mit -DumpDir schreibt jeder Lauf zusaetzlich die
#     Vorhersagen je Val-Zeile dorthin (Eingabe fuer tools/probes/win_prob_calibration_slope.py); das Verzeichnis
#     kommt vom Aufrufer, weil die Dumps gross sind und nicht in den Baum gehoeren.
#   Teil B (Train/Val-Luecke, Verfahren PREREG_entity_g2_lambda_sweep.md par.5): alle 8 Epochen je Stufe und Seed auf
#     den 40 Val-Dateien der Laeufe und auf 40 fest gezogenen Trainingsdateien. Der Bezug g2-b35sN_p2row liegt aus
#     tools/chains/entity_g2_b36_width_readout.ps1 vor.
# Vorhandene Artefakte werden uebersprungen. Laeuft auf der GPU. Start ohne Pipe und ohne Umleitung:
#   & .\tools\chains\entity_g2_b48_readout.ps1 -DumpDir <verzeichnis>
param([ValidateSet(1, 2)][int[]]$Seeds = @(1, 2), [ValidateSet("A", "B")][string[]]$Parts = @("A", "B"),
      [string]$DumpDir = "")
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$tessaList = "data/window_entity_g1_k12_val.txt"
$tessaEnv = "tools/chains/entity_g2_tessa_val_eval_env.json"
$tvEnv = "tools/chains/entity_g2_train_val_brier_env.json"
$sets = @(@{ tag = "val"; list = "data/train_val_brier_g2_val.txt"; build = $false },
          @{ tag = "train"; list = "data/train_val_brier_g2_train.txt"; build = $true })
$t0 = Get-Date

function Get-Checkpoint([string]$version, [int]$epoch) {
    $c = "models/alphazero_$($version)_ep$epoch.pth"
    if (-not (Test-Path $c)) { throw "fehlt: $c" }
    return $c
}

if ($Parts -contains "A") {
    foreach ($seed in $Seeds) {
        foreach ($epoch in @(1, 2, 8)) {
            $out = "evaluations/artifacts/towers_b48_pairs_s$($seed)_ep$epoch.json"
            if (Test-Path $out) { Write-Host "=== $(Get-Date -Format s) A Seed $seed Epoche $($epoch): liegt vor, uebersprungen"; continue }
            $reference = Get-Checkpoint "g2-b35s$($seed)_p2row" $epoch
            $ckpts = @((Get-Checkpoint "g2-b48as$seed" $epoch), (Get-Checkpoint "g2-b48bs$seed" $epoch))
            $extra = @()
            if ($DumpDir) { $extra += @("--dump-predictions", $DumpDir) }
            Write-Host ("=== {0} A Seed {1} Epoche {2}, Bezug {3} ({4:N0} s seit Start)" -f (Get-Date -Format s), $seed, $epoch, $reference, ((Get-Date) - $t0).TotalSeconds)
            python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints $reference @ckpts --reference $reference --val-list $tessaList --train-manifest $tessaEnv --device cuda @extra --out $out
            if ($LASTEXITCODE -ne 0) { throw "Teil A Seed $seed Epoche $epoch fehlgeschlagen ($LASTEXITCODE)" }
        }
    }
}
if ($Parts -contains "B") {
    foreach ($seed in $Seeds) {
        foreach ($version in @("g2-b48as$seed", "g2-b48bs$seed")) {
            $ckpts = 1..8 | ForEach-Object { Get-Checkpoint $version $_ }
            foreach ($s in $sets) {
                $out = "evaluations/artifacts/train_val_brier_towers_$($version)_$($s.tag).json"
                if (Test-Path $out) { Write-Host "=== $(Get-Date -Format s) B $version $($s.tag): liegt vor, uebersprungen"; continue }
                $extra = @()
                if ($s.build) { $extra += "--allow-build" }
                Write-Host ("=== {0} B {1} auf {2} ({3:N0} s seit Start)" -f (Get-Date -Format s), $version, $s.list, ((Get-Date) - $t0).TotalSeconds)
                python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints @ckpts --val-list $s.list --train-manifest $tvEnv --no-sublists --device cuda @extra --out $out
                if ($LASTEXITCODE -ne 0) { throw "Teil B $version $($s.tag) fehlgeschlagen ($LASTEXITCODE)" }
            }
        }
    }
}
Write-Host ("=== {0} Auswertung g2-b48 fertig, {1:N0} s" -f (Get-Date -Format s), ((Get-Date) - $t0).TotalSeconds)
