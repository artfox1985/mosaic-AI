# DAgger-Nachschub r1b (evaluations/PREREG_entity_net_tiling.md par.4i-h-4 Punkt 3g; Nutzer 2026-12-17: "alternativ
# koennen wir auch mehr partien einplanen wenn die erfolgsschancen dadurch steigen"): je Seed 1.000 weitere Partien
# Schueler g3-b20sN gegen Lehrer-Relabel g3-b18sN, Rezept models/entity_g3_dagger_r1.recipe.json Klassen s1b / s2b
# (gleiche Erzeugungsform wie s1/s2 der Runde 1, HAUPTMASCHINE, 14 Threads, Seeds 20291000-20291999 / 20292000-20292999).
# Wartet, bis die CPU frei ist: Arena D3 t94 fertig (logs/d3_arena_s2.status "fertig" oder FEHLER) und kein
# paired_gating/self_play-Prozess. Dann s1b, danach s2b, nacheinander.
# Statusdatei: logs/g3_dagger_r1b_gen.status. Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   pwsh -NoProfile -File tools/chains/entity_g3_dagger_r1b_gen.ps1 [-DryRun]
param([switch]$DryRun)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$status = "logs/g3_dagger_r1b_gen.status"
$recipe = "models/entity_g3_dagger_r1.recipe.json"
function Set-Status([string]$s) { "$s $(Get-Date -Format s)" | Set-Content $status -Encoding utf8; Write-Host "=== $s $(Get-Date -Format s)" }
function Fail([string]$why, [int]$code = 1) { if (-not $DryRun) { Set-Status "FEHLER $code $why" }; Write-Host "FEHLER: $why"; exit $code }

$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" 2 }
foreach ($f in @($recipe, "models/g3-b20s1-st.spec.json", "models/g3-b20s2-st.spec.json",
                 "models/alphazero_g3-b20s1_leafeu.onnx", "models/alphazero_g3-b20s2_leafeu.onnx",
                 "models/alphazero_g3-b18s1_leafeu.onnx", "models/alphazero_g3-b18s2_leafeu.onnx")) {
    if (-not (Test-Path $f)) { Fail "fehlt: $f" 2 }
}
foreach ($v in @("g3-b20s1-dagger-r1b", "g3-b20s2-dagger-r1b")) {
    $have = @(Get-ChildItem data -Filter "selfplay_$($v)_*.pkl" -ErrorAction SilentlyContinue)
    if ($have.Count -gt 0) { Fail "liegt schon: $($have.Count) Dateien selfplay_$($v)_*" 2 }
}
$classes = @("s1b", "s2b")
if ($DryRun) {
    foreach ($c in $classes) { Write-Host "[DryRun] python -X utf8 -u self_play.py --recipe $recipe --class $c" }
    exit 0
}

Set-Status "wartet auf Ende der Arena t94 und freie CPU"
while ($true) {
    $arena = if (Test-Path "logs/d3_arena_s2.status") { (Get-Content "logs/d3_arena_s2.status" -Raw) } else { "" }
    $busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|self_play\.py' })
    if ($arena -match '^(fertig|FEHLER)' -and $busy.Count -eq 0) { break }
    Start-Sleep -Seconds 60
}
$t0 = Get-Date
foreach ($c in $classes) {
    Set-Status "laeuft $c"
    & python -X utf8 -u self_play.py --recipe $recipe --class $c
    if ($LASTEXITCODE -ne 0) { Fail "self_play $c endete mit Code $LASTEXITCODE" $LASTEXITCODE }
}
Set-Status "fertig wanduhr_s $([int]((Get-Date) - $t0).TotalSeconds)"
