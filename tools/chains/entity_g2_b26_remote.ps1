# Zweite Maschine: g2-b26 = Verfahren von g2-b10 auf dem g2-b25-Checkpoint der Policy-val-besten Epoche
# (PREREG_entity_g2_window.md par.5b, Zeile g2-b26; PREREG_entity_g2_value_head_retrain.md, Absaetze "Kopplung mit g2-b10", "Schranke Rueckrichtung",
# "Umgebung von A1 und b26 auf g2-b25", "2x2-Diagnose"; Anleitung tools/chains/entity_g2_b25_remote.md Schritt 3b).
# Muster tools/chains/entity_g2_b10s1.ps1, mit drei Unterschieden:
#  - Basis ist der b25-Checkpoint der Epoche mit der KLEINSTEN policy_val_loss (wie entity_g2_b25_followup.ps1);
#    ohne -Epoch liest das Skript sie aus dem Trainings-Manifest von g2-b25sN und meldet den Kopplungsfall;
#  - Umgebung wie A1 von g2-b25 TATSAECHLICH lief (round_block_posttrain_g2-b25sN.json: train_manifest = eigenes
#    b25-Manifest, Rezept entity_g2_b25, Val-Cache .cache_fc527bedb0b2.h5): Rezept entity_g2_b25 und KEIN
#    --train-manifest (die Sonde nimmt dann das juengste Manifest von g2-b25sN), nicht das b01-Manifest;
#  - Offline-Vergleich gegen das A1-Netz g2-b25sN (aus der Folgekette), KEINE Arena: die startet erst nach
#    Ruecksprache mit der Hauptsitzung. Die Spec g2-b26sN.spec.json wird fuer diese Arena schon angelegt.
# Voraussetzung: die Folgekette von g2-b25sN ist durch (models/alphazero_g2-b25sN.pth liegt vor).
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:  & .\tools\chains\entity_g2_b26_remote.ps1 -Seed 1
param([Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed, [int]$Epoch = 0)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
function Assert-Ok($what) { if ($LASTEXITCODE -ne 0) { throw "$what fehlgeschlagen ($LASTEXITCODE)" } }
$b25 = "g2-b25s$Seed"
$v = "g2-b26s$Seed"

# Epochenwahl und Kopplungsfall aus der epoch_history von g2-b25sN
$man = Get-ChildItem "models/manifest_train_$($b25)_p_*.json" | Sort-Object LastWriteTime | Select-Object -Last 1
if (-not $man) { throw "kein Trainings-Manifest fuer $($b25)_p" }
$eh = (Get-Content $man.FullName -Raw -Encoding utf8 | ConvertFrom-Json).epoch_history
foreach ($e in $eh) { Write-Host ("  Epoche {0}: policy_val {1:N4}  brier {2:N4}" -f $e.epoch, [double]$e.policy_val_loss, [double]$e.value_val_brier) }
$polBest = $eh | Sort-Object { [double]$_.policy_val_loss } | Select-Object -First 1
$brierBest = $eh | Sort-Object { [double]$_.value_val_brier } | Select-Object -First 1
if ($Epoch -le 0) { $Epoch = [int]$polBest.epoch }
Write-Host "Manifest $($man.Name): Policy-Minimum Epoche $($polBest.epoch), Brier-Minimum Epoche $($brierBest.epoch); b26 laeuft auf Epoche $Epoch"
if ([int]$polBest.epoch -gt [int]$brierBest.epoch) { Write-Host "Fall: Kopplung (Policy-Minimum spaeter als Brier-Minimum)" }
elseif ([int]$polBest.epoch -eq [int]$brierBest.epoch) { Write-Host "Fall: beide Minima in derselben Epoche (b26 laeuft trotzdem als 2x2-Zelle)" }
else { Write-Host "Fall: RUECKRICHTUNG (Policy-Minimum vor Brier-Minimum): b26 laeuft als 2x2-Zelle, Interaktion dieses Seeds nur Hinweis (par.5b Schranke Nr. 4); beide Epochen und epoch_history mit zurueckmelden" }

$ckpt = "models/alphazero_$($b25)_p_ep$Epoch.pth"
if (-not (Test-Path $ckpt)) { throw "fehlt: $ckpt" }
if (-not (Test-Path "models/alphazero_$b25.pth")) { throw "fehlt: models/alphazero_$b25.pth (erst die Folgekette entity_g2_b25_followup.ps1 -Seed $Seed)" }
if (-not (Test-Path "data/.cache_fc527bedb0b2.h5")) { throw "fehlt: data/.cache_fc527bedb0b2.h5 (Val-Cache, den A1 von g2-b25 gebaut hat)" }
if (-not (Test-Path "models/$v.spec.json")) { Copy-Item "models/$b25.spec.json" "models/$v.spec.json" }

Write-Host "=== $(Get-Date -Format s) Bau $v auf $ckpt, Umgebung $($man.Name) (wie A1 von $b25)"
python -X utf8 -u tools/probes/round_block_probe.py --checkpoint $ckpt --recipe models/entity_g2_b25.recipe.json --recipe-class base --train-list data/window_entity_g2_train.txt --val-list data/window_entity_g1_k12_val.txt --retrain-main-head --main-head-init checkpoint --seed $Seed --out "evaluations/artifacts/round_block_probe_$v.json" --save-checkpoint "models/alphazero_$v.pth" --save-version $v --device cuda
Assert-Ok "Sonde (bei Abbruch NICHT reparieren, Log melden)"
python -X utf8 export_onnx.py --version $v --margin-leaf-mode eu
Assert-Ok "Export"
python -X utf8 -u tools/probes/entity_native_margin_parity.py --checkpoints "models/alphazero_$v.pth" --out "evaluations/artifacts/entity_native_margin_parity_$v.json"
Assert-Ok "Paritaet"

Write-Host "=== $(Get-Date -Format s) Offline-Vergleich gegen das A1-Netz $b25"
$eval = "evaluations/artifacts/b26s$($Seed)_vs_a1_tessa_eval.json"
python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints "models/alphazero_$b25.pth" "models/alphazero_$v.pth" --val-list data/window_entity_g1_k12_val.txt --train-manifest tools/chains/entity_g2_tessa_val_eval_env.json --device cuda --out $eval
Assert-Ok "Val-Auswertung"
python -X utf8 tools/probes/dose_curve_pairs.py --artifact $eval --check-half --pairs "$($b25):$v" --out "evaluations/artifacts/b26s$($Seed)_vs_a1_pairs_checkhalf.json"
Assert-Ok "Paare Pruefhaelfte"
python -X utf8 tools/probes/dose_curve_pairs.py --artifact $eval --pairs "$($b25):$v" --out "evaluations/artifacts/b26s$($Seed)_vs_a1_pairs_all.json"
Assert-Ok "Paare alle"
Write-Host "=== $(Get-Date -Format s) Kette $v fertig (Arena erst nach Ruecksprache)"
