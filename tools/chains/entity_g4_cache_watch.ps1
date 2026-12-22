# g4: Datei-Cache-Bloecke mitlaufend zur Erzeugung bauen (PREREG_entity_g4_experiment_plan.md par.11d)
#
# Nutzer 2026-12-21: "lass den incrementellen cache bauer daneben laufen". Baut je .pkl in data/ den
# Datei-Block (`tools/build_cache_incremental.py --watch`), damit der Fenster-Cache bei Ende der Erzeugung
# nur noch zusammengefuegt wird. Nebenlast neben der Erzeugung (bewusst, Nutzer-Wort); darum wenige Worker.
#
# Umgebung = fester Eingang ALLER g4-Netze: Rezept von g3-b31s1 (Manifest
# models/manifest_train_g3-b31s1_p_20261220_031329.json, Block "MOSAIC_*") plus Zwischenstufen-Block
# MOSAIC_PENDING_STAGE_FEATURES 1 (g4-Plan par.7 Nr. 12, Breite 1127 = loeserfrei mit Block, Chip-Gedaechtnis
# und Buchung, `PREREG_entity_input_sight_gaps.md` par.7d). Ein Arm der Planform par.5a, der
# weitere Cache-Felder schaltet, braucht eigene Bloecke.
#
# Status: logs/g4_cache_watch.status
param(
    [int]$Workers = 2,
    [int]$WaitSeconds = 300,
    [int]$IdleStop = 36,
    # Nicht leer: KEIN Watch, nur genau diese Dateien bauen (`build_cache_incremental.py --file-list`). Noetig, sobald die
    # Erzeugung fertig ist: der Watch ueber ALLE .pkl in data/ bricht an Alt-Korpora ohne `hidden_bonus_chip_kinds` ab.
    [string]$FileList = ""
)
$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent (Split-Path -Parent $PSScriptRoot))
$status = "logs/g4_cache_watch.status"
function Write-ChainStatus([string]$text) {
    Set-Content -Path $status -Value "$text $(Get-Date -Format s)" -Encoding utf8
}

$env:MOSAIC_FEATURES_FROM_RUST = "1"
$env:MOSAIC_NO_SOLVER_INPUTS = "1"
$env:MOSAIC_FEATURE_FORMULA = "2"
$env:MOSAIC_CHIP_MEMORY_FEATURES = "1"
$env:MOSAIC_PENDING_STAGE_FEATURES = "1"
$env:MOSAIC_MARGIN_NOW_BOOKED = "1"
$env:MOSAIC_CACHE_MARGIN_DIST = "1"
$env:MOSAIC_CACHE_ROOT_MARGIN_MOMENTS = "1"
$env:MOSAIC_IGNORE_POLICY_TARGET_VALID = "1"
$env:MOSAIC_MASK_DICE_PHASE_VALUE = "1"
$env:MOSAIC_MOON_TARGET_SOURCE = "label"

Write-ChainStatus "laeuft watch (Workers $Workers, Wartezeit $WaitSeconds s, Abbruch nach $IdleStop leeren Durchgaengen) seit"
if ($FileList -ne "") {
    python -X utf8 -u tools/build_cache_incremental.py --data-dir data --encoder 2d --value-target-variant nortv `
        --workers $Workers --file-list $FileList
} else {
    python -X utf8 -u tools/build_cache_incremental.py --data-dir data --encoder 2d --value-target-variant nortv `
        --workers $Workers --watch --wartezeit $WaitSeconds --leerlauf-abbruch $IdleStop
}
if ($LASTEXITCODE -ne 0) {
    Write-ChainStatus "FEHLER Exit $LASTEXITCODE"
    exit $LASTEXITCODE
}
Write-ChainStatus "fertig"
