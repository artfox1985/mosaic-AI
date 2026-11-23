# Erste Generation der Entity-Linie (evaluations/PREREG_ppo_entity_training.md par.2a):
# 1. wartet, bis die Diagnose-Arena gegen Tessa fertig ist (Exklusivitaet: Blockbau ist CPU-Volllast),
# 2. baut die Datei-Bloecke der 400 Tessa-Dateien und fuegt den Monolithen des Trainingsanteils
#    zusammen (Schluessel 9aefa77e09bb laut tools/window_train_split.py),
# 3. trainiert nach models/entity_gen1_train.recipe.json (GPU).
# Wiederaufnehmbar: vorhandene Bloecke und ein vorhandener Monolith werden nicht neu gebaut.
# Aufruf aus dem Repo-Wurzelverzeichnis:
#   powershell -ExecutionPolicy Bypass -File tools/chains/entity_gen1_train.ps1
$arena = "evaluations/artifacts/entity_vs_tessa_arena_seed20265302.json"
while (-not (Test-Path $arena)) {
    Write-Host "warte auf Arena-Ende ($arena) $(Get-Date -Format s)"
    Start-Sleep -Seconds 120
}
$env:MOSAIC_CARRIER_MANIFEST = "policy_carrier_manifest_entity_gen1.json"
$env:MOSAIC_DATA_EXCLUDE = "selfplay_v29-b11-probe_|selfplay_depth|selfplay_s4states|selfplay_tor2a|selfplay_probe-|selfplay_x35|selfplay_x35e2"
$env:MOSAIC_FEATURES_FROM_RUST = "1"
$env:MOSAIC_IGNORE_POLICY_TARGET_VALID = "1"
$env:MOSAIC_MASK_DICE_PHASE_VALUE = "1"
$env:MOSAIC_VAL_POOL = "^selfplay_v34-b01-(policy|policy-s400|policy-dice-v2-r1-s400|value-deviate-s400|value-excursion-s400)_"
$data = (Resolve-Path data).Path
$mono = Join-Path $data ".cache_9aefa77e09bb.h5"
if (-not (Test-Path $mono)) {
    Write-Host "=== Bloecke und Monolith $(Get-Date -Format s) ==="
    python -X utf8 -u tools/build_cache_incremental.py --data-dir $data --encoder 2d `
        --value-target-variant nortv --workers 6 --file-list data/window_entity_gen1_train.txt --merge-out $mono
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Cache (Exit $LASTEXITCODE)"; exit 1 }
}
Write-Host "=== Training entity-g1 $(Get-Date -Format s) ==="
python -X utf8 -u train.py --recipe models/entity_gen1_train.recipe.json --class gen1 --name entity-g1 --seed 1
if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH Training (Exit $LASTEXITCODE)"; exit 1 }
Write-Host "=== fertig $(Get-Date -Format s) ==="
