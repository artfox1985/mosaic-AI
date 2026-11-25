#!/usr/bin/env bash
# P5-Rauchtests der Potential-Varianten (evaluations/PREREG_ppo_entity_training.md par.5, P5).
# Je Arm "name:round:hull_w": round = none | penalty (faellige Rundenstrafe sofort) | estimate
# (Rundenprojektion der Engine, estimated_score); hull_w = Huellenterm in Punkten je Stein (0 = aus).
# Rezept und Match-Seed wie Rauchtest 1 (evaluations/artifacts/ppo_p5_smoke), je 40 Updates ab u00949.
# Aufruf aus dem Repo-Wurzelverzeichnis, z.B.:
#   bash tools/chains/ppo_p5_potential_smokes.sh estimate:estimate:0 hull:penalty:0.25
set -e
for spec in "$@"; do
  IFS=: read -r name round hull <<< "$spec"
  out="evaluations/artifacts/ppo_p5_smoke_${name}"
  echo "=== ${name} (round ${round}, hull_w ${hull}) $(date -Iseconds) ==="
  python -X utf8 -u tools/ppo/ppo_train.py --start-checkpoint models/alphazero_entity-g1-pv.pth \
    --resume evaluations/artifacts/ppo_p2/ppo_u00949.pth --out-dir "$out" --n-envs 512 --reward points \
    --potential-round "$round" --potential-hull-w "$hull" --critic-warmup-updates 3 --updates 990 \
    --kl-decay-updates 25 --pool-snapshot-every 5 --checkpoint-every 10 --temperature-other 0.4 \
    --temperature-tiling 1.0 --opponent-temperature 0.4 --progress-every 1000
  python -X utf8 -u tools/ppo/nosearch_match.py --a "$out/ppo_u00989.pth" \
    --b evaluations/artifacts/ppo_p2/ppo_u00949.pth --pairs 200 --block-size 5 --n-envs 400 --seed 20265801 \
    --name-a "p5${name}_u989" --name-b u949 --log-games --out "$out/match_u989_vs_u949.json"
  python -X utf8 tools/ppo/nosearch_standard_metrics.py "$out/match_u989_vs_u949.json" \
    --out "$out/match_u989_vs_u949_metrics.json"
done
echo "=== fertig $(date -Iseconds) ==="
