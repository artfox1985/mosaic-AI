# Sockel des g2-Fensters auf der Hauptmaschine: Klassen policy und policy-dice-v2-r1 des Erzeugers g1-b58,
# je 2.000 Partien (models/entity_g2_generation.recipe.json; Aufteilung Nutzer 2026-12-02: die Wert-Schwarm-Klassen
# laufen auf der zweiten Maschine, docs/tessa_remote_generation.md Teil 2). Start nur auf Nutzer-Freigabe
# (2026-12-02: "dann leg mal los mit dem self play des sockels").
#
# Ohne Pipe und ohne Umleitung (CLAUDE.md, "Lange Laeufe NIE in eine Pipe"): die Ausgabe steht im Terminal-Tab.
# Bricht eine Klasse ab, haelt die Kette an; Fortsetzung nur den Rest: --games <Rest> --seed <Basis + fertige Chunks>
# (chunk 50).

$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")

foreach ($class in @("policy", "policy-dice-v2-r1")) {
    Write-Host "=== $(Get-Date -Format s) Start Klasse $class ==="
    python -X utf8 -u self_play.py --recipe models/entity_g2_generation.recipe.json --class $class
    if ($LASTEXITCODE -ne 0) {
        Write-Host "=== $(Get-Date -Format s) Klasse $class ABGEBROCHEN (Exit $LASTEXITCODE), Kette haelt an ==="
        exit $LASTEXITCODE
    }
    Write-Host "=== $(Get-Date -Format s) Ende Klasse $class ==="
}
Write-Host "=== $(Get-Date -Format s) Sockel fertig ==="
