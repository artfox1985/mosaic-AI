# g4-Erzeugung (evaluations/PREREG_entity_g4_experiment_plan.md par.11d; Rezept models/entity_g4_generation.recipe.json).
# Erzeuger g3-b31sN mit Momente-Export; Weg C und Wuerfel mit Spec g3-b31sN_st (ST, H2, S), Ausflug mit g3-b31sN_st_onepass
# (Einpass, Nutzer 2026-12-20). Je Seed 20.000 Partien: policy 11.000, dice 2.000, excursion 7.000; Chunk 50, 10 Threads.
# Klassen eines Seeds laufen nacheinander. Je Maschine ein Seed (-Seed 1 hier, -Seed 2 auf der Zweitmaschine) oder beide
# nacheinander (-Seed 1,2).
# START NUR AUF AUSDRUECKLICHES WORT DES NUTZERS (Skill mosaic-generation-turnover Schritt 7).
# Abbruch bei: MOSAIC_*-Variablen in der Shell, belegter Maschine, schon vorhandenen Dateien einer Klasse (dann NICHT neu
# starten: Rest per Chunk-Seed fortsetzen, `--games <Rest> --seed <Basis + fertige Chunks>`, Muster
# project_selfplay_tail_resume_by_chunk_seed), fehlenden Eingaengen.
# Ohne Pipe, ohne Umleitung. Statusdatei logs/g4_generation_s<N>.status ("laeuft <Klasse> seit", "fertig", "FEHLER").
# Laufzeit je Klasse steht im Lauf-Manifest (data/manifest_<version>_*.json, Feld laufzeit).
# Aufruf aus dem Projektordner, im Terminal-Tab:
#   pwsh -NoProfile -File tools/chains/entity_g4_generation.ps1 -Seed 1 [-DryRun]
# Beide Seeds nacheinander: pwsh -NoProfile -Command "& ./tools/chains/entity_g4_generation.ps1 -Seed 1,2" (mit -File kommt
# die Liste als eine Zahl an).
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int[]]$Seed,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$recipe = "models/entity_g4_generation.recipe.json"
$versions = @{ "policy" = "g3-b31s{0}-policy"; "dice" = "g3-b31s{0}-dice-v2-r1"; "excursion" = "g3-b31s{0}-excursion" }
$problems = @()
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { $problems += "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ')" }
$busy = @(Get-CimInstance Win32_Process | Where-Object { ($_.Name -match 'python' -and $_.CommandLine -match 'self_play|paired_|arena|probe|train\.py|unittest|export_onnx') -or $_.Name -match '^(cargo|maturin|rustc)' })
if ($busy.Count -gt 0) { $problems += "Maschine belegt (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" }
foreach ($s in $Seed) {
    foreach ($f in @($recipe, "models/alphazero_g3-b31s$($s)_moments_leafeu.onnx", "models/g3-b31s$($s)_st.spec.json", "models/g3-b31s$($s)_st_onepass.spec.json")) {
        if (-not (Test-Path $f)) { $problems += "fehlt: $f" }
    }
    foreach ($k in $versions.Keys) {
        $v = $versions[$k] -f $s
        $have = @(Get-ChildItem data -Filter "selfplay_$($v)_*.pkl" -ErrorAction SilentlyContinue)
        if ($have.Count -gt 0) { $problems += "Klasse $v hat schon $($have.Count) Dateien in data/ (fortsetzen statt neu starten)" }
    }
}
$free = (Get-PSDrive (Get-Location).Drive.Name).Free / 1GB
if ($free -lt 100) { $problems += "nur $([math]::Round($free)) GB frei" }
if ($problems.Count -gt 0) {
    foreach ($p in $problems) { Write-Host ($(if ($DryRun) { "WARNUNG: " } else { "ABBRUCH: " }) + $p) }
    if (-not $DryRun) { exit 2 }
}
foreach ($s in $Seed) {
    $status = "logs/g4_generation_s$s.status"
    foreach ($k in @("policy", "dice", "excursion")) {
        $cls = "s$s-$k"
        $args = @("-X", "utf8", "-u", "self_play.py", "--recipe", $recipe, "--class", $cls)
        if ($DryRun) { Write-Host "[DryRun] python $($args -join ' ')"; continue }
        "laeuft $cls seit $(Get-Date -Format s)" | Set-Content $status
        Write-Host "=== $(Get-Date -Format s) Start $cls ==="
        & python @args
        if ($LASTEXITCODE -ne 0) { "FEHLER $cls $LASTEXITCODE $(Get-Date -Format s)" | Set-Content $status; Write-Host "FEHLER: $cls Code $LASTEXITCODE (nicht neu starten, fortsetzen)"; exit $LASTEXITCODE }
        Write-Host "=== $(Get-Date -Format s) Ende $cls ==="
    }
    if (-not $DryRun) { "fertig $(Get-Date -Format s)" | Set-Content $status }
}
Write-Host "=== g4-Erzeugung Seed $($Seed -join ',') fertig ==="
