# Changelog

## Unreleased

Engine 2.1.0 (minor): a search without a spec file no longer applies the floor-line term (weight 0.3
until now). Nets whose spec sets the weight to 0, the current champion included, play the same moves.

- Removed the batched-inference interleaving of several search threads (`MOSAIC_INTERLEAVE_*`) and engine bindings
  without callers.
- Search analysis reports `mean_depth`, the average number of moves looked ahead per simulation; experimental spec field
  `chip_chance_sims_factor` searches longer while bonus chips are still hidden (off by default).
- Experimental spec field `chip_probabilities`: bonus chips revealed inside the search enter the network as probabilities
  instead of a guessed color, and the end of drafting is averaged over the possible chips (off by
  default). Without search-side tiling the averaged input is used there too, at no measurable extra cost.
- Experimental spec field `stack_outcome_growth`: the number of sampled dome stack draws grows with the visits instead of
  stopping at a fixed 8 (off by default).
- Removed dead search parts: the unused chip prior (`chip_policy_prior`), five spec fields no search ever read and four permanently
  disabled switches; games are unchanged and old spec files still load (`chip_policy_prior` only as 0).
- Removed averaging over several guessed worlds and three hand-set evaluation terms (`implicit_minimax_alpha`,
  `long_row_init_shaping_w`, `score_utility_c`/`score_utility_b`); all were off, and old spec files still load with weight 0.
- Removed the floor-line term in the search value (`floor_shaping_w`); older opponents such as Tessa keep it in their own wheel.
- Removed the old PUCT search path, which had been switched off since the Gumbel search, and eight engine bindings without callers.
- Removed two measured and rejected input experiments: the supply/demand block and the `final_margin` cache field.
- Removed the Python twin of the feature builder; features always come from the engine. Runs that did not set
  `MOSAIC_FEATURES_FROM_RUST=1` get new cache names.
- Removed the trajectory bootstrap, the Kendall loss weighting, the moon head and the margin-form switches of
  `train.py` that the champion recipe does not use, and `self_play.py --depth`. Removed options and environment names
  are rejected with a message (`engine/py/retired_towers.py`).
- All difficulty levels now play in the current engine; the frozen engine of each network only names its moves. The
  opponents play the same moves as before. The debugger computes the search of a move when it is opened.
- Server: errors now carry an HTTP status (400, 404, 409, 500) instead of 200, requests for a foreign host name are
  rejected, and the log of a running game stays redacted until the engine says the game is over.
- Server: every request that changes a game waits for the previous one, so a game can no longer be rated twice; coach
  feedback switched on during a game now counts as help and leaves that game unrated.
- The free heuristic opponent of the API now searches a guessed world instead of the real hidden dome tiles and bonus
  chips. Difficulty level 1 (the frozen anchor) is unchanged.
- Net: optional form with small factories and dome tiles as tokens of their own, one set of weights per kind (`mosaic.shared_items`); existing nets are unchanged.
- Search: optional chance node for revealed bonus chips (`chip_chance`, off by default; games are unchanged without it).
- Search: optional early end of a search whose best move is clearly ahead (`early_stop`, off by default), plus a mode that
  only records when it would have stopped.
- Search: optional exact final score instead of the network value where the drafting of round 5 ends (`round5_exact_leaf`,
  off by default).
- Self-play: `--gpu` evaluates the network on the graphics card, using a separate engine build (`tools/build_gpu_engine.py`); the
  installed engine and all games without the option are unchanged.
- Difficulty levels: every level now plays exactly the search settings its Elo was measured with; the Master level no longer uses
  the tiling enumeration at the search leaf.
- Self-play: third value of `--tau-tiebreak-q` plays the original Gumbel rule (root noise + log prior + search value among
  the finalists); off by default, used by the g5 generation recipe.
- Training: `--permute-factories` renumbers the four small factories at random per row; off by default.
- Training: the policy target is now the search distribution itself; it was squared before. Window and file caches are
  rebuilt, and policy losses are not comparable with earlier runs.
