# Ketten-Pruefung D3 (evaluations/PREREG_entity_net_tiling.md par.4i-h-5, "Ketten-Pruefung"; Nutzer 2026-12-17: "plan das ein"):
# waehlt das Tiling-Modul auf SEINEN eigenen Stellungen wie der Lehrer g3-b18sN? Diese Kette macht NUR die Erzeugung:
# Self-Play mit dem D3-Gesamtnetz g3-b24sN_t1rb als beiden Spielern, Suche wie die D3-Arena t93/t94 (@400, S0, Spec-Kopie von
# g3-b18sN mit single_pass_other_val 0 wie tools/chains/entity_d3_arena.ps1, darin r5_net_solver 0), OHNE Root-Noise.
# Die Sonde (tools/probes/tiling_module_fidelity.py Teil E plus Wahl, --s0-file-list) laeuft danach auf der HAUPTMASCHINE.
# Ausgabe unter eigener Version g3-b24sN_t1rb-chaincheck (Dateien heissen nach dem Generator), in keinem Fenster und keiner Liste.
# Modi:
#   -Smoke   Trockenlauf mit 2 Partien (Version g3-b24sN_t1rb-chaincheck-smoke); danach den Log pruefen (siehe Anleitung
#            tools/chains/entity_d3_chaincheck_remote.md): "[entity_infer] nativer Pfad aktiv ... flach=828".
#   (ohne)   130 Partien je Seed (rund 1.000 Tiling-Beginne R1-R4, HERLEITUNG 8 je Partie).
# Status: logs/d3_chaincheck_s<N>.status (logs/d3_chaincheck_s1.status, logs/d3_chaincheck_s2.status); Laufzeit steht im Lauf-Manifest von self_play.py (`laufzeit`).
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung, exklusiv (daneben keine andere CPU-Last):
#   pwsh -NoProfile -File tools/chains/entity_d3_chaincheck.ps1 -Seed 1 -Smoke
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [switch]$Smoke,
    [ValidateRange(1, 64)][int]$Threads = 14,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$status = "logs/d3_chaincheck_s$Seed.status"
function Fail([string]$why, [int]$code = 1) {
    if (-not $DryRun) { "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"
    exit $code
}
$name = "g3-b24s$($Seed)_t1rb"
$model = "models/alphazero_$($name)_leafeu.onnx"
$specSrc = "models/g3-b18s$Seed.spec.json"
$games = if ($Smoke) { 2 } else { 130 }
$version = if ($Smoke) { "$name-chaincheck-smoke" } else { "$name-chaincheck" }
$baseSeed = @{ 1 = 20261741; 2 = 20261742 }[$Seed] + $(if ($Smoke) { 100 } else { 0 })

$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" 2 }
foreach ($f in @($model, $specSrc)) { if (-not (Test-Path $f)) { Fail "fehlt: $f" 2 } }
$already = @(Get-ChildItem "data" -Filter "selfplay_$($version)_*.pkl" -ErrorAction SilentlyContinue)
if ($already.Count -gt 0) { Fail "liegt schon: $($already.Count) Dateien data/selfplay_$($version)_*.pkl (nichts loeschen, melden)" 2 }
if (-not $DryRun) {
    $busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|self_play\.py|train\.py' })
    if ($busy.Count -gt 0) { Fail "andere Laeufe aktiv (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" 2 }
}

# Spec-Kopie wie die D3-Arena (entity_d3_arena.ps1 New-PassSpec): Spec von g3-b18sN, single_pass_other_val 0
$specDir = "evaluations/artifacts/d3_chaincheck_specs"
$spec = "$specDir/p2_$name.spec.json"
$spArgs = @("--mode", "network", "--model", $model, "--spec", $spec, "--games", "$games", "--sims", "400", "--c-puct", "1.5",
            "--no-root-noise", "--threads", "$Threads", "--chunk", "10", "--per-file", "10", "--seed", "$baseSeed",
            "--version", $version)
if ($DryRun) {
    Write-Host "[DryRun] Spec-Kopie $specSrc -> $spec (single_pass_other_val 0)"
    Write-Host "[DryRun] MOSAIC_ENTITY_NATIVE=1; python -X utf8 -u self_play.py $($spArgs -join ' ')"
    exit 0
}
New-Item -ItemType Directory -Force $specDir | Out-Null
& python -X utf8 -c "import json,sys; d=json.load(open(sys.argv[1],encoding='utf-8')); d['single_pass_other_val']=0; json.dump(d,open(sys.argv[2],'w',encoding='utf-8'),indent=2)" $specSrc $spec
if ($LASTEXITCODE -ne 0) { Fail "Spec-Kopie fehlgeschlagen" }
$env:MOSAIC_ENTITY_NATIVE = "1"
"laeuft $version ($games Partien, Seed $baseSeed) seit $(Get-Date -Format s)" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) ${version}: $games Partien, Basis-Seed $baseSeed, Threads $Threads"
& python -X utf8 -u self_play.py @spArgs
if ($LASTEXITCODE -ne 0) { Fail "self_play.py Code $LASTEXITCODE" $LASTEXITCODE }
"fertig $(Get-Date -Format s)" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) $version fertig"
