# 🧩 Mosaic-AI

**A computer opponent that taught itself a board game, and a game you can play against it.**

> **Credit where credit is due:** this is a non-commercial learning and
> research project, a private digital reimplementation of the **_Azul Duel_**
> ruleset (game design by Michael Kiesling, © Plan B Games / Next Move Games),
> written from scratch. **The game design is not mine**; only the engine, the
> neural network and the training pipeline are. The project is not affiliated
> with or endorsed by the publisher and contains none of their artwork,
> rulebook text or other assets. If you enjoy the game, buy the original.

## The game in one minute

Two players, five rounds. Each round you pick coloured tiles from a ring of
factories, stack them in rows on your board, and at the end of the round the
finished rows are pressed into your personal mosaic, a growing 6×6 picture
built from plates. Tiles you cannot use cost you points. After round five,
three scoring plates (picked at random for each game) pay out for the
patterns you built. The higher score wins.

It looks calm, but it is a game of small cruelties: every tile you take is a
tile your opponent cannot, and some information stays hidden (for example the
face of the plates in the draw stack). The full rules, exactly as the engine
implements them, are in [`docs/engine_manual.md`](docs/engine_manual.md).

## How the AI learned to play

It started from a simple hand-written player, a rule-of-thumb program that
plays the game at a basic level (it is also the fixed reference point, 1000,
of the strength scale). Everything beyond that came from practice: the AI
played against itself, a lot, the way a chess prodigy might.

1. **Play.** The current best player plays thousands of games against itself.
   Before each move it does not just guess: it *looks ahead*, trying out
   possible continuations in its head (a tree search) and judging each
   resulting position.
2. **Learn.** A neural network studies those games. It learns two things:
   *which moves look promising* and *who is probably winning from here*.
3. **Compete.** The freshly trained network plays a long match against the
   old champion. Only if it clearly wins does it become the new champion.
4. **Repeat.** The new champion generates the next round of games.

Each trip around this loop is a *generation*. The network gives the search
good hunches, and the search turns those hunches into better moves, which are
in turn better training material for the next network. Between generations
many small improvements added up too (a bigger pool of training games, a
network that predicts the final point margin instead of just win or lose,
better search settings), each one tried and judged before it was kept.

If you want to see how a single move is found, open
[`docs/sumsi_explained.html`](docs/sumsi_explained.html) in a browser. It is
written for readers without a machine-learning background.

## Where it stands

Today's champion beats the earlier ones, and it beats the hand-written
reference player that the whole strength scale is anchored on. The numbers
change with every generation, so they are not copied here. The live picture
(open questions, running experiments, strength curve) is the generated
dashboard: [`docs/dashboard.html`](docs/dashboard.html).

Every experiment is written down *before* it is run, with the rule for how it
will be judged (`evaluations/PREREG_*.md`), so that a result cannot be talked
into something it never was.

## Play against it

The game's interface is currently in German.

**Windows, no setup:** a ready-made bundle can be built with
`python tools/build_release.py`. Unpack it, start `Mosaic-AI.exe`, and the
game opens in your browser.

**From source:** you need Python (with PyTorch and Flask) and the Rust engine
built as a Python package (`engine/`, via [maturin](https://www.maturin.rs/)).
Then:

```bash
python server.py
# open http://localhost:5000
```

Your opponent is the current champion (`models/champion.txt`). In the new-game
dialog you can choose how long it thinks before each move: more thinking time
means a stronger opponent. A built-in debug view (`/debug`) shows what the AI
considered for each move.

## Where things live

| Folder        | What is inside                                                  |
| ------------- | --------------------------------------------------------------- |
| `engine/`     | The game and the search, in Rust, plus the neural network code |
| `tools/`      | Scripts for matches, measurements and analysis (index: [`docs/tools_index.md`](docs/tools_index.md)) |
| `evaluations/`| Experiment plans and results                                    |
| `docs/`       | Rules, explanations, the dashboard, working notes               |
| `static/`     | The web interface                                               |
| `self_play.py`, `train.py`, `server.py` | Generate games, train the network, serve the game |

Where to read on:

- Rules: [`docs/engine_manual.md`](docs/engine_manual.md)
- How a generation is produced: [`docs/generation_loop.md`](docs/generation_loop.md)
- Why the code discards some information on purpose: [`docs/architecture_reference.md`](docs/architecture_reference.md)
- Tuning knobs of the engine: [`docs/knobs.md`](docs/knobs.md)
- Recorded pitfalls and lessons: [`docs/pitfalls.md`](docs/pitfalls.md)