- Self-play no longer computes the moon order target, and training caches no longer store it: no network has learned it
  since the moon head was removed. Old records and caches stay readable.
- Training: a window cache built from replaced files of the same name, a validation list that does not match `val_frac`
  and a resume with a changed value target now stop with a message.
- Faster native network inference: two positions share one pass over the weights; results are bit-identical (`2394f94a`).

## v2.0-alpha-g4 (2026-12-28) -- champion `g4-b20s2` ("Sumsi"), engine 2.0.0

Major bump under the versioning rule in `CLAUDE.md` ("Versionsnummer der Engine"): the game itself changed since
`v1.1-alpha35`.

### Champion and opponents
- New champion: `g4-b20s2`, a network of the entity (attention) line, replaces `v35-b16` ("Tessa"). In a paired
  arena of 400 games it won 379:21 against the frozen Tessa (`PREREG_entity_g4_experiment_plan.md`, run t166).
- Six difficulty levels: the frozen Elo anchor ("Computer"), Tessa and the new champion ("Sumsi"). Every shipped
  network plays with the engine it was measured on (`6994ddf8`, `f040aa80`, `9b5bd81b`).

### Game and interface
- The Windows package no longer ships the rules manual; the tutorial game and video explain the rules. The launcher no
  longer crashes when its output is redirected to a file.
- Tutorial game: a guided first game on the easiest level, click by click in rounds 1 and 2, the three best moves in
  rounds 3 and 4 (`4ccb3615`, `e2ab1091`).
- Tutorial video (German) offered on first start (`ba411328`).
- Hints always come from the strongest level with a doubled search budget; feedback also covers moves outside the
  suggested ones (`e0be8a82`, `6cf4d2d4`).

### Rules (major)
- Drawing dome tiles from the stack: "stop" is now a move of its own, and the faces of the drawn tiles become visible
  only after it (`0ae4e120`).
- The opponent sees only the types of drawn tiles, not their designs; the browser view is now per seat (`bdadd7e5`,
  `359eac5f`), and the search no longer knows the designs in the opponent's returned block (`3878bc3f`).
- Large factory: the single-colour fill stands only if bag and tower together cannot supply two colours (`13013813`).

### Network contract (minor on its own)
- Action space 414 -> 467, contract hash `6ef829e564c58bd5` -> `a1741081e1b02a96`.

### Search (minor on its own)
- Determinisation draws the top stack tile uniformly among its type and reshuffles the rest (`8f08374b`).
- The solver preview outside the tiling phase ignores the row lock of the previous round (`1321c799`).
- The geometric-envelope term and its twelve `MOSAIC_*` knobs are gone. Specs that carry its fields still load while
  all three weights are 0; a spec that switches it on is rejected (`d6b5d393`).

### Self-play (patch on its own, default off)
- New knob `MOSAIC_DEVIATE_MIN_LEGAL`: a Weg-C deviation site with fewer options than the threshold is redrawn later
  in the same round instead of forcing the only alternative; reported as `deviate_min_legal` in `engine_config_json`
  (`3657117a`).
- `world_check` removed from the search (`d208914a`).
- Weg-C deviations and excursions rate their candidates on a determinised state; before, a candidate that emptied a
  factory showed the net the real hidden chip (`d9e80110`).

### Fixes and per-side search fields (default off)
- New spec field `round_sims_factor`: multiplies the search budget in rounds 1 to 4 (`d9e80110`).
- Round-5 solver: when one move reveals two bonus chips at once it now branches over all possibilities instead of using
  the real chips (`d9e80110`).
- `round5_tiling_enumeration` now also applies in the GUI step and the referee, not only in the arena (`d9e80110`).
- The move validator now rejects a partial moon take sent through the API or a tool. Not a rule change: the interface
  had already stopped offering it in `v1.1-alpha35`, and the AI never generated it (`dfe62c11`).
- A rejected stack choice no longer ends the draw; the number of dome tiles placed this round survives the JSON
  round trip; the debug view shows the root value the search uses (`d9e80110`).
