# Zweite Maschine: g2-b28 = g2-b25 am Checkpoint der Epoche 2 mit A1 nachtrainiert, danach Arena gegen g2-b01
# (PREREG_entity_g2_window.md par.5b, Zeile g2-b28; PREREG_entity_g2_carrier_mask_arena.md par.4, Absatz "Arena g2-b28 gegen g2-b01"; Anleitung
# tools/chains/entity_g2_b28_remote.md). Frage: traegt der Wegfall der Traeger-Maske ALLEIN, an einem Stand ohne
# Wertverlust? Kein Rumpf-Training.
# Muster: A1 wie tools/chains/entity_g2_b25_followup.ps1, aber in der Umgebung, in der A1 von g2-b25 TATSAECHLICH lief
# (Rezept entity_g2_b25, kein --train-manifest, Val-Cache .cache_fc527bedb0b2.h5; siehe entity_g2_b26_remote.ps1);
# Arena wie die 2x2-Arenen, aber feste 200 Paare ohne SPRT-Stopp (--fixed-length).
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   & .\tools\chains\entity_g2_b28_remote.ps1 -Seed 1            (Bau, Offline-Vergleich, Arena)
#   & .\tools\chains\entity_g2_b28_remote.ps1 -Seed 1 -NoArena   (nur Bau und Offline-Vergleich)
#   & .\tools\chains\entity_g2_b28_remote.ps1 -Seed 1 -ArenaOnly (Netz liegt schon vor)
#   & .\tools\chains\entity_g2_b28_remote.ps1 -Seed 3 -NoArena -NoOffline
#     (dritter Seed, PREREG_entity_round_result_heads.md par.12: nur A1, Export, Paritaet; ein g2-b01s3 gibt es nicht)
param([Parameter(Mandatory = $true)][ValidateSet(1, 2, 3)][int]$Seed, [int]$Epoch = 2, [int]$Threads = 14,
      [switch]$NoArena, [switch]$ArenaOnly, [switch]$NoOffline)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
function Assert-Ok($what) { if ($LASTEXITCODE -ne 0) { throw "$what fehlgeschlagen ($LASTEXITCODE)" } }
$b01 = "g2-b01s$Seed"
$b25 = "g2-b25s$Seed"
$v = "g2-b28s$Seed"
$arenaSeed = 20263101

