# Train/Val-Brier-Test nach dem lambda-Sweep (PREREG_entity_g2_lambda_sweep.md par.5, Absatz "Train/Val-Brier-Test nach
# dem Sweep"; Nutzer 2026-12-04). Fuer alle 8 Epochen-Checkpoints _p_epE der Arme g2-b27 (lambda 1,0), g2-b18 (0,7),
# g2-b17 (0,5), g2-b08 (0,15) und g2-b25 (0,3), beide Seeds: Brier gegen den reinen Ausgang je Runde und gesamt
# (tools/checkpoint_val_eval.py, Block round_brier) auf zwei Dateimengen derselben Klasse selfplay_g1-b58-policy_*:
#   data/train_val_brier_g2_val.txt    die 40 Val-Dateien der Laeufe
#   data/train_val_brier_g2_train.txt  40 fest gezogene Trainingsdateien aus dem Rest des Val-Pools
# (beide aus tools/build_train_val_brier_file_sets.py, Belege in evaluations/artifacts/train_val_brier_file_sets.json).
# Umgebung: tools/chains/entity_g2_train_val_brier_env.json (Umgebung der Trainingslaeufe, ohne epoch_history).
# Die Val-Menge laeuft OHNE --allow-build: ihr Cache ist der Val-Cache der Trainings; fehlt er, stimmt Liste oder
# Umgebung nicht, und die Kette haelt an. Die Trainingsmenge hat keinen Cache und baut ihn beim ersten Aufruf
# (--allow-build, seriell, 40 Dateien). Danach die Auswertung tools/probes/train_val_brier_readout.py.
# Vorhandene Artefakte werden uebersprungen (Wiederaufnahme nach Abbruch); -Force rechnet neu.
# Laeuft EXKLUSIV (GPU und CPU), erst nach tools/chains/entity_g2_lambda_sweep_select.ps1.
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:  & .\tools\chains\entity_g2_train_val_brier.ps1
param([int[]]$Seeds = @(1, 2), [string[]]$Arms = @("g2-b27", "g2-b18", "g2-b17", "g2-b08", "g2-b25"),
      [int[]]$Epochs = @(1, 2, 3, 4, 5, 6, 7, 8), [switch]$Force)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$envFile = "tools/chains/entity_g2_train_val_brier_env.json"
$sets = @(@{ tag = "val"; list = "data/train_val_brier_g2_val.txt"; build = $false },
          @{ tag = "train"; list = "data/train_val_brier_g2_train.txt"; build = $true })
foreach ($f in @($envFile, $sets[0].list, $sets[1].list)) { if (-not (Test-Path $f)) { throw "fehlt: $f" } }
# Vorab alle Checkpoints pruefen: ein fehlender Stand soll die Kette vor dem ersten Lauf anhalten, nicht mittendrin.
$missing = @()
foreach ($seed in $Seeds) { foreach ($arm in $Arms) { foreach ($e in $Epochs) {
    $c = "models/alphazero_$($arm)s$($seed)_p_ep$e.pth"
    if (-not (Test-Path $c)) { $missing += $c }
} } }
if ($missing.Count -gt 0) { throw "fehlende Checkpoints ($($missing.Count)): $($missing -join ', ')" }

$chainStart = Get-Date
$total = $Seeds.Count * $Arms.Count * $sets.Count
$done = 0
foreach ($seed in $Seeds) {
    foreach ($arm in $Arms) {
        $v = "$($arm)s$seed"
        $ckpts = $Epochs | ForEach-Object { "models/alphazero_$($v)_p_ep$_.pth" }
        foreach ($s in $sets) {
            $done += 1
            $out = "evaluations/artifacts/train_val_brier_$($v)_$($s.tag).json"
            if ((Test-Path $out) -and -not $Force) {
                Write-Host "=== $(Get-Date -Format s) [$done/$total] $v $($s.tag): Artefakt liegt vor, uebersprungen"
                continue
            }
            Write-Host ("=== {0} [{1}/{2}] {3} auf {4} ({5:N0} s seit Start)" -f (Get-Date -Format s), $done, $total, $v, $s.list, ((Get-Date) - $chainStart).TotalSeconds)
            $extra = @()
            if ($s.build) { $extra += "--allow-build" }
            python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints @ckpts --val-list $s.list --train-manifest $envFile --no-sublists --device cuda @extra --out $out
            if ($LASTEXITCODE -ne 0) { throw "checkpoint_val_eval $v $($s.tag) fehlgeschlagen ($LASTEXITCODE); Kette haelt an (nicht reparieren, melden)" }
        }
    }
}
Write-Host "=== $(Get-Date -Format s) Auswertung nach der Leseregel"
python -X utf8 -u tools/probes/train_val_brier_readout.py --seeds @Seeds --epochs @Epochs --chain-wall-s ([int]((Get-Date) - $chainStart).TotalSeconds) --out evaluations/artifacts/train_val_brier_readout.json
$code = $LASTEXITCODE
if ($code -ne 0) { throw "Auswertung fehlgeschlagen oder Pruefung rot ($code)" }
Write-Host ("=== {0} Train/Val-Brier-Test fertig, {1:N0} s gesamt" -f (Get-Date -Format s), ((Get-Date) - $chainStart).TotalSeconds)
