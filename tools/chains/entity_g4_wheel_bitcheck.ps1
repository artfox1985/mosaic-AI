# Bitgleich-Vergleich der g4-Erzeugungsform nach dem Wheel-Wechsel a1f56b5e -> f62b34ef (Tuerme-Rueckbau der Test-Review-
# Sitzung; evaluations/PREREG_entity_g4_experiment_plan.md par.11d Nr. 9). Die Probe-Chunks liefen auf dem alten Wheel;
# die Erzeugung laeuft auf dem neuen. Je eine Klasse mit S (Weg C) und mit Einpass (Ausflug), 50 Partien, gleiche Seeds wie
# die Probe-Chunks, Ausgabe data/probe_g4_bitcheck, dann Record fuer Record gegen die Probe-Chunks.
# Exklusiv, ohne Pipe. Statusdatei logs/g4_wheel_bitcheck.status. Aufruf aus dem Projektordner:
#   pwsh -NoProfile -File tools/chains/entity_g4_wheel_bitcheck.ps1
# -Threads <n> (0 = Rezeptwert 10): spielt die Probe mit der Thread-Zahl, mit der diese Maschine erzeugen soll; GRUEN
# belegt dann zugleich, dass die Thread-Zahl die Partien nicht aendert (docs/additional_machine.md Abschnitt 0a).
# Die Chunk-Groesse bleibt 50: sie bestimmt die Seeds und muss zur Referenz passen.
param([int]$Threads = 0)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$status = "logs/g4_wheel_bitcheck.status"
New-Item -ItemType Directory -Force logs | Out-Null
if (@(Get-ChildItem Env: | Where-Object { $_.Name -like "MOSAIC_*" }).Count -gt 0) { Write-Host "ABBRUCH: MOSAIC_* in der Shell"; exit 2 }
if ((Test-Path data/probe_g4_bitcheck) -and @(Get-ChildItem data/probe_g4_bitcheck -File).Count -gt 0) { Write-Host "ABBRUCH: data/probe_g4_bitcheck nicht leer"; exit 2 }
$t0 = Get-Date
$steps = @(
    @{ N = "bitcheck-s1-policy"; A = @("-X", "utf8", "-u", "self_play.py", "--recipe", "models/entity_g4_generation.recipe.json", "--class", "bitcheck-s1-policy") },
    @{ N = "bitcheck-s1-excursion-onepass"; A = @("-X", "utf8", "-u", "self_play.py", "--recipe", "models/entity_g4_generation.recipe.json", "--class", "bitcheck-s1-excursion-onepass") },
    @{ N = "vergleich-policy"; A = @("-X", "utf8", "-u", "tools/probes/selfplay_bitcheck.py", "--a-dir", "data/probe_g4_chunk", "--a-prefix", "g3-b31s1-policy-probe", "--b-dir", "data/probe_g4_bitcheck", "--b-prefix", "g3-b31s1-policy-bitcheck", "--out", "evaluations/artifacts/g4_wheel_bitcheck_policy.json") },
    @{ N = "vergleich-excursion"; A = @("-X", "utf8", "-u", "tools/probes/selfplay_bitcheck.py", "--a-dir", "data/probe_g4_chunk_onepass", "--a-prefix", "g3-b31s1-excursion-onepass-probe", "--b-dir", "data/probe_g4_bitcheck", "--b-prefix", "g3-b31s1-excursion-onepass-bitcheck", "--out", "evaluations/artifacts/g4_wheel_bitcheck_excursion.json") }
)
if ($Threads -lt 0) { Write-Host "ABBRUCH: -Threads >= 0"; exit 2 }
if ($Threads -gt 0) { foreach ($s in $steps) { if ($s.A -contains "self_play.py") { $s.A += @("--threads", "$Threads") } } }
foreach ($s in $steps) {
    "laeuft $($s.N) seit $(Get-Date -Format s)" | Set-Content $status
    Write-Host "=== $(Get-Date -Format s) $($s.N)"
    & python @($s.A)
    if ($LASTEXITCODE -ne 0) { "FEHLER $($s.N) $LASTEXITCODE $(Get-Date -Format s)" | Set-Content $status; exit $LASTEXITCODE }
}
"fertig $(Get-Date -Format s) wanduhr_s $([math]::Round(((Get-Date) - $t0).TotalSeconds, 1))" | Set-Content $status
Write-Host "=== Bitgleich-Vergleich fertig ==="
