# Arenen der zwei Bezugsstaende gegen g2-b28 (PREREG_entity_shared_base_towers.md par.10, Absatz "REIHENFOLGE"),
# nacheinander auf der CPU: t3 = g2-b53 (Grundform plus A1), t4 = g2-b54 (kleine Lernrate plus A1), je Seed 1 und 2.
# Wartet zuerst auf das letzte Artefakt der Arena t2 Seed 2, damit nie zwei Arenen zugleich laufen.
# Ein vorhandenes Arena-Artefakt haelt die jeweilige Kette an (kein Ueberschreiben); ein Teilartefakt setzt
# paired_gating selbst fort. Start im Terminal-Tab, ohne Pipe:
#   & .\tools\chains\entity_g2_a1_arena_b53_b54_queue.ps1
param([int]$WaitMinutes = 120)
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..\..")
$gate = "evaluations/artifacts/towers_a1_t2_s2_plate_points.json"
$deadline = (Get-Date).AddMinutes($WaitMinutes)
while (-not (Test-Path $gate)) {
    if ((Get-Date) -gt $deadline) { throw "$gate liegt nach $WaitMinutes Minuten nicht; Kette haelt an (melden)" }
    Write-Host "$(Get-Date -Format s) warte auf $gate"
    Start-Sleep -Seconds 60
}
$chain = Join-Path $PSScriptRoot "entity_g2_towers_a1_arena.ps1"
& $chain -Tag t3 -A g2-b28s1 -B g2-b53s1 -Seed 1
& $chain -Tag t3 -A g2-b28s2 -B g2-b53s2 -Seed 2
& $chain -Tag t4 -A g2-b28s1 -B g2-b54s1 -Seed 1
& $chain -Tag t4 -A g2-b28s2 -B g2-b54s2 -Seed 2
Write-Host "=== $(Get-Date -Format s) Arenen t3 und t4 fertig"
