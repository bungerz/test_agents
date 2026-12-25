# How handles were counted

`measure.patch` adds four small programs that only read and count. They change nothing in nature or people.

- `handles WORLD.bin ...`: how many homes chop, dig, mine and hunt with a tool that has a handle, and how many have a bow. Fits version 1dbb0b4 and the version after it.
- `haft WORLD.bin`: which sticks and tools made of two parts they know, and how good their own blades would be on a stick. Fits both versions.
- `sticks WORLD.bin`: what a stick made with their usual knife would be good for. Fits both versions.
- `heads SEED YEARS WORDS SIZE BANDS`: grows a small world and prints every 50 years how good their tools are, how many have handles, and what their thoughts are about. Fits the version after 1dbb0b4.

```bash
git apply results/round-01/sticks/measure.patch
```

```bash
cargo run --release --bin heads -- 1331 250 1 24 16
```

The table in [../README.md](../README.md) comes from `heads` on maps 1331 to 1338, once with the rules of round 1 and once with the new ones, 250 years, 24 x 24 squares, 16 bands.
