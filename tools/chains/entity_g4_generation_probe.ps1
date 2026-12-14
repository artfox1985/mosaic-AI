# Erzeugungs-Sonde g4, Arme E / Z / S (evaluations/PREREG_entity_g4_experiment_plan.md par.4b, Registrierung VOR dem Lauf).
# Drei Arme in der g3-Erzeugungsform, je 100 Partien, GLEICHE Seeds (Basis 20296000), Netz g2-b87s1 (Export der g3-Erzeugung),
# nacheinander E (Einpass wie g3), Z (zwei Paesse), S (zwei Paesse symmetrisch). Rezept: models/entity_g4_generation_probe.recipe.json
# (Klassen e-1pass, z-2pass, s-2pass-sym; Spec g2-b90s1 bzw. g2-b108s1). Dann die Auswertung
# tools/probes/generation_probe_report.py -> evaluations/artifacts/g4_generation_probe.json (mit laufzeit-Block).
# Optional (Schalter, Standard AUS):
#   -Profile     Kostenprofil je Arm (tools/probes/selfplay_cost_profile.py, 50 Partien, im Prozess; Ort des Mehrpreises:
#                in der Suche gegen ausserhalb). Artefakte evaluations/artifacts/selfplay_cost_profile_g4probe-<e|z|s>.json,
#                die Auswertung wird danach mit --profile-dir nachgezogen.
#   -Divergence  KL(Suche || Prior) je Runde und Knotenart (tools/probes/net_search_divergence.py, Netz g2-b87s1.pth), auf cuda
#                (Abbruch bei belegter GPU) oder mit -DivergenceDevice cpu.
# Pass-Modus (net_mcts.rs:861/2415/2435): die Specs tragen KEIN Feld single_pass_other_val, die Umgebung (Klasse) entscheidet
# Suche UND Labels gleich (E 1, Z 0, S 0): keine Warnung; S mit Umgebung 1 waere ein harter Spec-Fehler. Das prueft die Kette
# VOR dem Start statisch (Spec-Feld gegen Umgebung).
# Abbruch bei: MOSAIC_*-Variablen in der Shell, laufender Arena/Self-Play/Sonde/Build (Python-Prozesse mit self_play, paired_,
# arena, probe, net_search_divergence, selfplay_cost_profile; cargo, maturin, rustc), vorhandenen Zieldateien, fehlenden Eingaengen.
# Ein laufendes train.py (GPU) bricht NICHT ab, ist aber Nebenlast: sie wird gemeldet und ins Artefakt geschrieben (GEBREMST).
# Ohne Pipe, ohne Umleitung. Threads 10 wie die g3-Erzeugung. Ende-Signal: logs/g4_generation_probe.status
# ("laeuft <Schritt> seit <Zeit>", "fertig <Zeit> wanduhr_s <n>" oder "FEHLER <Schritt> <Code> <Zeit>").
# Start im Terminal-Tab aus dem Projektordner, NUR auf Wort des Nutzers:
#   pwsh -NoProfile -File tools/chains/entity_g4_generation_probe.ps1 [-Profile] [-Divergence] [-DivergenceDevice cpu]
# -DryRun: Vorbedingungen als Warnung melden und nur die Befehle drucken (es laeuft nichts, es wird nichts geschrieben).
param(
    [ValidateSet("E", "Z", "S")][string[]]$Arm = @("E", "Z", "S"),
    [switch]$Profile,
    [int]$ProfileGames = 50,
    [switch]$Divergence,
    [ValidateSet("cuda", "cpu")][string]$DivergenceDevice = "cuda",
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$t0 = Get-Date
$status = "logs/g4_generation_probe.status"
New-Item -ItemType Directory -Force logs | Out-Null
$script:step = "start"
function Set-Step([string]$s) { $script:step = $s; "laeuft $s seit $(Get-Date -Format s)" | Set-Content $status; Write-Host "=== $(Get-Date -Format s) $s" }
function Fail([string]$why, [int]$code = 1) {
    "FEHLER $($script:step) $code $(Get-Date -Format s)" | Set-Content $status
    Write-Host "FEHLER im Schritt $($script:step): $why"
    exit $code
}

$recipePath = "models/entity_g4_generation_probe.recipe.json"
$model = "models/alphazero_g2-b87s1_moments_leafeu.onnx"
$arms = [ordered]@{
    E = @{ Class = "e-1pass";     Version = "g2-b90s1-g4probe-e";  Spec = "models/g2-b90s1.spec.json";  Env = "1"; Label = "g4probe-e" }
    Z = @{ Class = "z-2pass";     Version = "g2-b90s1-g4probe-z";  Spec = "models/g2-b90s1.spec.json";  Env = "0"; Label = "g4probe-z" }
    S = @{ Class = "s-2pass-sym"; Version = "g2-b108s1-g4probe-s"; Spec = "models/g2-b108s1.spec.json"; Env = "0"; Label = "g4probe-s" }
}
$problems = @()
foreach ($f in @($recipePath, $model, "tools/probes/generation_probe_report.py", "models/g2-b90s1.spec.json", "models/g2-b108s1.spec.json")) {
    if (-not (Test-Path $f)) { $problems += "fehlt: $f" }
}
if ($Profile -and -not (Test-Path "tools/probes/selfplay_cost_profile.py")) { $problems += "fehlt: tools/probes/selfplay_cost_profile.py" }
if ($Divergence) {
    foreach ($f in @("tools/probes/net_search_divergence.py", "models/alphazero_g2-b87s1.pth", "models/manifest_train_g2-b25s1_p_20261203_163844.json")) {
        if (-not (Test-Path $f)) { $problems += "fehlt: $f" }
    }
}
# Pass-Modus statisch pruefen: Spec-Feld (Suche) gegen Umgebung der Klasse (Labels); S nie mit Umgebung 1
foreach ($k in $arms.Keys) {
    $a = $arms[$k]
    if (-not (Test-Path $a.Spec)) { continue }
    $spec = Get-Content $a.Spec -Raw -Encoding utf8 | ConvertFrom-Json
    if ($null -ne $spec.single_pass_other_val -and ([string][int]$spec.single_pass_other_val) -ne $a.Env) {
        $problems += "Arm ${k}: Spec single_pass_other_val $($spec.single_pass_other_val) gegen Umgebung $($a.Env) (Warnung net_mcts.rs:861)"
    }
    if ($null -ne $spec.two_pass_symmetric -and [int]$spec.two_pass_symmetric -eq 1 -and $a.Env -eq "1") {
        $problems += "Arm ${k}: two_pass_symmetric 1 mit Umgebung 1 ist ein harter Spec-Fehler (net_mcts.rs:2435)"
    }
    if ($k -eq "S" -and ($null -eq $spec.two_pass_symmetric -or [int]$spec.two_pass_symmetric -ne 1)) { $problems += "Arm S: Spec ohne two_pass_symmetric 1" }
    if ($k -ne "S" -and $null -ne $spec.two_pass_symmetric -and [int]$spec.two_pass_symmetric -eq 1) { $problems += "Arm ${k}: Spec traegt two_pass_symmetric 1" }
}
# Zieldateien nicht ueberschreiben
foreach ($k in $Arm) {
    $v = $arms[$k].Version
    if (@(Get-ChildItem data -Filter "selfplay_$($v)_*.pkl" -ErrorAction SilentlyContinue).Count -gt 0 -or
        @(Get-ChildItem data -Filter "manifest_$($v)_*.json" -ErrorAction SilentlyContinue).Count -gt 0) {
        $problems += "liegt schon: data/selfplay_$($v)_* oder data/manifest_$($v)_* (nicht ueberschreiben, melden)"
    }
}
if (Test-Path "evaluations/artifacts/g4_generation_probe.json") { $problems += "liegt schon: evaluations/artifacts/g4_generation_probe.json" }
# MOSAIC_*-Variablen in der Shell veraendern Cache-Schluessel und Suche (das Rezept setzt seine eigenen)
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { $problems += "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" }
# CPU-Messungen laufen exklusiv: Arena, Self-Play, Sonde, Build sperren (nur Python-Prozesse zaehlen, ein Wrapper traegt den Skripttext als Nutzlast)
$busyPy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'self_play|paired_|arena|probe|net_search_divergence|selfplay_cost_profile|generation_probe_report' -and $_.CommandLine -notmatch 'round_block_probe' })
$busyBuild = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match '^(cargo|maturin|rustc)' })
if ($busyPy.Count -gt 0) { $problems += "CPU belegt (Arena/Self-Play/Sonde, PID $(($busyPy | ForEach-Object { $_.ProcessId }) -join ', '))" }
if ($busyBuild.Count -gt 0) { $problems += "Build laeuft (PID $(($busyBuild | ForEach-Object { $_.ProcessId }) -join ', '))" }
$gpuBusy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'train\.py|round_block_probe|export_onnx|checkpoint_val_eval' })
if ($Divergence -and $DivergenceDevice -eq "cuda" -and $gpuBusy.Count -gt 0) { $problems += "GPU belegt fuer -Divergence (PID $(($gpuBusy | ForEach-Object { $_.ProcessId }) -join ', ')); -DivergenceDevice cpu waehlen" }
# Nebenlast, die den Lauf nicht sperrt, aber die Wanduhr bremst (Training): ins Artefakt (GEBREMST)
$sideLoad = @($gpuBusy | ForEach-Object { ($_.CommandLine -replace '\s+', ' ').Substring(0, [math]::Min(110, ($_.CommandLine -replace '\s+', ' ').Length)) })
$sideLoadText = if ($sideLoad.Count -gt 0) { "GEBREMST bei Start: " + ($sideLoad -join " | ") } else { "" }
if ($problems.Count -gt 0) {
    foreach ($p in $problems) { Write-Host ($(if ($DryRun) { "WARNUNG: " } else { "ABBRUCH: " }) + $p) }
    if (-not $DryRun) { Fail ($problems -join "; ") 2 }
}

