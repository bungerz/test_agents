# The first world

*What grew in it, and what not to trust. Closed on 25 December 2026.*

A few dozen people who only gather food and walk on when hungry, on a map of their own, for up to 600 years. They notice, remember, try, teach and copy with mistakes. The program was not to give them farming, money, law or leaders. In part it did so all the same, and that is why this version is closed. A new one is being planned.

![Eight worlds: people, and the longest chain of inventions](eight-worlds.svg)

## In short

- **All eight counted worlds lived.** From a few dozen people they grew to between 5,700 and 11,000.
- **People built on what they had.** One tool had 22 inventions behind it.
- **After about year 300 not much was added** in most worlds. More room in people's heads and more knowledge did not change that.
- **Large groups achieved little.** There was never a town.
- **What looked like inheritance, tribute and leaders was partly my doing.** What was called a state rests on a counting mistake.

## What was generated

Twenty worlds were planned (seeds 1000 to 1019, about 2,000 km² of land each). Eight were begun, four of them reached year 600. The other twelve never started.

| World | Year reached | People | Ways of making things | Longest chain at the end (and at its best) |
|---|---|---|---|---|
| 1000 | 600 | 5,665 | 345 | 14 (16) |
| 1001 | 600 | 9,609 | 614 | 16 (21) |
| 1002 | 600 | 6,818 | 518 | 18 (21) |
| 1003 | 600 | 7,604 | 590 | 11 (11) |
| 1004 | 550 | 9,158 | 596 | 9 (22) |
| 1005 | 400 | 9,339 | 529 | 13 (14) |
| 1006 | 400 | 7,543 | 498 | 11 (11) |
| 1007 | 400 | 7,147 | 473 | 18 (18) |

*Longest chain* means: how many inventions stand behind one thing in use, each only possible with the one before. An example from world 1004, shortened: copper, copper block, iron blade in a wooden handle, wheel turning on a copper disc, steel blade in a wooden handle.

**One world from close up: 1002 in year 600.** 61% of all food was stored. 40% came from sown ground and 24% from kept animals. At most 304 people lived on one square of 5 by 5 km. 12% of homes used a stone or metal that does not occur within 26 km. In 191 groups people made things together for others.

**Rules people had agreed on there:**

- "Every year, each of us works 10 hours for the common heap." (1,490 homes)
- "Every month, each of us shows each of us how things are made." (1,433)
- "When one of us is robbed or attacked, the common heap gives all there is in store to the one who suffers." (1,436)

## How far each finding can be trusted

| Finding | Trust | Why |
|---|---|---|
| People, food, tools, chains of inventions | good | Calculated from nature. The reviewer did not dispute them |
| Farming and herding in all eight | in part | Nobody was told to do it. But "seeds grow where they fall" and "animals that are fed stay near" stood on my list, ready to be noticed |
| Trade over distance in all eight | in part | Nobody was told to. But taking things only to pass them on is a ready-made idea in the program |
| Money, at some time in all eight | weak | In world 1002 it is a copper vessel that changed hands 90 times in a year, among 6,818 people. My bar was 50 |
| Law, writing | weak | One punished breach is enough for "law". Nearly every home that can read counts for "writing" |
| Tribute | not theirs | "Do this for us, or we will come and take it" is ready-made in the program |
| Leaders | not theirs | "The first one" and "what they say goes" are ready-made words |
| Inheritance by those closest to the dead | not theirs | The program scores this rule better by hand |
| State, layers of groups, people acting as one | wrong | Hours of people who set out to punish count as common work, but nobody loses them |

## What was tested

| Question | Answer |
|---|---|
| Do 1,000 people live better together than 100? | Only 3 to 4% better. The aim was 30%. Not passed |
| Does a rare skill last 300 years? | In 6 of the 9 worlds that could be tested. The aim was 8 of 10. Not passed |
| Can about 40 ways of living together be set up by hand? | 40 of 41. Passed |
| Are staged false successes rejected? | Yes, after two definitions were made stricter. The reviewer still found others too weak |
| What stops the chain of inventions? | Not full heads, and not a lack of facts: see below |
| Did one step make another possible? | **Never proven.** The tool exists (`lab remove`), but the test did not run |

**What stops the chain?** Several futures of world 1003 grew from year 200 to 300, three of each kind. This was a quick look, not a proof.

| | Longest chain in year 300 | Ways of making things |
|---|---|---|
| Nothing changed | 12, 11, 11 | 536, 492, 553 |
| Heads for 200 things instead of 100 | 11, 11, 14 | 623, 634, 496 |
| Everyone knows all 56 facts | 10, 10, 11 | 525, 524, 542 |
| Both | 10, 9, 10 | 581, 602, 587 |

None of this helped clearly. What does stop it is not known.

## Other caveats

- **The chain is a jumpy measure.** A thing counts once about 1 in 100 homes has it. World 1004 fell from 22 to 9 within 50 years while its ways of making things only went from 611 to 596. And the newest tools looked at in that world save a home only about 1 to 3 hours a month.
- **Rules can contradict each other.** In world 1002 more than 1,400 homes are in groups that leave everything of the dead to the first one, and about as many are in groups that leave everything to those closest to them. Nobody noticed, because the program carries such rules out by itself.
- **Some numbers cannot be right.** World 1002 reports that 114% of all food came from others. A few homes work more hours than a month has (at most 0.03% of all hours).
- **Rules were changed about 35 times** before these eight worlds. Older practice worlds cannot be compared with them.
- **Nothing was compared with real archaeology.**

## What it taught

1. **The faults had one cause.** In two places the program knew something and people only looked it up: the list of 56 facts, and more than 200 lines that say what each kind of rule is worth to people (`foresee` in `world/src/pact.rs`).
2. **I know human history, and it leaked in.** So in the new world I may only write how people learn, never what they learn.
3. **A separate reviewer who tries to prove everything wrong found in six minutes** what I had missed.
4. **What was good and can be used again:** the calculated nature. Heat, stone and metal, wear, land, seasons, plants, animals, bodies.

## If you want to run it

It takes one core about two hours to grow one world to year 600.

```bash
cd first-world && cargo run --release -p lab -- many --seeds 1000-1019 --size 12 --years 600 --keep 100 --out r1
```

| Where | What |
|---|---|
| `results/round-01` | the table and the full record of all eight worlds |
| `docs/DIARY.md` | everything that was tried, failures included |
| `docs/BUILT_IN.md` | what the program gives, and what was found to be too much |
| `docs/WHAT_COUNTS.md` | what counted as farming, law and so on |
| `docs/VISION.md`, `docs/ONE_MIND.md` | where it could go, and the thought behind the new version |
| `world`, `trials`, `watch`, `lab`, `page`, `cluster` | the program, its tests, the reader, the commands, the page, the files for a big computer |

All commands in the documents are meant for this folder (`cd first-world` first). The plans in `docs/PLAN.md` and `docs/NEXT.md` no longer apply.