if (-not $ArenaOnly) {
    $man = Get-ChildItem "models/manifest_train_$($b25)_p_*.json" | Sort-Object LastWriteTime | Select-Object -Last 1
    if (-not $man) { throw "kein Trainings-Manifest fuer $($b25)_p" }
    $eh = (Get-Content $man.FullName -Raw -Encoding utf8 | ConvertFrom-Json).epoch_history
    foreach ($e in $eh) { Write-Host ("  Epoche {0}: policy_val {1:N4}  brier {2:N5}" -f $e.epoch, [double]$e.policy_val_loss, [double]$e.value_val_brier) }
    Write-Host "Manifest $($man.Name): g2-b28 laeuft auf Epoche $Epoch"

    $ckpt = "models/alphazero_$($b25)_p_ep$Epoch.pth"
    if (-not (Test-Path $ckpt)) { throw "fehlt: $ckpt (NICHT neu trainieren, melden; Ersatz laut Prereg waere g2-b20s$Seed)" }
    if (-not (Test-Path "data/.cache_fc527bedb0b2.h5")) { throw "fehlt: data/.cache_fc527bedb0b2.h5 (Val-Cache, den A1 von g2-b25 gebaut hat)" }
    if (-not $NoOffline) { foreach ($f in @("models/alphazero_$b01.pth", "models/alphazero_$b25.pth")) { if (-not (Test-Path $f)) { throw "fehlt: $f (Offline-Vergleich)" } } }
    if (-not (Test-Path "models/$b25.spec.json")) { throw "fehlt: models/$b25.spec.json" }
    if (-not (Test-Path "models/$v.spec.json")) { Copy-Item "models/$b25.spec.json" "models/$v.spec.json" }

    Write-Host "=== $(Get-Date -Format s) Start A1 $ckpt -> $v"
    python -X utf8 -u tools/probes/round_block_probe.py --checkpoint $ckpt --recipe models/entity_g2_b25.recipe.json --recipe-class base --train-list data/window_entity_g2_train.txt --val-list data/window_entity_g1_k12_val.txt --out "evaluations/artifacts/round_block_posttrain_$v.json" --save-checkpoint "models/alphazero_$v.pth" --save-version $v --device cuda
    Assert-Ok "A1 (bei Abbruch NICHT reparieren, Log melden)"
    python -X utf8 export_onnx.py --version $v --margin-leaf-mode eu
    Assert-Ok "Export"
    python -X utf8 -u tools/probes/entity_native_margin_parity.py --checkpoints "models/alphazero_$v.pth" --out "evaluations/artifacts/entity_native_margin_parity_$v.json"
    Assert-Ok "Paritaet"

    if ($NoOffline) { Write-Host "=== $(Get-Date -Format s) Bau $v fertig (Offline-Vergleich uebersprungen, -NoOffline)"; exit 0 }
    Write-Host "=== $(Get-Date -Format s) Offline-Vergleich gegen die A1-Netze $b01 und $b25 (Tessa-Val-Satz)"
    $eval = "evaluations/artifacts/b28s$($Seed)_vs_b01_b25_tessa_eval.json"
    python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints "models/alphazero_$b01.pth" "models/alphazero_$b25.pth" "models/alphazero_$v.pth" --val-list data/window_entity_g1_k12_val.txt --train-manifest tools/chains/entity_g2_tessa_val_eval_env.json --device cuda --out $eval
    Assert-Ok "Val-Auswertung"
    foreach ($ref in @($b01, $b25)) {
        $tag = $ref.Substring(3, 3)
        python -X utf8 tools/probes/dose_curve_pairs.py --artifact $eval --check-half --pairs "$($ref):$v" --out "evaluations/artifacts/b28s$($Seed)_vs_$($tag)_pairs_checkhalf.json"
        Assert-Ok "Paare Pruefhaelfte gegen $ref"
        python -X utf8 tools/probes/dose_curve_pairs.py --artifact $eval --pairs "$($ref):$v" --out "evaluations/artifacts/b28s$($Seed)_vs_$($tag)_pairs_all.json"
        Assert-Ok "Paare alle gegen $ref"
    }
    Write-Host "=== $(Get-Date -Format s) Bau $v fertig"
}

if ($NoArena) { Write-Host "Arena uebersprungen (-NoArena)"; exit 0 }

foreach ($f in @("models/alphazero_$($b01)_leafeu.onnx", "models/alphazero_$($v)_leafeu.onnx", "models/$b01.spec.json", "models/$v.spec.json")) {
    if (-not (Test-Path $f)) { throw "fehlt: $f" }
}
$out = "evaluations/artifacts/paired_$($b01)_vs_$($v)_s$($arenaSeed)_fixed200.json"
$env:MOSAIC_ENTITY_NATIVE = "1"
Write-Host "=== $(Get-Date -Format s) Start Arena $b01 gegen $v, Seed $arenaSeed, feste 200 Paare, $Threads Threads"
python -X utf8 -u tools/paired_gating.py --model-a "models/alphazero_$($b01)_leafeu.onnx" --model-b "models/alphazero_$($v)_leafeu.onnx" --name-a $b01 --name-b $v --spec-a "models/$b01.spec.json" --spec-b "models/$v.spec.json" --sims 400 --c-puct 1.5 --block-size 5 --max-pairs 200 --fixed-length --h1 0.65 --seed $arenaSeed --threads $Threads --log-games --out $out
Assert-Ok "Arena (Fortsetzung: derselbe Befehl mit --resume)"
python -X utf8 -u tools/probes/arena_column_probe.py --artifact $out --out "evaluations/artifacts/arena_columns_b28s$($Seed)_s$arenaSeed.json"
Assert-Ok "Spalten-Kennzahlen"
python -X utf8 -u tools/plate_points_from_arena.py $out --block 5 --out "evaluations/artifacts/plate_points_b28s$($Seed)_s$arenaSeed.json"
Assert-Ok "Plattenpunkte"
Write-Host "=== $(Get-Date -Format s) Kette $v fertig"
