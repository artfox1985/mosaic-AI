# Pruefspiele zur Promotion von g4-b20s2 ohne Huelle (evaluations/PREREG_entity_g4_experiment_plan.md par.12s), nacheinander:
#   t151 ohne Suche gegen Tessa ohne Suche (PREREG_difficulty_levels.md par.15) | t164 gegen g3-b31s1 (Champion-1), 200 Paare
#   t165 Anker hv1_anchor_seg2, 50 Partien | t166 eingefrorene Tessa v35-b16 (Champion-2), 400 Partien
#   t167/t168 Huelle 0 gegen 0,5 an g4-b20 (Zelle s6 in entity_g4_cell_arena.ps1)
# Fertige Artefakte werden uebersprungen. Status logs/entity_g4_promotion.status. Start im Terminal-Tab, ohne Pipe und Umleitung:
#   pwsh -NoProfile -File tools/chains/entity_g4_promotion.ps1 [-WaitFor <status>] [-DryRun]
param([string]$WaitFor = "", [int]$Threads = 14, [int]$Workers = 10, [switch]$DryRun)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$status = "logs/entity_g4_promotion.status"
function Set-Status([string]$s) { if (-not $DryRun) { $s | Set-Content $status }; Write-Host "=== $(Get-Date -Format s) $s" }
function Fail([string]$why) { Set-Status "FEHLER $(Get-Date -Format s) $why"; exit 1 }
if (@(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" }).Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell" }
$champ = "models/frozen_champions/g4-b20s2"; $prev = "models/frozen_champions/g3-b31s1"
foreach ($f in @("$champ/model.onnx", "$champ/spec.json", "$prev/model.onnx", "$prev/spec.json")) { if (-not (Test-Path $f)) { Fail "fehlt: $f" } }
if ($WaitFor -and -not $DryRun) {
    Set-Status "wartet auf $WaitFor seit $(Get-Date -Format s)"
    while ($true) {
        $s = if (Test-Path $WaitFor) { (Get-Content $WaitFor -Raw).Trim() } else { "" }
        if ($s -like "fertig*") { break }
        if ($s -like "FEHLER*") { Fail "Vorlauf $WaitFor endete mit Fehler: $s" }
        Start-Sleep -Seconds 30
    }
}
$env:MOSAIC_ENTITY_NATIVE = "1"
$t0 = Get-Date
$art = "evaluations/artifacts/g4_promotion"
function Get-PairedSeeds([int]$first, [int]$n) { (0..($n - 1) | ForEach-Object { "$($first + $_)"; "$($first + $_)" }) -join "," }
function Invoke-Python([string]$tag, [string]$out, [string[]]$pyArgs) {
    if (Test-Path $out) { Write-Host "=== $tag liegt schon: $out"; return }
    if ($DryRun) { Write-Host "DRY-RUN ${tag}: python $(($pyArgs -join ' ') -replace '(\d{8},){8,}', '<Seeds>,') --out $out"; return }
    Set-Status "laeuft $tag seit $(Get-Date -Format s)"
    & python @pyArgs --out $out
    if ($LASTEXITCODE -ne 0) { Fail "$tag endete mit Code $LASTEXITCODE" }
}
$shell = (Get-Process -Id $PID).Path
function Invoke-Chain([string]$tag, [string]$pattern, [string[]]$call) {
    if (@(Get-ChildItem $pattern -ErrorAction SilentlyContinue).Count -gt 0) { Write-Host "=== $tag liegt schon"; return }
    if ($DryRun) { $call += "-DryRun" } else { Set-Status "laeuft $tag seit $(Get-Date -Format s)" }
    & $shell -NoProfile -File @call
    if ($LASTEXITCODE -ne 0) { Fail "$tag endete mit Code $LASTEXITCODE" }
}
Invoke-Chain "t151" "evaluations/artifacts/level_nosearch_t151_*_fixed200.json" @("tools/chains/level_nosearch_arena.ps1", "-Edge", "champion", "-Net", "g4-b20s2-env00", "-Model", "$champ/model.onnx", "-Spec", "$champ/spec.json", "-Threads", "$Threads")
Invoke-Python "t164" "$($art)_t164_p2_g4-b20s2-env00_vs_g3-b31s1_s20261510_fixed200.json" @("-X", "utf8", "-u", "tools/paired_gating.py", "--model-a", "$champ/model.onnx", "--model-b", "$prev/model.onnx",
    "--name-a", "g4-b20s2-env00", "--name-b", "g3-b31s1_S", "--spec-a", "$champ/spec.json", "--spec-b", "$prev/spec.json", "--max-pairs", "200", "--fixed-length", "--sims", "400", "--c-puct", "1.5",
    "--block-size", "5", "--h1", "0.65", "--seed", "20261510", "--threads", "$Threads", "--board-calls", "sequential", "--log-games", "--no-promote-winner")
$refArgs = @("-X", "utf8", "-u", "tools/frozen_referee_match.py", "--model-a", "$champ/model.onnx", "--spec-a", "$champ/spec.json", "--sims-a", "400", "--c-puct-a", "1.5",
    "--force-cross-era", "--start-rule", "paired", "--workers", "$Workers")
Invoke-Python "t165" "$($art)_t165_g4-b20s2-env00_vs_hv1_anchor_seg2_s20265101.json" ($refArgs + @("--artifact-dir", "models/frozen_heuristics/hv1_anchor_seg2", "--sims-worker", "150", "--c-puct-worker", "0.3",
    "--n-games", "50", "--seeds", (Get-PairedSeeds 20265101 25)))
Invoke-Python "t166" "$($art)_t166_g4-b20s2-env00_vs_v35-b16_frozen_s20267501.json" ($refArgs + @("--artifact-dir", "models/frozen_champions/v35-b16", "--sims-worker", "400",
    "--n-games", "400", "--seeds", (Get-PairedSeeds 20267501 200)))
foreach ($s in 1, 2) { Invoke-Chain "t$(166 + $s)" "evaluations/artifacts/g4_s6_t$(166 + $s)_*_fixed200.json" @("tools/chains/entity_g4_cell_arena.ps1", "-Cell", "s6", "-Seed", "$s", "-Threads", "$Threads") }
Set-Status "fertig $(Get-Date -Format s) wanduhr_s $([int]((Get-Date) - $t0).TotalSeconds)"
