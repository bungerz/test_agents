# Growing worlds on your own computer

The processor does all the work, one world on each core. The graphics card is not used.

## Once

1. Install Git (https://git-scm.com) and Rust (https://rustup.rs). On Windows the Rust installer also offers Microsoft's C++ build tools: accept them.
2. Fetch the project and build it:

```bash
git clone -b claude/wizardly-noether-fd36bo https://github.com/bungerz/test_agents
```

```bash
cd test_agents
```

```bash
cargo build --release -p lab
```

## Grow worlds

```bash
cargo run --release -p lab -- many --seeds 1-12 --years 2000 --cores 6 --out worlds
```

- `--cores` is how many worlds grow at the same time. Fewer leaves the computer free for other things.
- Stop with Ctrl+C or switch the computer off at any time. The same command carries on. At most the last 25 years of each world are grown again.
- `worlds/summary.txt` always shows how high each world stands. `worlds/s1.json` and the like hold the histories for the page.
- After a new version of the program, choose another `--out` folder. Old worlds are never carried on with new rules.

**For round 1** (from 25 December 2026): the second half of the twenty worlds that count. Do not change the numbers, otherwise they cannot be counted.

```bash
cargo run --release -p lab -- many --seeds 1010-1019 --size 12 --years 600 --keep 100 --cores 6 --out round1
```

Many futures of one saved world:

```bash
cargo run --release -p lab -- many --from worlds/s3-500.bin --futures 20 --years 1000 --out futures
```

## Good to know

- The same seed gives the same history again on the same kind of computer. Another system may round some numbers differently, and then the same seed can grow into another history. Saved worlds can be moved between computers.
- A world of 20,000 people is saved in roughly 80 MB, and one copy is kept every 500 years. `--keep 0` keeps only the newest.
