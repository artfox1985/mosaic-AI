# Stufe 1 der Entity-Prereg (evaluations/PREREG_entity_attention_architecture.md par.6.2):
# Seeds 3-6, je Seed erst fs_2d, dann fs_entity, nacheinander auf der GPU.
# Wiederaufnehmbar: ein Lauf mit fertigem _brierbest.onnx wird uebersprungen, ein Lauf mit
# _resume.pth wird per --resume fortgesetzt. Bricht beim ersten Fehler ab, damit kein Arm
# ohne Partner bleibt. Aufruf aus dem Repo-Wurzelverzeichnis:
#   powershell -ExecutionPolicy Bypass -File tools/chains/entity_stage1_seeds_3_6.ps1
foreach ($s in 3, 4, 5, 6) {
    foreach ($a in 'fs_2d', 'fs_entity') {
        $name = "entity-s1-$a-seed$s"
        if (Test-Path "models/alphazero_${name}_brierbest.onnx") {
            Write-Host "=== $name fertig, uebersprungen ==="
            continue
        }
        $extra = @()
        if (Test-Path "models/alphazero_${name}_resume.pth") { $extra = @('--resume') }
        Write-Host "=== Start $name $extra $(Get-Date -Format s) ==="
        python -X utf8 -u train.py --recipe models/entity_stage1.recipe.json --class $a --name $name --seed $s @extra
        if ($LASTEXITCODE -ne 0) { Write-Host "ABBRUCH bei $name (Exit $LASTEXITCODE)"; exit 1 }
    }
}
Write-Host "=== Kette fertig $(Get-Date -Format s) ==="
