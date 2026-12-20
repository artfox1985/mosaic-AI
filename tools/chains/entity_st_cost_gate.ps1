# Stufe ST, Schritt 1: Kostentor ohne Arena-Urteil (evaluations/PREREG_entity_net_tiling.md par.4i-d Schritt 1, Bauform
# par.4i-f "GEAENDERT 2026-12-14": ST mit S0-Blatt). Eine kleine gepaarte Partie-Menge mit und ohne Knopf
# `tiling_leaf_enumeration`, dasselbe Netz auf beiden Seiten, dieselben Startbedingungen (ein Arena-Seed, Bloecke zu 5
# Paaren). Berichtet die Wanduhr je Partie (Bestand gegen ST) und die Zaehler der Logzeile `[tiling_st]`:
# Ankunftsquote an der Tiling-Grenze (Grundmenge Sims der Drafting-Suchen, je Runde 1-4), Grenzknoten, zusaetzliche
# Netz-Zeilen (Abschluesse), Rueckfaelle, Zeit in Aufzaehlung und Abschluss-Bewertung. KEIN Urteil ueber Staerke:
# die Arena laeuft nur auf Wort des Nutzers (par.4i-d Schritt 2). Keine vorab gesetzte Kostenschwelle (par.4i-d).
# Aufbau je Lauf: --sims 400 (wie die Arenen der Linie), --c-puct 1.5, --block-size 5, --max-pairs <Pairs>,
# --fixed-length (keine SPRT-Abbruchregel: die Partie-Menge ist die Messgroesse), --log-games, --board-calls sequential.
#   Lauf 1 "base": Seite A = Seite B = Spec ohne Knopf (Wanduhr je Partie des BESTANDS)
#   Lauf 2 "st":   Seite A = Spec ohne Knopf, Seite B = dieselbe Spec plus "tiling_leaf_enumeration": 1
# Die Mehrkosten EINER ST-Seite je Partie = Wanduhr(st) - Wanduhr(base) (nur Seite B hat ST); die Aufteilung in
# Aufzaehlung und Abschluss-Bewertung steht direkt in `[tiling_st]` (Sonde tools/probes/tiling_st_cost_from_arena.py).
# MESSUNG: laeuft EXKLUSIV (Wanduhr ist die Messgroesse; Nebenlast = GEBREMST, im Bericht markieren). Voraussetzung:
# Wheel mit dem Spec-Feld `tiling_leaf_enumeration` (sonst lehnt die Engine die Spec ab), mosaic_rust importierbar.
# Fertige Artefakte werden uebersprungen. Status: logs/st_cost_gate_s<N>.status. Ergebnis zusaetzlich als
# evaluations/artifacts/st_cost_gate_s<N>.json (Wanduhr je Partie beider Laeufe, Differenz).
# Start im Terminal-Tab aus dem Projektordner, ohne Pipe und ohne Umleitung, NUR auf Wort des Nutzers:
#   pwsh -NoProfile -File tools/chains/entity_st_cost_gate.ps1 -Model models/<netz>_leafeu.onnx -Spec models/<spec>.spec.json -Seed 1
# -DryRun druckt nur die Befehle und prueft die Vorbedingungen.
# -Variant <kurz> haengt "_<kurz>" an Tag und Statusdatei, damit ein zweiter Lauf auf derselben Seed-Nummer mit anderer
# Basis-Spec (z.B. Arm S: Basis plus two_pass_symmetric 1, par.4i-f "ARM S UNTER ST") den ersten nicht ueberspringt.
# -Field tiling_leaf_round5 (H2, par.4i-h-5): Basis = ST-Spec, Arm = Basis plus "tiling_leaf_round5": 1 (ST auch in
# Runde 5); Arm-Spec heisst dann <basis>_r5st.spec.json. Ohne -Field bleibt alles wie oben.
# -Field two_pass_symmetric (Arm S, par.4i-h-12): Basis = Spec mit ST und H2, Arm = Basis plus "two_pass_symmetric": 1;
# Arm-Spec <basis>_sym.spec.json (nicht "_s": unter Windows kollidiert das mit "_S" der Arena-Specs).
param(
    [Parameter(Mandatory = $true)][string]$Model,
    [Parameter(Mandatory = $true)][string]$Spec,
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [ValidateRange(5, 100)][int]$Pairs = 10,
    [int]$Threads = 14,
    [int]$Sims = 400,
    [ValidatePattern('^[a-z0-9]*$')][string]$Variant = "",
    [ValidateSet("tiling_leaf_enumeration", "tiling_leaf_round5", "two_pass_symmetric")][string]$Field = "tiling_leaf_enumeration",
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$suffix = $(if ($Variant) { "_$Variant" } else { "" })
$status = "logs/st_cost_gate_s$Seed$suffix.status"
function Fail([string]$why, [int]$code = 1) {
    if (-not $DryRun) { "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"
    exit $code
}
$arenaSeed = @{ 1 = 20261401; 2 = 20261402 }[$Seed]
$armSuffix = @{ "tiling_leaf_enumeration" = '_st.spec.json'; "tiling_leaf_round5" = '_r5st.spec.json'; "two_pass_symmetric" = '_sym.spec.json' }[$Field]
$stSpec = $Spec -replace '\.spec\.json$', $armSuffix
$tag = "st_cost_gate_s$($Seed)$suffix"
$outBase = "evaluations/artifacts/$($tag)_base.json"
$outSt = "evaluations/artifacts/$($tag)_st.json"
$outSum = "evaluations/artifacts/$($tag).json"

foreach ($f in @($Model, $Spec)) { if (-not (Test-Path $f)) { Fail "fehlt: $f" 2 } }
if (-not $DryRun) {
    $shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
    if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" 2 }
    $busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match 'paired_gating|self_play\.py' })
    if ($busy.Count -gt 0) { Fail "andere Arena oder Erzeugung laeuft (PID $(($busy | ForEach-Object { $_.ProcessId }) -join ', '))" 2 }
    & python -X utf8 -c "import mosaic_rust, sys; sys.exit(0)"
    if ($LASTEXITCODE -ne 0) { Fail "mosaic_rust nicht importierbar" 2 }
}
# Arm-Spec = Basis-Spec plus das Feld (Zahl 1); die Basis darf das Feld nicht schon tragen.
$py = @"
import json, sys
src, dst, field = sys.argv[1], sys.argv[2], sys.argv[3]
spec = json.load(open(src, encoding='utf-8'))
assert field not in spec, 'Basis-Spec traegt das Feld schon'
spec[field] = 1
json.dump(spec, open(dst, 'w', encoding='utf-8'), indent=2)
"@
if ($DryRun) { Write-Host "python -X utf8 -c <ST-Spec bauen>  $Spec -> $stSpec" }
elseif (-not (Test-Path $stSpec)) { & python -X utf8 -c $py $Spec $stSpec $Field; if ($LASTEXITCODE -ne 0) { Fail "ST-Spec bauen ($LASTEXITCODE)" $LASTEXITCODE } }
$env:MOSAIC_ENTITY_NATIVE = "1"

