# Probe-Chunk vor der g4-Erzeugung (evaluations/PREREG_entity_g4_experiment_plan.md par.11d Nr. 6, Nutzer 2026-12-20:
# Erzeuger g3-b31, S ueberall, Partienzahl "Ja, wie vorgeschlagen"). Je Art des Erzeugers g3-b31s1 EIN Chunk mit 50 Partien
# (Rezept models/entity_g4_generation.recipe.json, Klassen probe-s1-policy / probe-s1-dice / probe-s1-excursion: gleicher
# Basis-Seed wie die echte Klasse, also der erste Chunk der Erzeugung), Spec g3-b31s1_st (ST, H2, S), Momente-Export.
# Ausgabe in data/probe_g4_chunk (MOSAIC_DATA_DIR aus der Rezeptklasse), damit nichts ins Fenster-Glob von data/ faellt.
# Danach tools/probes/g4_probe_chunk_check.py -> evaluations/artifacts/g4_probe_chunk_check.json (Pflicht-Felder, Kosten).
# Wanduhr gemessen: Lauf EXKLUSIV (CLAUDE.md "Messungen laufen EXKLUSIV"; Self-Play ist "nicht gemessen").
# Abbruch bei: MOSAIC_*-Variablen in der Shell, laufender Arena/Self-Play/Sonde/Training/Build, vorhandenen Zieldateien,
# fehlenden Eingaengen. Ohne Pipe, ohne Umleitung. Threads 10 aus dem Rezept.
# Ende-Signal: logs/g4_probe_chunk.status ("laeuft <Schritt> seit <Zeit>", "fertig <Zeit> wanduhr_s <n>", "FEHLER <Schritt> <Code> <Zeit>").
# Start im Terminal-Tab aus dem Projektordner, NUR nach Ansage des Staffelstabs:
#   pwsh -NoProfile -File tools/chains/entity_g4_probe_chunk.ps1 [-DryRun]
param([switch]$DryRun)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$t0 = Get-Date
$status = "logs/g4_probe_chunk.status"
New-Item -ItemType Directory -Force logs | Out-Null
$script:step = "start"
function Set-Step([string]$s) { $script:step = $s; "laeuft $s seit $(Get-Date -Format s)" | Set-Content $status; Write-Host "=== $(Get-Date -Format s) $s" }
function Fail([string]$why, [int]$code = 1) {
    "FEHLER $($script:step) $code $(Get-Date -Format s)" | Set-Content $status
    Write-Host "FEHLER im Schritt $($script:step): $why"
    exit $code
}

$recipe = "models/entity_g4_generation.recipe.json"
$outDir = "data/probe_g4_chunk"
$artifact = "evaluations/artifacts/g4_probe_chunk_check.json"
$classes = @("probe-s1-policy", "probe-s1-dice", "probe-s1-excursion")
$problems = @()
foreach ($f in @($recipe, "models/alphazero_g3-b31s1_moments_leafeu.onnx", "models/g3-b31s1_st.spec.json", "tools/probes/g4_probe_chunk_check.py")) {
    if (-not (Test-Path $f)) { $problems += "fehlt: $f" }
}
if (Test-Path $outDir) { if (@(Get-ChildItem $outDir -File).Count -gt 0) { $problems += "liegt schon: $outDir mit Dateien (nicht ueberschreiben, melden)" } }
if (Test-Path $artifact) { $problems += "liegt schon: $artifact" }
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { $problems += "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" }
$busyPy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'self_play|paired_|arena|probe|train\.py|round_block_probe|export_onnx|pytest|unittest' })
$busyBuild = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match '^(cargo|maturin|rustc)' })
if ($busyPy.Count -gt 0) { $problems += "CPU/GPU belegt (Python-PID $(($busyPy | ForEach-Object { $_.ProcessId }) -join ', '))" }
if ($busyBuild.Count -gt 0) { $problems += "Build laeuft (PID $(($busyBuild | ForEach-Object { $_.ProcessId }) -join ', '))" }
if ($problems.Count -gt 0) {
    foreach ($p in $problems) { Write-Host ($(if ($DryRun) { "WARNUNG: " } else { "ABBRUCH: " }) + $p) }
    if (-not $DryRun) { Fail ($problems -join "; ") 2 }
}
$cmds = @()
foreach ($c in $classes) { $cmds += ,@{ Step = $c; Args = @("-X", "utf8", "-u", "self_play.py", "--recipe", $recipe, "--class", $c) } }
$cmds += ,@{ Step = "pruefung"; Args = @("-X", "utf8", "-u", "tools/probes/g4_probe_chunk_check.py", "--data-dir", $outDir, "--out", $artifact) }
Write-Host "=== $(Get-Date -Format s) g4-Probe-Chunk: $($classes -join ', ') -> $outDir"
if ($DryRun) { foreach ($c in $cmds) { Write-Host "[DryRun] $($c.Step): python $($c.Args -join ' ')" }; exit 0 }

$secs = [ordered]@{}
$i = 0
foreach ($c in $cmds) {
    $i++
    Set-Step "$($c.Step) ($i/$($cmds.Count))"
    $ts = Get-Date
    & python @($c.Args)
    if ($LASTEXITCODE -ne 0) { Fail "$($c.Step) endete mit Code $LASTEXITCODE; Kette haelt an (nicht reparieren, melden)" $LASTEXITCODE }
    $secs[$c.Step] = [math]::Round(((Get-Date) - $ts).TotalSeconds, 1)
    Write-Host "    $($c.Step): $($secs[$c.Step]) s"
}
$wall = [math]::Round(((Get-Date) - $t0).TotalSeconds, 1)
$lz = [ordered]@{ kette = "tools/chains/entity_g4_probe_chunk.ps1"; wanduhr_s = $wall; threads = 10; schritte_wanduhr_s = $secs
                  hinweis = "s_je_partie je Klasse in den Lauf-Manifesten (data/probe_g4_chunk/manifest_*.json), im Artefakt g4_probe_chunk_check.json" }
$lz | ConvertTo-Json -Depth 4 | Set-Content "evaluations/artifacts/g4_probe_chunk_chain_laufzeit.json" -Encoding utf8
"fertig $(Get-Date -Format s) wanduhr_s $wall" | Set-Content $status
Write-Host "=== g4-Probe-Chunk fertig, wanduhr_s $wall ==="
