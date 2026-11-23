"""PPO fuer die Entity-Linie (evaluations/PREREG_ppo_entity_training.md, Stufe P0).

Module:
  batch_env_api  -- duenne Huelle um `mosaic_rust.BatchEnv` (Arrays aus Bytes, Phasen-Codes)
  ppo_math       -- reine Rechenbausteine (GAE, Clip-Ziel, Entropie, KL, Gewichtsplan), ohne Engine
  ppo_train      -- die PPO-Schleife (Rollouts auf der GPU, Gegnerpool, KL-Anker, Manifest)
"""