function Invoke-Arena([string]$nameB, [string]$specB, [string]$out) {
    $pgArgs = @("-X", "utf8", "-u", "tools/paired_gating.py", "--model-a", $Model, "--model-b", $Model,
        "--name-a", "st-gate-base", "--name-b", $nameB, "--spec-a", $Spec, "--spec-b", $specB,
        "--max-pairs", $Pairs, "--fixed-length", "--sims", $Sims, "--c-puct", "1.5", "--block-size", "5",
        "--seed", $arenaSeed, "--threads", $Threads, "--board-calls", "sequential", "--log-games", "--resume",
        "--no-promote-winner", "--out", $out)
    if ($DryRun) { Write-Host ("python " + ($pgArgs -join " ")); return }
    & python @pgArgs
    if ($LASTEXITCODE -ne 0) { Fail "Arena $nameB endete mit Code $LASTEXITCODE" $LASTEXITCODE }
}
foreach ($arm in @(@("st-gate-base-b", $Spec, $outBase), @("st-gate-st", $stSpec, $outSt))) {
    if (Test-Path $arm[2]) { Write-Host "=== $($arm[0]) liegt schon: $($arm[2]), uebersprungen"; continue }
    if (-not $DryRun) { "laeuft $($arm[0]) seit $(Get-Date -Format s)" | Set-Content $status }
    Write-Host "=== $(Get-Date -Format s) $($arm[0]), $Pairs Paare, Arena-Seed $arenaSeed"
    Invoke-Arena $arm[0] $arm[1] $arm[2]
}
if ($DryRun) { exit 0 }
& python -X utf8 tools/probes/tiling_st_cost_from_arena.py $outSt --out "evaluations/artifacts/$($tag)_counters.json"
if ($LASTEXITCODE -ne 0) { Fail "Zaehlerauswertung ($LASTEXITCODE)" $LASTEXITCODE }
$sumPy = @"
import json, sys
b = json.load(open(sys.argv[1], encoding='utf-8'))['laufzeit']
s = json.load(open(sys.argv[2], encoding='utf-8'))['laufzeit']
out = {'base': b, 'st': s,
       'zusatz_s_je_partie_einer_st_seite': (s['s_je_partie'] - b['s_je_partie']) if s.get('s_je_partie') is not None and b.get('s_je_partie') is not None else None,
       'faktor_st_zu_base': (s['s_je_partie'] / b['s_je_partie']) if s.get('s_je_partie') and b.get('s_je_partie') else None,
       'hinweis': 'nur Seite B hat ST; Wanduhr je Partie beider Seiten zusammen; GEBREMST, falls Nebenlast lief'}
json.dump(out, open(sys.argv[3], 'w', encoding='utf-8'), indent=1)
print(json.dumps(out, indent=1))
"@
& python -X utf8 -c $sumPy $outBase $outSt $outSum
if ($LASTEXITCODE -ne 0) { Fail "Laufzeit-Zusammenfassung ($LASTEXITCODE)" $LASTEXITCODE }
"fertig $(Get-Date -Format s) Seed $Seed" | Set-Content $status
Write-Host "=== $(Get-Date -Format s) ST-Kostentor Seed $Seed fertig: $outSum"
