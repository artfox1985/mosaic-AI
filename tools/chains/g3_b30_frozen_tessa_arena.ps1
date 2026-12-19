# g3-b30sN gegen das EINGEFRORENE v35-b16 (Tessa) ueber den Referee (evaluations/PREREG_entity_net_tiling.md par.4i-h-11;
# Nutzer 2026-12-19: "unsere ausgangsbasis ist der frozen champ v35-b16. den muesstest eigentlich immer als referenz
# hernehmen", "ja, t106/t107 gegen das eingefrorene v35-b16 umbauen", dazu "bau das auch gleich ein" fuer einen Worker,
# der Tiling und Startsetzung selbst entscheidet). Ersetzt die tessa_live-Fassung von t106/t107
# (tools/chains/entity_g3_b06_tessa_arena.ps1 -Candidate b30), die nie gelaufen ist bzw. abgebrochen wurde.
# Seite A: models/alphazero_g3-b30sN_leafeu.onnx in-process auf dem installierten Wheel, Spec-Kopie mit
# single_pass_other_val 0 (wie t97), nativ (MOSAIC_ENTITY_NATIVE 1), S0-Tiling aus der Spec (referee.rs advance_to_decision).
# Seite B: models/frozen_champions/v35-b16 mit eigenem Wheel (cd8995bf) und venv; Manifest deklariert das erweiterte
# Protokoll, der Worker entscheidet Drafting, Tiling und Startsetzung selbst. Handshake ist Cross-Aera (Vertrag 6ef829e5
# gegen heute), darum --force-cross-era; der Golden-Selbsttest laeuft trotzdem.
# 200 Seeds je in beiden Sitzordnungen, 400 Sims beidseits, c_puct 1,5. Tags/Seeds (gegrept, frei):
#   Seed 1 -> t106, Seeds 20264001-20264200; Seed 2 -> t107, Seeds 20264201-20264400.
# Auswertung: tools/probes/referee_arena_summary.py (gepaart je Seed, Block 5 Seeds, Kennzahlen, Plattenpunkte).
# Status: logs/g3_b30_frozen_tessa_s<N>.status. Start im Terminal-Tab, ohne Pipe und ohne Umleitung:
#   pwsh -NoProfile -File tools/chains/g3_b30_frozen_tessa_arena.ps1 -Seed 1 [-Workers 6] [-WaitFor <statusdatei>] [-DryRun]
param(
    [Parameter(Mandatory = $true)][ValidateSet(1, 2)][int]$Seed,
    [int]$Workers = 6,
    [string]$WaitFor = "",
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
New-Item -ItemType Directory -Force logs | Out-Null
$status = "logs/g3_b30_frozen_tessa_s$Seed.status"
function Fail([string]$why, [int]$code = 1) {
    if (-not $DryRun) { "FEHLER $code $(Get-Date -Format s) $why" | Set-Content $status }
    Write-Host "FEHLER: $why"
    exit $code
}
$tag = @{ 1 = "t106"; 2 = "t107" }[$Seed]
$seedFrom = @{ 1 = 20264001; 2 = 20264201 }[$Seed]
$nameA = "g3-b30s$Seed"
$artifact = "models/frozen_champions/v35-b16"
$modelA = "models/alphazero_$($nameA)_leafeu.onnx"
$shellEnv = @(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" -and $_.Name -ne "MOSAIC_ENTITY_NATIVE" } | ForEach-Object { $_.Name })
if ($shellEnv.Count -gt 0) { Fail "MOSAIC_*-Variablen in der Shell: $($shellEnv -join ', ') (entfernen)" 2 }
foreach ($f in @($modelA, "models/$nameA.spec.json", "$artifact/venv/Scripts/python.exe", "$artifact/golden_probe.json")) {
    if (-not (Test-Path $f)) { Fail "fehlt: $f" 2 }
}
$kinds = (Get-Content "$artifact/manifest.json" -Raw | ConvertFrom-Json).protokoll.kinds
if (-not ($kinds -contains "tiling" -and $kinds -contains "start_placement")) { Fail "Manifest $artifact deklariert das erweiterte Protokoll nicht" 2 }
$out = "evaluations/artifacts/g3_b30_frozen_tessa_$($tag)_$($nameA)_vs_v35-b16_frozen_s$seedFrom.json"
if (Test-Path $out) { Fail "liegt schon: $out" 2 }
$specDir = "evaluations/artifacts/g3_b30_frozen_tessa_specs"
$specA = "$specDir/p2_$nameA.spec.json"
$seeds = ($seedFrom..($seedFrom + 199) | ForEach-Object { $_; $_ }) -join ","
$cmd = @("-X", "utf8", "-u", "tools/frozen_referee_match.py", "--artifact-dir", $artifact, "--model-a", $modelA,
    "--spec-a", $specA, "--sims-a", "400", "--c-puct-a", "1.5", "--sims-worker", "400", "--c-puct-worker", "1.5",
    "--workers", "$Workers", "--force-cross-era", "--seeds", $seeds, "--out", $out)
if ($DryRun) { Write-Host "DRY-RUN Tag ${tag}: python $($cmd[0..9] -join ' ') ... --workers $Workers --force-cross-era --seeds $seedFrom.. (400 Partien) --out $out"; exit 0 }

if ($WaitFor) {
    "wartet $(Get-Date -Format s) auf $WaitFor" | Set-Content $status
    $deadline = (Get-Date).AddHours(6)
    while ($true) {
        $s = if (Test-Path $WaitFor) { (Get-Content $WaitFor -Raw).Trim() } else { "" }
        if ($s -like "fertig*") { break }
        if ($s -like "FEHLER*") { Fail "Vorlauf ${WaitFor}: $s" 3 }
        if ((Get-Date) -gt $deadline) { Fail "Deckel 6 h, $WaitFor nicht fertig" 3 }
        Start-Sleep -Seconds 60
    }
}
New-Item -ItemType Directory -Force $specDir | Out-Null
& python -X utf8 -c "import json,sys; d=json.load(open(sys.argv[1],encoding='utf-8')); d['single_pass_other_val']=0; json.dump(d,open(sys.argv[2],'w',encoding='utf-8'),indent=2)" "models/$nameA.spec.json" $specA
if ($LASTEXITCODE -ne 0) { Fail "Spec-Variante $nameA ($LASTEXITCODE)" $LASTEXITCODE }
$env:MOSAIC_ENTITY_NATIVE = "1"
$t0 = Get-Date
"laeuft $(Get-Date -Format s) $nameA gegen v35-b16 eingefroren, Tag $tag, 400 Partien, $Workers Prozesse" | Set-Content $status
& python @cmd
if ($LASTEXITCODE -ne 0) { Fail "frozen_referee_match Exit $LASTEXITCODE" $LASTEXITCODE }
& python -X utf8 -u tools/probes/referee_arena_summary.py $out --block 5 --out ($out -replace '\.json$', '_summary.json')
if ($LASTEXITCODE -ne 0) { Fail "Auswertung ($LASTEXITCODE)" $LASTEXITCODE }
"fertig $(Get-Date -Format s) Tag $tag wanduhr_s $([int]((Get-Date) - $t0).TotalSeconds)" | Set-Content $status
Write-Host "fertig: $out"
