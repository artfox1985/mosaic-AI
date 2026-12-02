# Zugvergleich Tessa @100 gegen @400 auf den eigenen Self-Play-Stellungen
# (PREREG_entity_g2_window.md par.4c Lesart des Nutzers, par.7d Punkt 2).
# Zwei Klassen mit gleichen Seeds nach data/probe_tessa_agreement, danach die
# Auswertung. VORAUSSETZUNG: Wheel mit MOSAIC_RECORD_PLAYED_ACTION (Record-Felder
# played_action/teacher_action); ohne den Knopf bricht der Rezept-Waechter vor
# dem ersten Spiel ab. Start im Terminal-Tab, ohne Pipe und ohne Umleitung.
$ErrorActionPreference = "Stop"
$env:MOSAIC_DATA_DIR = "data/probe_tessa_agreement"
foreach ($c in "agree-s100", "agree-s100-t400", "agree-s100-t800") {
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start $c"
    python -X utf8 -u self_play.py --recipe models/entity_g2_tessa_move_agreement.recipe.json --class $c
    if ($LASTEXITCODE -ne 0) { throw "Zugvergleich $c fehlgeschlagen ($LASTEXITCODE)" }
    Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Ende $c"
}
Write-Host "=== $(Get-Date -Format 'HH:mm:ss') Start Auswertung"
python -X utf8 -u tools/probes/swarm_move_agreement.py --data-dir data/probe_tessa_agreement --student-version v35-b16-agree-s100 --teacher-version v35-b16-agree-s100-t400 --out evaluations/artifacts/tessa_move_agreement_s100_vs_s400.json
if ($LASTEXITCODE -ne 0) { throw "Auswertung fehlgeschlagen ($LASTEXITCODE)" }
python -X utf8 -u tools/probes/swarm_move_agreement.py --data-dir data/probe_tessa_agreement --student-version v35-b16-agree-s100 --teacher-version v35-b16-agree-s100-t800 --out evaluations/artifacts/tessa_move_agreement_s100_vs_s800.json
if ($LASTEXITCODE -ne 0) { throw "Auswertung s800 fehlgeschlagen ($LASTEXITCODE)" }
python -X utf8 -u tools/probes/sims_information_check.py --data-dir data/probe_tessa_agreement --low-version v35-b16-agree-s100-t400 --high-version v35-b16-agree-s100-t800 --out evaluations/artifacts/tessa_sims_information_400_vs_800.json
if ($LASTEXITCODE -ne 0) { throw "Informationspruefung fehlgeschlagen ($LASTEXITCODE)" }
Write-Host "Zugvergleich fertig"
