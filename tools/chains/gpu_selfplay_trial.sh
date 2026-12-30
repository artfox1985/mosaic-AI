#!/usr/bin/env bash
# Probelauf der Kartenfassung, zugleich erster Teil der g5-Erzeugung (evaluations/PREREG_gpu_selfplay_collector.md par.10).
# START NUR, WENN DER NUTZER DIE g5-ERZEUGUNG FREIGEGEBEN HAT. Exklusiv: kein Training, keine Arena daneben. Rund 2,5 h.
# Im Terminal-Tab mit Git Bash aus dem Projektordner starten:  bash tools/chains/gpu_selfplay_trial.sh
# Partien nach data/g5_first_part (erst nach bestandener Pruefung nach data/), Protokolle nach logs/gpu_selfplay_trial/.
set -u
cd "$(dirname "$0")/../.." || exit 1
OUT=logs/gpu_selfplay_trial; STATUS=logs/gpu_selfplay_trial.status; DATA=data/g5_first_part
[ -e "$DATA" ] && { echo "ABBRUCH: $DATA gibt es schon (nicht neu starten, fortsetzen)"; exit 2; }
env | grep -q '^MOSAIC_' && { echo "ABBRUCH: MOSAIC_*-Variablen in der Shell"; exit 2; }
mkdir -p "$OUT"
export MOSAIC_DATA_DIR=$DATA
pwsh -NoProfile -Command 'while($true){ Get-Process python -EA 0 | ? {$_.WS -gt 300MB} | % { "{0:HH:mm:ss} {1} WS={2:n1} CPU={3:n0}" -f (Get-Date),$_.Id,($_.WS/1GB),$_.CPU }; "{0:HH:mm:ss} frei={1:n1}" -f (Get-Date),((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory/1MB); Start-Sleep 15 }' > "$OUT/memory.log" &
WATCHER=$!
trap 'kill $WATCHER 2>/dev/null' EXIT

step() {  # step <Name> <Befehl...>: Status, Ausgabe sichtbar, Abbruch bei Fehler
  local name=$1; shift
  echo "laeuft $name seit $(date +%FT%T)" > "$STATUS"; echo "=== $name $(date +%T)"
  "$@" || { echo "FEHLER $name $(date +%FT%T)" | tee "$STATUS"; exit 1; }
}
selfplay() {  # selfplay <Klasse> <Partien> <Seed> [weitere Optionen]
  local class=$1 games=$2 seed=$3; shift 3
  python -X utf8 -u self_play.py --recipe models/entity_g5_generation.recipe.json --class "$class" --games "$games" --seed "$seed" "$@"
}

step kartenbau python -X utf8 -u tools/build_gpu_engine.py
step anker env PYTHONPATH=engine/gpu_engine python -X utf8 -u tools/verify_frozen_heuristic.py --artifact-dir models/frozen_heuristics/hv1_wega --out "$OUT/anchor.json"
step karte_policy selfplay s1-policy 2000 20500000 --threads 250 --chunk 500 --gpu
step prozessor_policy selfplay s1-policy 200 "$(python selfplay_seed_log.py g4-b20s1-policy)"
step karte_early4 selfplay s1-early4 500 20504000 --threads 250 --chunk 500 --gpu
step prozessor_early4 selfplay s1-early4 50 "$(python selfplay_seed_log.py g4-b20s1-early4)"
echo "fertig $(date +%FT%T)" | tee "$STATUS"
