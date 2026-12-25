# Handbook: how to run a round

For whoever runs these worlds, a person or a smaller model. You need nothing but this page. You **run, read and report**. You do not change anything in `nature/` or `people/`.

## What this is

A few people who only gather food live in a world worked out from nature. They notice, remember, try things, copy each other and make agreements. Nobody tells them about fields, trade or states. We want to see what they build by themselves, and whether one thing really made the next one possible. What is given to them is listed in [GIVEN.md](GIVEN.md), what was tried so far in [DIARY.md](DIARY.md).

## Before you start

```bash
cargo build --release
```

```bash
./target/release/run exam scenes
```

The second one takes a few seconds and must end with `scenes: passed`. If it does not, stop and ask. What every check gave the last time stands at the end of [DIARY.md](DIARY.md).

## A round, step by step

**1. Choose fresh seeds.** A seed is the number of a map. Seeds below 1000 are for practice. For a round, take seeds nobody has used: look at the list at the end of [DIARY.md](DIARY.md), and write down the ones you take there *before* you start.

**2. Grow.** One command for each world:

```bash
./target/release/run grow --seed 1501 --years 1000 --dir worlds
```

It prints a line every 50 years and saves the world and its report every 100 years, so nothing is lost if the machine stops. To go on from a saved world:

```bash
./target/release/run grow --load worlds/world-1501.bin --years 500 --dir worlds
```

`--size` is the width of the map in squares of 10 km, `--bands` the number of groups of about ten people it starts with. `--lands 4` makes four lands with sea between them (usual is 1). Smaller maps are quicker: `--size 16 --bands 12` instead of the usual `--size 48 --bands 20`. A program uses all processors. If you grow several worlds at once, give each its share, for example `RAYON_NUM_THREADS=2` in front of the command.

**3. Read.** The report is `worlds/world-1501.md`. It is written by the program in plain words. Read it from top to bottom, above all "What did not come".

**4. Ask what mattered.** The report tells what happened, never why. To find out whether something was needed, take it away and compare:

```bash
./target/release/run twins --load worlds/world-1501.bin --cut nothing --cut works --cut groups --cut large:20
```

The same world is lived again several times, with and without it. Every line has lives of its own to compare with. **Always include `--cut nothing`**: it must say "no difference shown". If it says anything else, do not believe the other lines either.

`--pairs` (usually 12) is how often this is done, `--years` (usually 24) how long each life lasts; the last half is what counts. **How long it takes**: on four processors about one minute for each million years lived by a person. Multiply: 2 x cuts x pairs x years x people. Four cuts in a world of 10,000 people: 2 x 4 x 12 x 24 x 10,000 = 23 million, so about 23 minutes. After each pair it says how far it is. In a world of only a few thousand people take `--pairs 16`: with 8, a real cause was missed once.

**How to read a line.** "MISSED" means that without it people are at least 2% worse off, in number or in toil and loss, and that luck alone would show this less often than once in 100 times. "No difference shown" does **not** mean "it does not matter". It means that a difference as large as the one in brackets would have been seen. With many cuts, now and then one of them is luck: whatever matters to you, ask a second time.

What can be cut: `works`, `work:NAME`, `uses`, `use:NAME`, `act:NAME`, `fields`, `herds`, `things` (gifts and swaps of things), `swaps`, `groups` (all agreements), `large:20` (no group above 20 homes), `blame` (seeing a stranger as one of their people), `words`, `harm:0.1` (food a tenth harder to get, to see whether the test notices), `"say:goes hungry"` (every sentence with these words in it is forgotten once by everybody; they can think of it again).

**5. Report.** Copy the reports of the round to `results/round-NN/` (make it if it is not there; the saved worlds themselves are too large for git), and write a `README.md` there with these parts, in this order, in short plain sentences:

1. How many worlds were started, how many lived to the end. **Count all of them, also the dull ones.**
2. What came, and in how many of the worlds.
3. What people would miss (from `twins`), and what made no difference.
4. What did not come.
5. What surprised you, with the page of the report it is from.
6. What you are not sure about.

Then commit and push.

## If you see this, do that

| You see | What it means | Do |
|---|---|---|
| "Nobody is left" | These people died out. It happens. | Count it. Do not replace the world by another one |
| "grown by version X, this program is version Y" | The rules have changed since | Do not go on with this world. Build the version it was grown with, or start again |
| A line every 50 years takes longer and longer | More people live there | Normal. Stop at a hundred-year mark, or take a smaller map |
| The program is stopped for lack of memory | Too many people for this machine | Load the last saved world and grow fewer at once |
| `twins` says "no difference shown" | It did not matter, or less than the numbers in brackets | Report it with these numbers. If they are large (above 5%), try more pairs or a world with more people |
| `twins` says "BETTER OFF WITHOUT" | It harms people as a whole. It can still pay for those who do it | Report it just like that |
| A sentence "never needed so far" | They agreed on it, but it never came up | Do not count it as something they do |
| `twins` says "MIXED" | More people but a harder life, or the other way round | Report both numbers |
| A strange sentence is kept by thousands | That is their own agreement | Quote it word for word. Do not explain it with a word of ours |
| Something looks like a king, a market, a state | Maybe it is, maybe not | Say what people do. Then you may add "we would call it …" |
| A number looks impossible | Perhaps a mistake in the program | Stop and ask, and keep the saved world |

## Never

- Do not change `nature/` or `people/`, not even a number.
- Do not leave out worlds that failed, and do not start again until one looks good.
- Do not call the longest way to a thing, or the largest group, "the best".
- Do not mix worlds of two versions in one table.
- Do not say "because" about anything that `twins` has not shown.

## Stop and ask when

- a check in `exam` does not pass that passed before,
- `--cut nothing` shows a difference twice in a row,
- the same world gives two different histories,
- worlds of a whole round bring nothing new compared with the round before,
- a run would need more than a day, or a bigger machine.
