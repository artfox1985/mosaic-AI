# A1 fuer die zwei Bezugsstaende g2-b53 und g2-b54 (PREREG_entity_shared_base_towers.md par.10, Absatz
# "REIHENFOLGE"), nacheinander auf der GPU. Wartet zuerst, bis A1 fuer g2-b57 Seed 2 fertig ist (dessen Spec ist
# der letzte Schritt jener Kette), damit nie zwei A1-Laeufe zugleich auf der GPU liegen.
#   g2-b53sN = g2-b38sN Epoche 2 (Grundform 128 kalt, 5e-05) plus A1, freie Logits, hartes Ziel
#   g2-b54sN = g2-b42asN am besten Stand (Seed 1 Epoche 6, Seed 2 Epoche 7; 1,5e-05) plus A1, Block-Lernrate 5e-05
# Start im Terminal-Tab, ohne Pipe:
#   & .\tools\chains\entity_g2_a1_b53_b54_queue.ps1
param([int]$WaitMinutes = 60)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$gate = "models/g2-b57s2.spec.json"
$deadline = (Get-Date).AddMinutes($WaitMinutes)
while (-not (Test-Path $gate)) {
    if ((Get-Date) -gt $deadline) { throw "$gate liegt nach $WaitMinutes Minuten nicht; Kette haelt an (melden)" }
    Write-Host "$(Get-Date -Format s) warte auf $gate"
    Start-Sleep -Seconds 60
}
$chain = Join-Path $PSScriptRoot "entity_g2_towers_a1.ps1"
& $chain -Source g2-b38s1_ep2 -Version g2-b53s1 -Recipe models/entity_g2_b35.recipe.json -RecipeClass phase2_w128 -Seed 1
& $chain -Source g2-b38s2_ep2 -Version g2-b53s2 -Recipe models/entity_g2_b35.recipe.json -RecipeClass phase2_w128 -Seed 2
& $chain -Source g2-b42as1_ep6 -Version g2-b54s1 -Recipe models/entity_g2_b42.recipe.json -RecipeClass phase2_b42a -Seed 1 -BlockLr 0.00005
& $chain -Source g2-b42as2_ep7 -Version g2-b54s2 -Recipe models/entity_g2_b42.recipe.json -RecipeClass phase2_b42a -Seed 2 -BlockLr 0.00005
Write-Host "=== $(Get-Date -Format s) A1 fuer g2-b53 und g2-b54 fertig"
