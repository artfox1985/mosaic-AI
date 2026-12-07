# Arena zweier Tuerme-Staende NACH A1 (PREREG_entity_shared_base_towers.md par.9 "Neue Bauform", par.10): beide
# Seiten mit Rundenbloecken, Export mit Blatt eu und bestandener Paritaet (tools/chains/entity_g2_towers_a1.ps1).
# Bauform wie tools/chains/entity_g2_value_swap_arena.ps1 Schritte (4) und (5): tools/paired_gating.py, feste
# 200 Paare, @400, c_puct 1,5, Blockgroesse 5, h1 0,65, Basis-Seed 20263101, je Seite die eigene Spec, danach
# Runden-, Spalten- und Platten-Auswertung. KEIN Wert-Tausch-Check: die Seiten unterscheiden sich auch in den
# Bloecken. Margin B minus A. Ein vorhandenes Arena-Artefakt haelt die Kette an.
# Laeuft auf der CPU; neben einem Training ist die Laufzeit GEBREMST. Start im Terminal-Tab, ohne Pipe:
#   & .\tools\chains\entity_g2_towers_a1_arena.ps1 -Tag t1 -A g2-b53s1 -B g2-b54s1 -Seed 1
# -BoardCalls: Standard sequential (mit nativer Inferenz ist parallel langsamer, siehe Kopf der Wert-Tausch-Kette).
# -Resume setzt einen abgebrochenen Lauf am Zwischenstand <Artefakt>.partial.json fort (paired_gating --resume).
# -DryRun prueft die Vorbedingungen und druckt nur die Befehle.
param(
    [Parameter(Mandatory = $true)][ValidatePattern('^t[0-9]+$')][string]$Tag,
    [Parameter(Mandatory = $true)][ValidatePattern('^g2-b[0-9]+s[12]$')][string]$A,
    [Parameter(Mandatory = $true)][ValidatePattern('^g2-b[0-9]+s[12]$')][string]$B,
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [ValidateSet("native", "tract")][string]$Inference = "native",
    [int]$Threads = 14,
    [ValidateSet("sequential", "parallel")][string]$BoardCalls = "sequential",
    [switch]$Resume,
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$seedArena = 20263101
$t0 = Get-Date

function Assert-Ok([string]$what) {
    if ($LASTEXITCODE -ne 0) { throw "$what fehlgeschlagen ($LASTEXITCODE); Kette haelt an (nicht reparieren, melden)" }
}
function Format-Cmd([string[]]$pyArgs) { return "python " + ($pyArgs -join " ") }

if ($A -eq $B) { throw "A und B gleich ($A)" }
foreach ($v in @($A, $B)) {
    if (-not ($v -match "s$($Seed)$")) { Write-Host "WARNUNG: $v endet nicht auf s$Seed (-Seed dient nur Dateinamen und Anzeige)" }
    $onnx = "models/alphazero_$($v)_leafeu.onnx"
    $parity = "evaluations/artifacts/towers_parity_$($v)_leafeu.json"
    # Gegner kann das gemeinsame Netz sein (par.10: g2-b28sN, g2-b25 Epoche 2 plus A1): kein Tuerme-Export, also keine
    # Quellen-Datei; seine native Paritaet liegt als entity_native_margin_parity_<Version>.json (Werkzeug der g1-Linie).
    $singleParity = "evaluations/artifacts/entity_native_margin_parity_$($v).json"
    if (-not (Test-Path "$onnx.sources.json") -and (Test-Path $singleParity)) {
        foreach ($f in @($onnx, "models/$v.spec.json")) { if (-not (Test-Path $f)) { throw "fehlt: $f" } }
        $parSingle = Get-Content $singleParity -Raw -Encoding utf8 | ConvertFrom-Json
        if (-not $parSingle.bestanden) { throw "$($singleParity): Paritaet nicht bestanden" }
        Write-Host "$v ist ein gemeinsames Netz (keine Tuerme-Quellen): Paritaet aus $singleParity"
        continue
    }
    foreach ($f in @($onnx, "$onnx.sources.json", "models/$v.spec.json", $parity)) {
        if (-not (Test-Path $f)) { throw "fehlt: $f (erst tools/chains/entity_g2_towers_a1.ps1)" }
    }
    $sources = Get-Content "$onnx.sources.json" -Raw -Encoding utf8 | ConvertFrom-Json
    if (-not ($sources.ausgaenge -contains "margin_round_logits" -and $sources.ausgaenge -contains "margin_leaf_logits")) {
        throw "$onnx traegt keine Rundenbloecke (Ausgaenge $($sources.ausgaenge -join ', '))"
    }
    # Paritaet muss bestanden sein (towers_parity.py schreibt das Artefakt auch beim Reissen) und juenger als der Export.
    $par = Get-Content $parity -Raw -Encoding utf8 | ConvertFrom-Json
    if (-not $par.bestanden) { throw "$($parity): Paritaet nicht bestanden" }
    if ($par.onnx -ne $onnx) { throw "$parity prueft $($par.onnx), nicht $onnx" }
    if ((Get-Item $parity).LastWriteTime -lt (Get-Item $onnx).LastWriteTime) { throw "$parity aelter als $onnx (Export neu, Paritaet nachziehen)" }
    if ($Inference -eq "native" -and -not $par.native_ok) { throw "$($parity): native Inferenz nicht bestaetigt" }
}
$specA = "models/$A.spec.json"
$specB = "models/$B.spec.json"
$sameSpec = (Get-FileHash $specA -Algorithm SHA256).Hash -eq (Get-FileHash $specB -Algorithm SHA256).Hash
Write-Host "Specs: $specA, $specB ($(if ($sameSpec) { 'gleich' } else { 'VERSCHIEDEN' }))"
$prefix = "evaluations/artifacts/towers_a1_$($Tag)_s$($Seed)"
$out = "$($prefix)_$($A)_vs_$($B)_s$($seedArena)_fixed200.json"
if (Test-Path $out) { throw "Artefakt liegt schon: $out (nicht ueberschreiben, melden)" }

$arenaArgs = @("-X", "utf8", "-u", "tools/paired_gating.py", "--model-a", "models/alphazero_$($A)_leafeu.onnx",
               "--model-b", "models/alphazero_$($B)_leafeu.onnx", "--name-a", $A, "--name-b", $B, "--spec-a", $specA,
               "--spec-b", $specB, "--max-pairs", "200", "--fixed-length", "--sims", "400", "--c-puct", "1.5",
               "--block-size", "5", "--h1", "0.65", "--seed", "$seedArena", "--threads", "$Threads",
               "--board-calls", $BoardCalls, "--log-games", "--no-promote-winner", "--out", $out)
# -Resume: nach einem Abbruch (Maschine abgestellt) den Zwischenstand <out>.partial.json fortsetzen; ohne den Schalter
# verwirft paired_gating einen liegenden Zwischenstand und beginnt bei Paar 1.
if ($Resume) {
    if (-not (Test-Path "$out.partial.json")) { throw "-Resume ohne Zwischenstand: $out.partial.json fehlt" }
    $arenaArgs += "--resume"
}
$roundsArgs = @("-X", "utf8", "tools/probes/arena_round_breakdown.py", $out, "--out", "$($prefix)_rounds.json")
$columnsArgs = @("-X", "utf8", "-u", "tools/probes/arena_column_probe.py", "--artifact", $out, "--out", "$($prefix)_columns.json")
$plateArgs = @("-X", "utf8", "-u", "tools/plate_points_from_arena.py", $out, "--block", "5", "--out", "$($prefix)_plate_points.json")
$nativeValue = $(if ($Inference -eq "native") { "1" } else { "0" })

if ($DryRun) {
    Write-Host "[DryRun] `$env:MOSAIC_ENTITY_NATIVE = `"$nativeValue`""
    foreach ($cmd in @($arenaArgs, $roundsArgs, $columnsArgs, $plateArgs)) { Write-Host "[DryRun] $(Format-Cmd $cmd)" }
    exit 0
}
# Inferenz der Arena, auf beiden Seiten gleich, unmittelbar vor ihr gesetzt.
$env:MOSAIC_ENTITY_NATIVE = $nativeValue
Write-Host "=== $(Get-Date -Format s) Arena $Tag Seed $($Seed): A = $A gegen B = $B, Seed $seedArena ($Inference, $Threads Threads, $BoardCalls)"
& python @arenaArgs
Assert-Ok "Arena $A gegen $B"
& python @roundsArgs
Assert-Ok "Runden-Auswertung"
& python @columnsArgs
Assert-Ok "Spalten-Sonde"
& python @plateArgs
Assert-Ok "Plattenpunkte"
Write-Host ("=== {0} A1-Arena {1} Seed {2} fertig, {3:N0} s" -f (Get-Date -Format s), $Tag, $Seed, ((Get-Date) - $t0).TotalSeconds)