- The round-5 completion choice (`round5_tiling_enumeration`, `tiling_leaf_round5`) now counts the floor penalty of
  pattern rows that lose their space through the chosen completion (`60c8c718`).

### Removed
- The ORT-CUDA inference path, the stage-3 arena, the hybrid (two-net) arena with `tools/hybrid_paired_arena.py`,
  diagnostic bindings without a Python caller and the round-transition leaf variant B. Specs that carry
  `round_transition_leaf` still load while it is 0 (`94aa9829`).
- The self-play excursion (a second playout from a sampled position of the main game) with its four knobs and
  probes; old recipes that name `excursion_*` no longer run with the current `self_play.py` (`2141e054`).

The list covers rules, contract and the search fixes found while checking the rules; it is not a full log of the
search work since the last release.

## v1.1-alpha35 (2026-10-09) -- final release, champion "Tessa" (`v35-b16`)

Compiled from the commit subjects between `v1.0-alpha31` and `HEAD`
(2026-09-22 .. 2026-10-09); numbers are quoted from those subjects, not
re-measured. Generations `v32` to `v35`. The project is closed with this
release; `v35` is the last generation.

### Champion line
- `v32-b01` replaces `v31-b01` (2026-09-25).
- `v34-b01` promoted (2026-10-03): round 5 via the net (Elo 1595 at promotion, 1575 after
  the final ladder refit).
- `v35-b16` promoted (2026-10-09): stacked policy carriers (the `b10` carrier
  plus `b09` games), the strongest edge of the series (64.2 %, block-z +6.63).
  Elo 1660 [1607; 1713]. Released as `Mosaic-AI_v1.1-alpha35.zip`; no
  `b16` vs `b10` edge was run (user decision).

### Engine and search
- Round 5 played by the net, and generated with 400 round-5 sims from `v35` on
  (beats the iterative solver built for comparison, 480:320 in play);
  per-side round-5 sims; step limit instead of wall clock; `completed` flag in
  the arena.
- Tree reuse (spec field `tree_reuse`, switch `tree_reuse_round5`): carries
  narrowly in `b17` vs `v34-b01` (three seeds, 53.1 %, block-z +2.22), but is
  OFF in the champion spec; `b18` (`b16` + tree reuse) showed no visible gain.