# Befehle
$cmds = @()
foreach ($k in $Arm) {
    $cmds += ,@{ Step = "arm $k"; Cmd = "python"; Args = @("-X", "utf8", "-u", "self_play.py", "--recipe", $recipePath, "--class", $arms[$k].Class); Gen = $true }
}
$reportArgs = @("-X", "utf8", "-u", "tools/probes/generation_probe_report.py", "--side-load", $sideLoadText)
if ($Profile) {
    foreach ($k in $Arm) {
        $a = $arms[$k]
        $cmds += ,@{ Step = "profil $k"; Cmd = "python"; Args = @("-X", "utf8", "-u", "tools/probes/selfplay_cost_profile.py", "--model", $model, "--spec", $a.Spec,
            "--label", $a.Label, "--games", "$ProfileGames", "--chunk", "10", "--threads", "10", "--seed", "20296000", "--native",
            "--env", "MOSAIC_SINGLE_PASS_OTHER_VAL=$($a.Env)"); Gen = $false }
    }
    $reportArgs += @("--profile-dir", "evaluations/artifacts")
}
$cmds += ,@{ Step = "auswertung"; Cmd = "python"; Args = $reportArgs; Gen = $false }
if ($Divergence) {
    $dv = @("-X", "utf8", "-u", "tools/probes/net_search_divergence.py",
        "--checkpoint", "models/alphazero_g2-b87s1.pth", "--train-manifest", "models/manifest_train_g2-b25s1_p_20261203_163844.json",
        "--files", "selfplay_g2-b90s1-g4probe-*.pkl", "selfplay_g2-b108s1-g4probe-*.pkl", "--classes")
    foreach ($k in $Arm) { $dv += $arms[$k].Version }
    # --class-prefix und --allow-build wie tools/chains/entity_g3_divergence_sims.ps1:9 (fehlten im ersten Lauf
    # 2026-12-14: Klassen leer, Val-Cache ueber die Sonden-Dateien kann vorher nicht existieren)
    $dv += @("--class-prefix", "selfplay_", "--allow-build", "--device", $DivergenceDevice, "--out", "evaluations/artifacts/g4_generation_probe_divergence.json")
    $cmds += ,@{ Step = "divergenz"; Cmd = "python"; Args = $dv; Gen = $false }
}
Write-Host "=== $(Get-Date -Format s) g4-Erzeugungs-Sonde (Arme $($Arm -join ','), Profil $($Profile.IsPresent), Divergenz $($Divergence.IsPresent)); Nebenlast: $($sideLoad.Count) Prozess(e)"
if ($DryRun) {
    foreach ($c in $cmds) { Write-Host "[DryRun] $($c.Step): $($c.Cmd) $($c.Args -join ' ')" }
    foreach ($k in $Arm) { Write-Host "[DryRun] Arm ${k}: Klasse $($arms[$k].Class), Spec $($arms[$k].Spec), MOSAIC_SINGLE_PASS_OTHER_VAL $($arms[$k].Env) (Rezept), Dateien selfplay_$($arms[$k].Version)_*" }
    exit 0
}

$secs = [ordered]@{}
foreach ($c in $cmds) {
    Set-Step $c.Step
    $ts = Get-Date
    & $c.Cmd @($c.Args)
    if ($LASTEXITCODE -ne 0) { Fail "$($c.Step) endete mit Code $LASTEXITCODE; Kette haelt an (nicht reparieren, melden)" $LASTEXITCODE }
    $secs[$c.Step] = [math]::Round(((Get-Date) - $ts).TotalSeconds, 1)
}
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
$lz = [ordered]@{ wanduhr_s = $wall; threads = 10; schritte_wanduhr_s = $secs; nebenlast = $sideLoadText }
$lz | ConvertTo-Json -Depth 4 | Set-Content "evaluations/artifacts/g4_generation_probe_chain_laufzeit.json" -Encoding utf8
"fertig $(Get-Date -Format s) wanduhr_s $wall" | Set-Content $status
Write-Host "=== g4-Erzeugungs-Sonde fertig, wanduhr_s $wall ==="
