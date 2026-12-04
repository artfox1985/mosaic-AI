# lambda-Sweep ohne Maske, Auswertung NACH den Trainings (tools/chains/entity_g2_lambda_sweep.ps1):
# Auswahlregel des Arena-Stands je Punkt und Seed plus Diagnose der Leseregel
# (PREREG_entity_g2_window.md par.5b, Absaetze "Auswahlregel des Arena-Stands" Punkt 6 und "Umstellung des Sweeps
# und Punkt 1,0"). Bezugspunkt: g2-b25sN an Epoche 2 (Epoche von g2-b28), Hauptkopf vor A1; Wert auf dem festen
# Tessa-Val-Satz (150 Dateien, Umgebung tools/chains/entity_g2_tessa_val_eval_env.json), Policy aus epoch_history.
# Dazu g2-b25 an allen acht Epochen fuer die Rundentabelle der Diagnose.
# Kein A1, kein Export, keine Arena: die folgen erst nach Ruecksprache (Arena gegen g2-b28sN).
# Voraussetzung: models/alphazero_g2-b25sN_p_ep2.pth liegt vor (stammt von der zweiten Maschine).
# Exit-Codes von select_arena_epoch.py werden je Arm berichtet, nicht umgangen: 3 = kein Arena-Stand,
# 4 = nichts gewonnen; beide halten die Kette nicht an, jeder andere Fehler schon.
# Start im Terminal-Tab, ohne Pipe und ohne Umleitung:  & .\tools\chains\entity_g2_lambda_sweep_select.ps1
param([int[]]$Seeds = @(1, 2), [string[]]$Arms = @("g2-b27", "g2-b18", "g2-b17", "g2-b08"), [int]$ReferenceEpoch = 2)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$valList = "data/window_entity_g1_k12_val.txt"
$envFile = "tools/chains/entity_g2_tessa_val_eval_env.json"
foreach ($f in @($valList, $envFile)) { if (-not (Test-Path $f)) { throw "fehlt: $f" } }
foreach ($seed in $Seeds) {
    $ref = "models/alphazero_g2-b25s$($seed)_p_ep$ReferenceEpoch.pth"
    if (-not (Test-Path $ref)) { throw "fehlt: $ref (Bezugspunkt, von der zweiten Maschine holen)" }
}

$chainStart = Get-Date
$summary = @()
foreach ($seed in $Seeds) {
    foreach ($arm in $Arms) {
        $v = "$($arm)s$seed"
        if (-not (Get-ChildItem "models/manifest_train_$($v)_p_*.json" -ErrorAction SilentlyContinue)) {
            Write-Host "=== $(Get-Date -Format s) $($v): kein Trainings-Manifest, uebersprungen"
            $summary += "$($v): kein Training"
            continue
        }
        Write-Host "=== $(Get-Date -Format s) Auswahlregel $v gegen g2-b25s$seed Epoche $ReferenceEpoch"
        python -X utf8 -u tools/select_arena_epoch.py --arm $v --reference-arm "g2-b25s$seed" --reference-epoch $ReferenceEpoch --val-list $valList --candidate-env $envFile --out "evaluations/artifacts/arena_epoch_$v.json"
        $code = $LASTEXITCODE
        if ($code -eq 0) { $summary += "$($v): Arena-Stand gewaehlt" }
        elseif ($code -eq 3) { $summary += "$($v): KEIN Arena-Stand (keine Epoche haelt den Wert)" }
        elseif ($code -eq 4) { $summary += "$($v): nichts gewonnen (Policy nicht unter dem Bezugspunkt)" }
        else { throw "Auswahlregel $v fehlgeschlagen ($code); Kette haelt an" }
    }
}
# Rundentabelle (Nutzer 2026-12-04): der Bezugspunkt g2-b25 an ALLEN Epochen, gleiche Val-Liste und Umgebung wie die
# Auswahlregel, damit jeder Sweep-Punkt je Runde gegen lambda 0,3 an derselben Epoche gepaart werden kann.
foreach ($seed in $Seeds) {
    $ckpts = @(Get-ChildItem "models/alphazero_g2-b25s$($seed)_p_ep*.pth" | Sort-Object Name | ForEach-Object { "models/$($_.Name)" })
    if ($ckpts.Count -eq 0) { Write-Host "=== g2-b25s$($seed): keine Epochen-Checkpoints, Rundentabelle ohne Bezugspunkt"; continue }
    Write-Host "=== $(Get-Date -Format s) Val-Auswertung g2-b25s$seed, $($ckpts.Count) Epochen"
    python -X utf8 -u tools/checkpoint_val_eval.py --checkpoints @ckpts --val-list $valList --train-manifest $envFile --device cuda --out "evaluations/artifacts/lambda_sweep_g2-b25s$($seed)_epochs_val_eval.json"
    if ($LASTEXITCODE -ne 0) { throw "Val-Auswertung g2-b25s$seed fehlgeschlagen ($LASTEXITCODE); Kette haelt an" }
}
Write-Host "=== $(Get-Date -Format s) Diagnose der Leseregel (Kopplung, Beimischung, Rundentabelle)"
python -X utf8 -u tools/probes/lambda_sweep_readout.py --seeds @Seeds --out evaluations/artifacts/lambda_sweep_readout.json
if ($LASTEXITCODE -ne 0) { throw "Diagnose fehlgeschlagen ($LASTEXITCODE)" }
Write-Host "=== Zusammenfassung"
foreach ($line in $summary) { Write-Host "  $line" }
Write-Host ("=== {0} Auswertung fertig, {1:N0} s gesamt (A1 und Arena erst nach Ruecksprache)" -f (Get-Date -Format s), ((Get-Date) - $chainStart).TotalSeconds)
