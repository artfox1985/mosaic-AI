# Schwierigkeitsstufen: Kanten zwischen Gegnern OHNE Suche (evaluations/PREREG_difficulty_levels.md par.15; Nutzer 2026-12-26).
#   -Edge heuristic : Tessa ohne Suche (Seite A) gegen die Heuristik hv1_anchor_seg2 @150 (Seite B, eigenes Wheel), Tag t150
#   -Edge champion  : Champion g4 ohne Suche (Seite A) gegen Tessa ohne Suche (Seite B), Tag t151; braucht -Net, -Model, -Spec
#                     Vorablauf vor der Champion-Wahl: zusaetzlich -Tag t152 -ArenaSeed 20261499 (par.17)
#   -Edge fewsims   : -Net mit einem Viertel der Suche (@100, alle Budgets der Spec durch 4) gegen Tessa MIT Suche @400, Tag t153,
#                     Arena-Seed 20265501 (par.19); braucht -Net, -Model, -Spec
#                     andere Suchmenge: -Sims 25 -Tag t154 -ArenaSeed 20266701 (par.20; Teiler 400 / Sims)
#                     -SelfPlay: Gegner ist dasselbe Netz mit voller Suche (-Spec, @400) statt Tessa (par.21)
# "Ohne Suche" = Spec-Feld prior_only_rounds [1..5]: im Drafting und in der Startsetzung der wahrscheinlichste Zug des Netzes,
# das Tiling bleibt wie in der Spec der Seite. Je 400 Partien (200 Paare), jede Seite beginnt gleich oft.
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   pwsh -NoProfile -File tools/chains/level_nosearch_arena.ps1 -Edge heuristic [-WaitFor <status>] [-DryRun]
param(
    [Parameter(Mandatory = $true)][ValidateSet("heuristic", "champion", "fewsims")][string]$Edge,
    [string]$Net = "", [string]$Model = "", [string]$Spec = "", [string]$Tag = "t151", [int]$ArenaSeed = 20261498, [int]$Sims = 100, [switch]$SelfPlay,
    [int]$Threads = 14, [int]$Workers = 10, [string]$WaitFor = "", [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
if ($SelfPlay -and ($Edge -ne "fewsims" -or $Tag -eq "t151")) { Write-Host "FEHLER: -SelfPlay braucht -Edge fewsims, -Tag und -ArenaSeed"; exit 1 }
if ($Edge -eq "fewsims" -and $Sims -eq 100 -and -not $SelfPlay) { $Tag = "t153"; $ArenaSeed = 20265501 }
$status = if ($Edge -eq "champion") { "logs/level_nosearch_$($Edge)_$Tag.status" } elseif ($Sims -ne 100 -or $SelfPlay) { "logs/level_nosearch_$($Edge)_$Tag.status" } else { "logs/level_nosearch_$Edge.status" }
function Fail([string]$why) {
    if (-not $DryRun) { "FEHLER $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"; exit 1
}
$tessa = "models/frozen_champions/v35-b16"
$anchor = "models/frozen_heuristics/hv1_anchor_seg2"
if ($Sims -lt 1 -or 400 % $Sims -ne 0) { Fail "-Sims muss 400 teilen" }
if ($Edge -ne "heuristic" -and -not ($Net -and $Model -and $Spec)) { Fail "-Edge $Edge braucht -Net, -Model und -Spec" }
$needed = @("$tessa/model.onnx", "$tessa/spec.json", "$anchor/manifest.json")
if ($Edge -ne "heuristic") { $needed += @($Model, $Spec) }
foreach ($f in $needed) { if (-not (Test-Path $f)) { Fail "fehlt: $f" } }
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" })
if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv.Name -join ', ')" }

if ($WaitFor -and -not $DryRun) {
    "wartet auf $WaitFor seit $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== $(Get-Date -Format s) wartet auf $WaitFor"
    while ($true) {
        $s = if (Test-Path $WaitFor) { (Get-Content $WaitFor -Raw).Trim() } else { "" }
        if ($s -like "fertig*") { break }
        if ($s -like "FEHLER*") { Fail "Vorlauf $WaitFor endete mit Fehler: $s" }
        Start-Sleep -Seconds 60
    }
}
$dir = "evaluations/artifacts/level_nosearch_specs"
function New-NoSearchSpec([string]$source, [string]$target) {
    & python -X utf8 -c "import json,sys; d=json.load(open(sys.argv[1],encoding='utf-8')); d['prior_only_rounds']=[1,2,3,4,5]; json.dump(d,open(sys.argv[2],'w',encoding='utf-8'),indent=2)" $source $target
    if ($LASTEXITCODE -ne 0) { Fail "Spec $target" }
}
$tessaSpec = "$dir/v35-b16_nosearch.spec.json"
if ($Edge -eq "heuristic") {
    $first = 20264801; $n = 200
    $out = "evaluations/artifacts/level_nosearch_t150_v35-b16-nosearch_vs_hv1_anchor_seg2_s$first.json"
    $seeds = (0..($n - 1) | ForEach-Object { "$($first + $_)"; "$($first + $_)" }) -join ","
    $runArgs = @("-X", "utf8", "-u", "tools/frozen_referee_match.py", "--artifact-dir", $anchor, "--model-a", "$tessa/model.onnx",
        "--spec-a", $tessaSpec, "--sims-a", "400", "--sims-worker", "150", "--c-puct-worker", "0.3", "--n-games", "$(2 * $n)",
        "--seeds", $seeds, "--force-cross-era", "--start-rule", "paired", "--workers", "$Workers", "--out", $out)
} elseif ($Edge -eq "fewsims") {
    $fewSpec = "$dir/$($Net)_sims$Sims.spec.json"
    $oppName, $oppModel, $oppSpec = if ($SelfPlay) { $Net, $Model, $Spec } else { "v35-b16", "$tessa/model.onnx", "$tessa/spec.json" }
    $nameA = if ($SelfPlay) { "$Net-sims$Sims" } else { $Net }
    $out = "evaluations/artifacts/level_nosearch_$($Tag)_p2_$($Net)-sims$($Sims)_vs_$($oppName)_s$($ArenaSeed)_fixed200.json"
    $runArgs = @("-X", "utf8", "-u", "tools/paired_gating.py", "--model-a", $Model, "--model-b", $oppModel,
        "--name-a", $nameA, "--name-b", $oppName, "--spec-a", $fewSpec, "--spec-b", $oppSpec,
        "--max-pairs", "200", "--fixed-length", "--sims-a", "$Sims", "--sims-b", "400", "--c-puct", "1.5", "--block-size", "5", "--h1", "0.65",
        "--seed", "$ArenaSeed", "--threads", "$Threads", "--board-calls", "sequential", "--log-games", "--no-promote-winner", "--out", $out)
} else {
    $champSpec = "$dir/$($Net)_nosearch.spec.json"
    $out = "evaluations/artifacts/level_nosearch_$($Tag)_p2_$($Net)-nosearch_vs_v35-b16-nosearch_s$($ArenaSeed)_fixed200.json"
    $runArgs = @("-X", "utf8", "-u", "tools/paired_gating.py", "--model-a", $Model, "--model-b", "$tessa/model.onnx",
        "--name-a", "$Net-nosearch", "--name-b", "v35-b16-nosearch", "--spec-a", $champSpec, "--spec-b", $tessaSpec,
        "--max-pairs", "200", "--fixed-length", "--sims", "400", "--c-puct", "1.5", "--block-size", "5", "--h1", "0.65",
        "--seed", "$ArenaSeed", "--threads", "$Threads", "--board-calls", "sequential", "--log-games", "--no-promote-winner", "--out", $out)
}
if (Test-Path $out) { Fail "liegt schon: $out" }
if ($DryRun) { Write-Host "DRY-RUN: python $($runArgs -join ' ')"; exit 0 }
New-Item -ItemType Directory -Force $dir | Out-Null
New-NoSearchSpec "$tessa/spec.json" $tessaSpec
if ($Edge -eq "champion") { New-NoSearchSpec $Spec $champSpec }
if ($Edge -eq "fewsims") {
    & python -X utf8 -c "import json,sys; d=json.load(open(sys.argv[1],encoding='utf-8')); d['node_kind_net_sims']={k:v//int(sys.argv[3]) for k,v in d['node_kind_net_sims'].items()}; d['r5_net_sims']//=int(sys.argv[3]); json.dump(d,open(sys.argv[2],'w',encoding='utf-8'),indent=2)" $Spec $fewSpec $(400 / $Sims)
    if ($LASTEXITCODE -ne 0) { Fail "Spec $fewSpec" }
}
$env:MOSAIC_ENTITY_NATIVE = "1"
$t0 = Get-Date
"laeuft $Edge seit $(Get-Date -Format s)" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) $out"
& python @runArgs
if ($LASTEXITCODE -ne 0) { Fail "Lauf endete mit Code $LASTEXITCODE" }
"fertig $(Get-Date -Format s) wanduhr_s $([int]((Get-Date) - $t0).TotalSeconds)" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) fertig"
