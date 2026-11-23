# Stufe 2 der Entity-Prereg (evaluations/PREREG_entity_attention_architecture.md par.6.3, par.9):
# gepaarte Arena fs_entity (Seed 5, _best) gegen fs_2d (Seed 2, _best), 400 Sims, Spec von Tessa
# auf beiden Seiten, feste Laenge 200 Paare je Arena-Seed, Blockgroesse 5, ohne Champion-Uebernahme.
# Wiederaufnehmbar ueber --resume (Zwischenstand <out>.partial.json nach jedem Block).
# Aufruf aus dem Repo-Wurzelverzeichnis:
#   powershell -ExecutionPolicy Bypass -File tools/chains/entity_stage2_arena.ps1
foreach ($seed in 20265001, 20265002) {
    $out = "evaluations/artifacts/entity_stage2_arena_seed$seed.json"
    if (Test-Path $out) { Write-Host "=== Seed $seed fertig, uebersprungen ==="; continue }
    Write-Host "=== Start Arena-Seed $seed $(Get-Date -Format s) ==="
    python -X utf8 -u tools/paired_gating.py `
        --model-a models/alphazero_entity-s1-fs_entity-seed5_best.onnx --name-a entity-s1-fs_entity-seed5_best `
        --model-b models/alphazero_entity-s1-fs_2d-seed2_best.onnx --name-b entity-s1-fs_2d-seed2_best `
        --spec-a models/v35-b16_brierbest.spec.json --spec-b models/v35-b16_brierbest.spec.json `
        --sims 400 --block-size 5 --max-pairs 200 --fixed-length --no-promote-winner --log-games `
        --seed $seed --out $out --resume
    if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH bei Seed $seed (Exit $LASTEXITCODE)"; exit 1 }
}
Write-Host "=== Arena fertig $(Get-Date -Format s) ==="
