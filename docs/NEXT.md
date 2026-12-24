# Where the work stands, and what comes next

Written on 24 December 2026, when the work was paused in the middle of step 2. Read this first, then DIARY.md.

## The goal and its rules

Grow a civilisation from a few people who only gather food and move when hungry. As complex as ours, and beyond if possible.

- **Never given:** farming, property, trade, money, cities, armies, tribute, law, states, companies, science. Also no owners, leaders, ranks, jobs, marriage, prices, writing, numbers, religion, calendars or inheritance. No code for them, no hints, no rewards.
- **Given:** nature, bodies, and what every healthy head can do: notice, remember, picture things, plan a few steps, try, show, tell, copy with mistakes, promise, say "if you do this, I'll do that" and "whoever".
- **If it stalls,** ask of the next step up: Can it exist? Does it pay? Can someone think of it? Is it passed on? Then add a fact of nature or an ability of the head, never the outcome.
- **Five checks for anything added:** it would be true even if people had never organised; it is open to everyone from the start; it can be described without a word like "owner" or "tax"; it can go wrong; it would be kept even if it did not lead where we hope.
- **Proof that A led to B:** go back to just before A and grow 20 futures in each of four ways: as it was; without A; without A but with as many people; without something unrelated. B must come in at least 10 of 20 as it was, and at most a quarter as often without A.
- Practice worlds use seeds 1 to 999. Fresh worlds use seeds from 1000, each only once. Always say how many futures were tried and what never happened.
- Nature is Earth's own. There will be a page to explore. Rounds go on without waiting, with a short report in plain words and one separate reviewer after each.

## What exists

| Where | What |
|---|---|
| `world/src` `matter` `things` `acts` `facts` | heat and stone, what things can do, what hands can do, 52 facts of nature |
| `land` `life` `body` `place` | map, seasons, plants, animals, sown ground, bodies |
| `people` `ideas` `plan` | persons, hearths, ways of making things, planning with one's own knowledge |
| `step` `heads` `world` `log` | the month, noticing and trying and copying, the whole world, the record |
| `trials/src` | tireless search, Earth's ladder, one against many (test scenes only) |
| `lab` | the commands below |

```
cargo test --release -p world
./target/release/lab run --seed 1 --years 200 --gear --story     # a whole world
./target/release/lab run --seed 1 --years 200 --still            # nobody learns
./target/release/lab run ... --notice 0.1 --wonder 0.3           # slower heads
./target/release/lab bodies --seed 1 --years 100 --still         # births, deaths, hunger by month
./target/release/lab stairs | earth | together --seed 1          # the early tests
```

## The early tests

| Test | Mark | State |
|---|---|---|
| Staircase | 15 storeys or more, each paying, still climbing | 21, 20, 14 on seeds 1 to 3 |
| Together | 10 live 30% better than 1, 100 than 10, 1,000 than 100 | first yes, second only high up, third no |
| Alive | gatherers last 1,000 years on 8 of 10 maps | not run; even over 100 years on 3 maps |
| Next problem | each of the first ten steps brings a new shortage or danger | not run |
| Speed | 5,000 people for 1,000 years under 10 minutes on one core | not run; about 9 minutes by estimate |
| Reach | the next storey turns up within a tenth of a century's tries | not run |
| Kept | a skill known to 1 in 50 is still there after 300 years in 8 of 10 worlds | not run |
| Room | about 40 ways of living together can be set up by hand | not built |
| Look-alikes | staged false successes are rejected | not built |

## Known problems, in this order

1. **People learn far too quickly,** and slowing down noticing and trying hardly helps. Not yet checked: in `heads.rs` a try that goes better than foreseen teaches a fact half the time, and facts spread at meetings. The land should fill with people before metals come.
2. **Nobody sows.** The land was not full yet and two thirds of the time was free, which may be the whole reason. Needs longer runs once 1 is solved.
3. **Some things in use are odd,** such as a copper sheet glued to a pot, or a stone turning on a cord. Look at `joined` in `things.rs`.
4. **Not in yet:** watering and fencing fields, dung on fields, giving away meat that would spoil, saving and loading a world, a check that `world` contains none of the never-given words.

## Then: living together (step 3)

- One general question for every head: what would make them do that? A gift, a return, a threat, or a reminder of a promise.
- Swaps are found from what is cheap for one and dear for the other, work with someone else's tool included. What a thing is worth when passed on is learned.
- **Pact:** members (persons, hearths or other pacts), clauses, a store, a place, named roles, parents.
- **Clause:** when (now, each month, each year, when something happens, when another clause is broken), who (each, a role, all, outsiders), does what (give, take, hit, work, drive out, shun, teach, decide, keep away, let use, name for a role), how much, to whom.
- People keep to a clause if that costs less than breaking it, plus their wish to keep promises. They propose clauses for troubles they remember, copy pacts that live better, and change one part at a time.
- A pact decides through the members it listens to. It can join a bigger one, split, outlive its founders or fade.
- Anyone can take ripe fields and things left behind. A sower only feels the loss of what was expected.
- Fights: numbers, weapons, health, walls, fear and fondness. Loot is limited by what can be carried.

After that: whole worlds with the watcher and the first page (step 4), then rounds (step 5).
Still to write: `BUILT_IN.md` (all that is given, and why) and `WHAT_COUNTS.md` (what counts as farming, trade and so on, fixed before fresh worlds run).