- Final scoring: scoring-tile points are summed first, then capped once (#17).
- Engine findings from code review 2: range checks, stage-3 step limit, env
  parser, edges. Server package: mover check, atomic game switch, robust bodies.
- The GUI AI plays as measured (node gate in the browser too); the moon move
  shows its piece count; drawn stack tiles show only their back until `stop`.

### Self-play and training
- Asymmetric self-play: only the dice class W (random dome tile in round 1,
  2,000 games in the `b02` window) made it into the final window; tree chance
  nodes for the dice side. The disruptor and exploiter classes and the
  foreign-style opponent were built but did not carry.
- Q tie-break (mode 2) at generation, `value-deviate` and `value-excursion`
  (4,000 games each @400), KL branch kept in `v35` (user decision).
- Experimental knobs, built and measured, not part of the champion recipe:
  bootstrap source, horizon rounds and margin scale (`MOSAIC_*`);
  `train.py --weight-average ema|swa`.
- `v35` series: `b02` carries gate 1 (pooled 596:454, block-z +4.07); `b09`
  (policy volume, +4,000 games @400) pooled 390:270 = 59.1 %; `b10` swarm as
  policy carrier 60.9 %. Trajectory variants `b11` to `b15`, `b08b`, `b15`
  full width and weight averaging: no lever against `b02`. `b19` (`b16` +
  trajectory k=1) and `b18` (`b16` + tree reuse): no lever against `b16`.
  The lever was the policy carriers (`b10`, `b09`, stacked in `b16`), not a
  value-target variant.
- Claude games `g08` to `g12`: `g08-g10` vs `v31-b01` 1:2; `g11/g12` vs
  `v35-b10` 54:48 and 38:30 for the net.

### Measurement tooling
- Run manifest carries spec content and sha256; paired gating with per-block
  progress and `--resume`; net choice by manifest; block-z and gating
  parameters fixed (review package "Messkette").
- Frozen nets dropped from the repo and history rewritten: 227.5 to 33.7 MiB.
  pre-push hook: unknown base now checks fully; interpreter fallback via `py`
  and `PYO3_PYTHON`.
- Anchor invariance green on wheel 1.1.0.

### Docs
- Explainer "How Tessa Thinks" (`docs/tessa_explained.html`); STATUS rewritten
  as closing report; three preregs closed; daily backup task deactivated.

## v1.1-alpha31 (2026-09-21)

No engine behaviour change against `v1.0-alpha31`: the anchor still reproduces
its reference run move for move, and the contract hash is unchanged.

### The reason this release exists

**The cache-key defect described under v1.0-alpha31 is fixed.** The key now
carries each chip's colour set as a bitmask in hand order, which is immune to
the order *within* a chip while keeping the order *across* chips that the
greedy fallback depends on. That is the one behaviour-relevant change; it
affects which memoised tiling result is returned, so a game may now follow a
different line than under v1.0.

### Everything else
- Bundles are named `Mosaic-AI_v<version>-alpha<generation>.zip`, so a version
  bump is visible in the file name instead of overwriting a shipped one.
- Repository cleanup: 62 raw `pickle.load` sites in 61 tools moved to
  `corpus_io` (43 of them were failing outright on gzip corpora); the exact
  two-sided binomial test consolidated from 18 copies under four names into one
  module, with all 126 recorded McNemar p-values reproducing exactly; spec
  fields mapped to engine knobs in one place, guarded by a test that reads
  `KNOWN_FIELDS` out of the Rust source; the "is the machine free" guard fixed
  in the one of five copies that could not see a running `cargo` build.
- Nine dead `engine/examples/` probes and three stale end-to-end scripts
  removed. The HTTP routes of `server.py` have no automated coverage as a
  result -- the scripts were red because their own move choice predates the
  node types added in `v30`.
- Tool tests 147 -> 206.

### Measurements added after the tag

Two probes that had not run since `v24-b06` were brought back and run against
the final champion.

- **Round-4-end calibration (R4b).** The old finding, "both heads blind to
  exact round-4-end information, R2 ~ 0", no longer holds: the value head
  reaches R2 = 0.414 against an exact ground truth, and the sign anchor hits
  71.4% where it used to be a coin flip at 50.0%. New finding in its place: the
  points head now *overshoots* -- it spreads with sd 40.2 against a true 18.8.
- **A probe of where the information is lost** answers that cleanly: a linear
  read-out of the 512-wide trunk recovers LOO-R2 = 0.940 against a ceiling of
  0.983, while the same probe on the raw input recovers 0.087. The
  representation is there and the read-out destroys it -- and that was already
  true for the v20-era model (trunk 0.912). The bottleneck is neither the
  encoder nor trunk capacity.
- **Round-5 calibration (R5)**, and this one is a genuinely paired comparison:
  same frozen eval set, same settings, and the fitted curve came out
  bit-identical to the historical runs. The value head's damping shrank from
  0.086 to 0.146 -- smaller, but nowhere near the unbiased 1.0. Its points head
  moved from 0.973 to 1.088, the same sign change as in R4b.

None of these changed a line of engine code; they are measurements of the
shipped champion. Details and caveats (most of the comparisons are *not*
paired) in `evaluations/PREREG_r4_value_calibration.md` and
`PREREG_r5_value_calibration.md`.

## v1.0-alpha31 (2026-09-20)

Compared to **v0.1-alpha21** (2026-08-15). 1,274 commits, ten generations
(`v22` through `v31`), 69 new pre-registrations.

### Playing strength

The champion went from `v21_2d_brierbest` to **`v31-b01`**, shown in the game as
**Tessa**. On the current ladder both stand measured against the same fixed
point (`models/frozen_heuristics/hv4_anchor`, Heuristic@150 = 1000):

| | Elo | 95% CI | rated games |
| --- | --- | --- | --- |
| `v21_2d_brierbest@400` | 1193 | [1150, 1236] | 500 |
| `v31-b01@400` | 1458 | [1414, 1510] | 1,000 |

**+265 Elo, non-overlapping intervals.** Read the two numbers off the same
table, not off the two READMEs: the v21 release reported Elo 1358 against the
*previous* anchor, and ratings are not comparable across an anchor boundary.
Earlier segments are kept in `archive/elo_history_pre_*.csv`.

`v31-b01` was promoted on four edges, none of them stopped early: 461:339 over
two seeds against the previous champion, 45:5 against the anchor, and 79:71
against `v29-b09` two generations back. That last edge sits well below what the
other two predict; it is recorded as an open anomaly rather than smoothed over.

`v31` was called the final generation when this tag was cut. It is not:
`v32` was released to proceed on 2026-09-22.

### Engine and rules

- **Dome-stack information sets.** The search used to reshuffle the whole dome
  stack on every call, forgetting the order it had itself chosen when putting
  tiles back. Fixed; the search now keeps what a player legitimately knows. A
  human playing the GUI found this, not the measurement pipeline -- an error in
  a *shared* world model cancels out between two agents and costs zero Elo at
  any sample size. Places where the code discards information on purpose are
  now listed in `docs/architecture_reference.md`.
- **Two engine corrections moved the anchor's own moves** and each opened a new
  ladder segment: the min-node move ordering in the round-5 solver (2026-08-21,
  `PREREG_round5_minfix_elo_reset.md`) and the phantom-tile fix, which re-anchored
  the ladder on `hv4_anchor` (2026-09-12). Ratings are not comparable across such
  a boundary; the old registers are kept as
  `archive/elo_history_pre_r5fix.csv` and `archive/elo_history_pre_phantomfix.csv`.
  Since the second segment the anchor ships its own wheel, so an engine change
  can no longer move the fixed point, and every change is checked against it move
  by move.
- **Bonus chips are canonical.** Colour pairs such as black/blue and blue/black
  were distinct objects; they are one now, in the engine and in the GUI.

### Model input and action space

- `INPUT_SIZE` **708 -> 888**: stack-top and plate-type visibility, floor-line
  colours, phantom shares, a 39-value sight block, a 90-value tiling projection
  and the player's own ordered designs. The encoder stays additive, so older
  ONNX models remain loadable.
- `NUM_ACTIONS` **406 -> 414**: choosing which colour to take off the moon stack
  (406-410) and which tile to return first (411-413) are explicit decision nodes
  now instead of being resolved implicitly.

### Questions settled

- **Cold start costs strength.** `v30-b01` and `v30-b02` trained on the same
  replay window, same monolith, same seed and same recipe, differing in one
  factor: 404:396 = 50.50% cold (block-z +0.28, H0) against 443:297 = 59.86%
  warm (block-z +5.36). A gap of 9.36 percentage points
  (`PREREG_v30_window.md` par.9).

### Measurement discipline

- **The anchor cannot drift any more.** Since the second ladder segment the
  anchor ships its own wheel, and every engine change is checked against it move
  by move before any rating is compared across it.
- Every measurement run records its own wall-clock, CPU time, thread count and
  per-unit cost in its artifact, because `STATUS.md` gets trimmed and durations
  kept only there rot.
- 701 library tests and 22 tool-test files, run by the pre-commit hook.

### Packaging

- Engine version **0.1.0 -> 1.0.0**, in both version sources
  (`engine/Cargo.toml` and `engine/pyproject.toml`) -- maturin reads the
  latter, the Rust code the former, and setting only one of them has no effect.
- Portable bundle built from `models/champion.txt`, named
  `Mosaic-AI_<champion>_<date>.zip`.
- Substantial GUI work: 3,044 lines added and 375 removed across the frontend
  and `server.py`.

### Known issue in this tag

The tiling solver's cache key treats two hands holding the same multiset of
bonus chips in a different order as equal. It only bites above
`CHIP_ALLOC_CAP` (14) held chips, where the exact enumeration falls back to a
greedy one that picks by hand index; below that the key is correct. It affects
which memoised tiling result is returned, not which moves are legal.
