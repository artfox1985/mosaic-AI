# Dosispruefung g2 (PREREG_entity_g2_dose_curve.md par.7b, Ausfuehrung 2026-12-03; Nutzer: "setz die verdopplungskurve
# auf und starte", "selbes spiel dann mit dem value kopf", "lass laufen"). Rezept models/entity_g2_dose.recipe.json,
# Listen/Manifeste aus tools/build_dose_curve_g2.py. Je Stufe: Split nachrechnen (Val-Satz muss der von g2-b01 sein),
# Monolith aus den vorhandenen Bloecken zusammenfuegen (kein Neubau), dann 2 Seeds trainieren (GPU; Epochen aus dem Rezept: Policy-Stufen 2, vdose500 5, vdose1000 3).
# Wartet vorher, bis das Tor von g2-b01s1 fertig ist: das Zusammenfuegen ist CPU-Last neben einer Arena.
# Namen (docs/generation_naming.md, Armtabelle par.5b): g2-b19..g2-b22, Modell gN-bXXsN_p (Stand ohne A1, verglichen
# mit g2-b01sN_p Epoche 2). Abbruch eines Trainings: train.py --resume mit demselben --name.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")

$rx = 'paired_gating|arena_column_probe|plate_points_from_arena'
$idle = 0
while ($idle -lt 3) {
    $busy = @(Get-CimInstance Win32_Process | Where-Object { $_.Name -match 'python' -and $_.CommandLine -match $rx }).Count
    if ($busy -eq 0) { $idle++ } else { $idle = 0 }
    if ($idle -lt 3) { Start-Sleep 60 }
}
Write-Host "=== $(Get-Date -Format s) Maschine frei, Start Dosispruefung"

$cacheEnv = @{ MOSAIC_FEATURES_FROM_RUST = "1"; MOSAIC_IGNORE_POLICY_TARGET_VALID = "1"; MOSAIC_MASK_DICE_PHASE_VALUE = "1";
    MOSAIC_MARGIN_NOW_BOOKED = "1"; MOSAIC_CACHE_MARGIN_DIST = "1"; MOSAIC_MOON_TARGET_SOURCE = "label" }
$stages = @(
    @{ arm = "g2-b19"; cls = "pdose600"; list = "data/window_entity_g2.txt"; vf = "0.0154"; carrier = "policy_carrier_manifest_entity_g2_pdose600.json" },
    @{ arm = "g2-b20"; cls = "pdose2000"; list = "data/window_entity_g2.txt"; vf = "0.0154"; carrier = "policy_carrier_manifest_entity_g2_pdose2000.json" },
    @{ arm = "g2-b21"; cls = "vdose500"; list = "data/window_entity_g2_vdose500.txt"; vf = "0.036364"; carrier = "policy_carrier_manifest_entity_g2.json" },
    @{ arm = "g2-b22"; cls = "vdose1000"; list = "data/window_entity_g2_vdose1000.txt"; vf = "0.025"; carrier = "policy_carrier_manifest_entity_g2.json" }
)
$refVal = (Get-Content data/window_entity_g2_val.txt | Where-Object { $_ -and -not $_.StartsWith('#') }) -join "`n"
$dataAbs = (Resolve-Path data).Path

foreach ($s in $stages) {
    $env2 = $cacheEnv.Clone(); $env2["MOSAIC_CARRIER_MANIFEST"] = $s.carrier
    foreach ($k in $env2.Keys) { Set-Item "Env:$k" $env2[$k] }
    $trainList = "data/window_entity_g2_$($s.cls)_train.txt"
    $valList = "data/window_entity_g2_$($s.cls)_val.txt"
    $split = python -X utf8 tools/window_train_split.py --file-list $s.list --val-frac $s.vf --val-pool '^selfplay_g1-b58-policy_' --encoder 2d --value-target-variant nortv --train-list-out $trainList --val-list-out $valList
    if ($LASTEXITCODE -ne 0) { throw "Split $($s.cls) fehlgeschlagen" }
    $split | ForEach-Object { Write-Host $_ }
    $val = (Get-Content $valList | Where-Object { $_ -and -not $_.StartsWith('#') }) -join "`n"
    if ($val -ne $refVal) { throw "Val-Satz von $($s.cls) weicht vom Val-Satz von g2-b01 ab" }
    $key = ([regex]::Match(($split -join "`n"), 'Trainingsanteils: ([0-9a-f]{12})')).Groups[1].Value
    if (-not $key) { throw "kein Schluessel aus dem Split von $($s.cls)" }
    $mono = Join-Path $dataAbs ".cache_$key.h5"
    if (-not (Test-Path $mono)) {
        Write-Host "=== $(Get-Date -Format s) Zusammenfuegen $($s.cls) -> .cache_$key.h5"
        python -X utf8 -u tools/build_cache_incremental.py --data-dir $dataAbs --encoder 2d --value-target-variant nortv --workers 6 --file-list $trainList --merge-out $mono
        if ($LASTEXITCODE -ne 0) { throw "Zusammenfuegen $($s.cls) fehlgeschlagen" }
    }
    foreach ($k in $env2.Keys) { Remove-Item "Env:$k" -ErrorAction SilentlyContinue }
    foreach ($seed in 1, 2) {
        $name = "$($s.arm)s$($seed)_p"
        Write-Host "=== $(Get-Date -Format s) Start $name"
        python -X utf8 -u train.py --recipe models/entity_g2_dose.recipe.json --class $s.cls --name $name --seed $seed
        if ($LASTEXITCODE -ne 0) { throw "Training $name fehlgeschlagen ($LASTEXITCODE)" }
    }
}
Write-Host "=== $(Get-Date -Format s) Dosispruefung fertig"
