# Rueckblick zum Generationswechsel g3 -> g4 (evaluations/PREREG_entity_g4_experiment_plan.md par.11d Nr. 8; Skill
# mosaic-generation-turnover Schritt 1b Nr. 6): hat das g3-Training die Luecke Suche gegen Netz aufgenommen?
# KL(Suchpolicy || Prior) auf dem g3-Val-Satz (data/window_entity_g3_val.txt, nicht trainiert), Klassen g2-b90s1-policy und
# g2-b90s2-policy (Weg C, Policy-Ziele). Prior des g3-Erzeugers g2-b87sN (die Luecke) gegen den g4-Erzeuger g3-b31sN (was
# nach dem Training bleibt). Vorbild tools/chains/entity_g3_absorption.ps1. Die Trainings-Manifeste liefern Umgebung und
# Rezept des Val-Caches (g3-b31: Formel 2).
# Laeuft auf cuda; neben einem CPU-Lauf zulaessig (CLAUDE.md), Laufzeiten dann GEBREMST.
# Aufruf aus dem Projektordner: pwsh -NoProfile -File tools/chains/entity_g4_absorption.ps1
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$status = "logs/g4_absorption.status"
New-Item -ItemType Directory -Force logs | Out-Null
$runs = @(
    @("g2-b87s1", "models/alphazero_g2-b87s1.pth", "models/manifest_train_g2-b25s1_p_20261203_163844.json"),
    @("g2-b87s2", "models/alphazero_g2-b87s2.pth", "models/manifest_train_g2-b25s2_p_20261203_172323.json"),
    @("g3-b31s1", "models/alphazero_g3-b31s1.pth", "models/manifest_train_g3-b31s1_p_20261220_031329.json"),
    @("g3-b31s2", "models/alphazero_g3-b31s2.pth", "models/manifest_train_g3-b31s2_p_20261220_052903.json")
)
foreach ($r in $runs) { foreach ($f in @($r[1], $r[2])) { if (-not (Test-Path $f)) { Write-Host "ABBRUCH: fehlt $f"; exit 2 } }
    if (Test-Path "evaluations/artifacts/g4_absorption_$($r[0]).json") { Write-Host "ABBRUCH: Artefakt $($r[0]) liegt schon"; exit 2 } }
$t0 = Get-Date
foreach ($r in $runs) {
    $name = $r[0]
    "laeuft $name seit $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start $name ==="
    python -X utf8 -u tools/probes/net_search_divergence.py --checkpoint $r[1] --train-manifest $r[2] --val-list data/window_entity_g3_val.txt --classes g2-b90s1-policy g2-b90s2-policy --class-prefix selfplay_ --margin-leaf-mode eu --device cuda --allow-build --out "evaluations/artifacts/g4_absorption_$name.json"
    if ($LASTEXITCODE -ne 0) { "FEHLER $name $LASTEXITCODE $(Get-Date -Format s)" | Set-Content $status; Write-Host "$name endete mit Code $LASTEXITCODE"; exit $LASTEXITCODE }
}
"fertig $(Get-Date -Format s) wanduhr_s $([math]::Round(((Get-Date) - $t0).TotalSeconds, 1))" | Set-Content $status
Write-Host "=== Aufnahme-Pruefung fertig ==="
