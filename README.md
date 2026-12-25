# A civilisation that has to build everything itself

A few people who only gather food and walk on when they are hungry, in a rich nature. Nobody gives them farming, property, trade, money, cities, armies, law, states, companies or science. If any of these appear, people must have built them, one thing leading to another.

The one rule for whoever writes the program: **I write how people learn, never what they learn.**

## Where to look

| | |
|---|---|
| [docs/public/index.html](docs/public/index.html) | a page for everybody: how these people think and make words, what they found, what went wrong |
| [docs/public/code.html](docs/public/code.html) | a page for software engineers: how the code works, what passed and what did not |
| [docs/GIVEN.md](docs/GIVEN.md) | everything that *is* given to these people, so that nobody has to take it on trust |
| [docs/DIARY.md](docs/DIARY.md) | what was tried, which checks passed and which did not |
| [docs/RUN.md](docs/RUN.md) | how to grow a world, read its report, and find out what mattered |
| `results/` | the rounds: reports of the worlds, all of them, also the dull ones |
| [first-world/](first-world/README.md) | the first attempt, closed on 25 December 2026: what grew in it, and what not to trust |

## Try it

```bash
cargo build --release
```

```bash
./target/release/run grow --seed 1 --size 16 --bands 12 --years 500
```

This takes a few minutes and writes `worlds/world-1.md`, a report in plain words.

## How it is built

- `nature/`: land, weather, stuff and what can be done to it, plants, animals, bodies. Worked out from numbers measured on Earth.
- `people/`: how homes live, notice, learn, copy, deal with each other and agree. No word of people's rules stands in it (a test sees to that).
- `run/`: growing, the report, the comparison "take it away", the checks.
