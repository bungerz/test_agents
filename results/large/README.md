# One large country

28 December 2026. The user: "Yes design the large world, and think big scale", and then "Yes build the pull". The marks below were written before any code of it and don't move afterwards. What the design left open is at the end, also written before the code.

## In one sentence

One large country with rich and lean parts side by side, people who begin where a body can live best, and one thing given to bodies that every animal has: **what one feels moves one's feet, also without a thought.**

## What I looked at first

Rough trials in a copy, not tests. What was changed for them is in `trial.patch`; the last one is in `eighty.txt`. A few countries and one luck each, so they show a direction and prove nothing.

| Question | What came |
|---|---|
| Is there rich and lean country side by side by itself? | Yes. Half of 12 countries of 240 km have good parts, mostly like islands in middling land (`folk/examples/map.rs`) |
| Is a large country enough? | **No.** Without ideas of their own, 60 years, 40 people at the start: 120 in the best country, 78 and 33 in two others, 21 or fewer in the other nine |
| Why not? | **They lose each other.** In 57 of 100 months in which a woman could conceive, no man lives near (country 2); 38 in the best country; 2 in the small walled land 53. The walls had held them together |
| More people at the start, 400? | No. The good place gets crowded, and children starve |
| People who remember far places and people? | No clear gain: better in one country, worse in another |
| If they begin round shared fires and stay? | No man near falls from 53 to 1 of 100 months, and one daughter is followed by **0.92 instead of 0.54** (8 countries, together with the next line) |
| If somebody who gathers goes where something grows, not always to the same spot? | In small lands, together with the line above: 0.54 instead of 0.17. Each alone brings little (0.29 at most) |
| And with ideas of their own? | **Still about half as many people:** 262 instead of 582 after 60 years in 8 countries, 640 at the start (those with ideas could also remember far places). A single idea a year already does nearly all of that harm (land 53) |

**A fault of mine, found on the way:** children never took over the habit "go elsewhere when hungry" (`starts` in `folk/src/world.rs` leaves it out). It is repaired in the copy and will be in the program when this is built. The sixth design's result hardly changes with it (0.17 instead of 0.18 daughters without ideas).

## What I think is missing

The three troubles look like one.

- People lose each other, although being alone hurts them.
- They go to an empty spot, although food stands beside it.
- Whoever thinks drops the habit of leaving when hungry, and starves, although hunger hurts.

**In this world a feeling does nothing.** It is only a mark given afterwards. Everything a body does comes from a habit or an idea, so whoever loses the habit sits still and dies. No animal is like that. Even a worm moves to where it feels better, and nobody taught it. Thinking came on top of that and doesn't replace it.

## The design: four changes

**1. The pull (body).** A body moves toward what it senses would feel better now, and away from what feels worse.
- One law for every feeling there is: hunger, cold, tiredness, fear, missing somebody.
- Only what is sensed now, as far as one sees or hears. No looking ahead, no reckoning, and one can be wrong.
- How strongly each feeling pulls is born, differs, and is inherited. The world settles it, not I.
- What somebody has learned goes before the pull. The pull is what is left when nothing learned says otherwise.
- It does *not* say: stay together, share, follow, store. If they live in camps, it is because they miss each other, and nobody told them.

**2. The country (nature).** 240 by 240 km. Good and bad years for everything that grows, wild food too, partly shared and partly each valley's own; until now only fields had them. People begin at the place whose leanest month is the least lean.

**3. How much one thinks is born (mind).** No number of ideas a year from me any more. From nearly none to very many, inherited with differences.

**4. Copying is never exact (mind).** Amounts and months slip a little, now and then something is forgotten. The user's first message asked for that. So ways can also get better without anybody seeing why.

**What goes out:** the number of ideas a year, one land after another drawn by luck, the fixed spot for gathering, the shared fires I placed in the trial.

## Given, openly

- **The pull.** Is it a rule for people? By the question in `CLAUDE.md`, "would this line still make sense if nobody had ever farmed, traded or ruled?", no: it would hold for a deer. But the user chose that feelings may be inborn, *never what to do about them*, and the pull is close to that line. **So it needs the user's word.**
- **Where they begin**, chosen by nature's leanest month alone.
- **150 people at the start**, all within a day's walk, each with their own fire. A calculation on foragers finds that about [150 people](https://consensus.app/papers/details/w:e66f0434-5272-4aaa-bcc3-61e394c732c8/?utm_source=claude_desktop) are enough not to die out by bad luck. No camps are placed. On Earth foragers lived in bands of about [28 grown people](https://consensus.app/papers/details/w:04fbc7d9-5534-4871-a260-1d6d7251a7c9/?utm_source=claude_desktop); whether anything like it comes here is told, not demanded.
- **They gather, eat, and leave when hungry**, as before.

## First test: what would prove it wrong

Countries 1501 to 1520, 60 years, once, frozen. Each lived three times: with everything, without the pull, and with the pull but nobody ever having an idea.

| Mark | Pass |
|---|---|
| **A. They hold** | at least 150 people after 60 years in 12 of 20 countries |
| **B. It is the pull** | more people than without it in 15 of 20 (by luck 1 time in 50) |
| **C. Thinking no longer kills** | all countries together, at least 0.9 times as many people as where nobody has ideas (now about 0.45) |

And one check on myself: with the pull beginning ten times weaker and ten times stronger, the number of people at the end stays within a third. If not, it is a number of mine that decides, and I say so.

Practice only on countries 1 to 20. The program is repaired only where it does something else than this page, never because people die. If a mark is missed: one search for such faults, one repeat on 1521 to 1540. Missed again, it is dead.

## Large run, only if A, B and C hold

Countries 1541 to 1560, 300 years, once. Three lives with everything, one without telling, one in which nobody has ideas.

| Mark | Pass |
|---|---|
| **1. They live on** | at least 150 people after 300 years, in two of three lives, in 15 of 20 countries |
| **2. What they learned is worth something** | lives from the year 300, given to new people in fresh countries (1561 to 1580), beside new people with the first lives: more people after 60 years in 15 of 20 |
| **3. Thinking is worth something** | after 300 years more people live in lean country (leanest month under 1.5) than where nobody has ideas, in 15 of 20 |
| **4. They do things together that outlive them** | as in `results/folk/README.md`, mark 2, counted the same way, in 10 of 20 |

**How they organise is told, not marked:** how large camps are, whether camps belong together, who decides there, whether it differs between rich and lean country, and one place followed through its whole history. With the five yes or no of `results/folk/README.md`.

The old marks and their lands (1101 to 1200) stay as they are: missed, or never lived.

## Time

Measured: a year of one person takes about 4 ms without ideas and about 44 ms with forty a year. A country of 2,000 people for 300 years then takes from 40 minutes to 7 hours on one core. The first test is small enough for one evening. The large run is not: before it, the program has to become faster with the same results. A first piece is found: people compare each new memory with all the old ones.

## My guesses

| | |
|---|---|
| A holds | 50% |
| B holds | 65% |
| C holds | 35% |
| all three | 25% |
| if so, all four marks of the large run | 10% |

**Where it is weakest:** the pull itself is untried. The trial only placed by hand what I hope it brings, and its gatherers knew exactly what each spot would give, which is more than anybody can see. Even so it reached 0.92 daughters, and 1 is needed. Good and bad years are untried too and will cost lives first. And the world may settle that thinking doesn't pay, so that it dies out. Then that is the result.

# How it is built

28 December 2026, late night. The user: "Yes build the pull". Written before any code of it. Marks, countries and years above stay as they are.

**The pull uses the one sum of feelings that is already there** (`a_month`: hunger, tiredness, being alone) and the fear of being hit where somebody stands ready against one. It asks only about now, and it moves feet and one's own mouth, never what one gives or puts anywhere.

1. **Where one lives.** Each month a body senses the places around, up to 3 km, as far as it knew until now: how much can be found there and how picked over it is, and who lives there. The food it sees only roughly (off by about half). The better the best of them would feel now against here, the likelier it goes.
2. **Where one goes for food by day.** "Go out for this" no longer has to name a spot. Then the eyes find one, week by week, only roughly.
3. **Who is still hungry at the end** goes on looking and eats what it finds, as long as the hunger is worse than the tiredness.

**What one learned goes before it:** whoever stays somewhere, goes to a certain place, follows somebody, or has a field where they live, isn't pulled away. A deed that names a spot goes to that spot. "Elsewhere, when hungry" says that one goes, the pull says where.

**Born strengths:** one each for hunger, tiredness, being alone and fear, in the middle 1, with the same spread and the same way to children as all other feelings.

**Not in it, on purpose:** the hunger of those close to one doesn't pull. It is felt, but bringing them something is a deed, and deeds are theirs to find. Nor does a shared fire pull: everybody begins with their own, and sharing one saves two hours a day for whoever finds that out.

**Without the pull** (the twin): one goes nowhere by oneself, "elsewhere" is any place around by luck, and going out without a spot means the spot at home, as until now.

**Good and bad years** for wild food: the law and the swing fields have, for each stretch of 3 by 3 km. In a year half as good there is half as much.

**Ideas:** from one in 50 years to 40 a year at the start, every size equally likely. "Nobody ever has an idea" also means that nobody tries anything small. Copying slips there too.

**Copying slips** whenever a child begins or somebody takes over what another does: amounts by about 5 in 100, and 2 times in 100 a month is one off or a deed is forgotten.

**One written line stays, said openly:** children begin by following the one they cling to and go on until they think of something else. The pull might make that needless, but this test changes four things and no more.

# What came: the first test

28 December 2026. Countries 1501 to 1520, once, frozen as commit 99f6242. Every line is in `fresh.txt`, counted by `count.py`.

| Mark | Needed | Came | |
|---|---|---|---|
| **A. They hold** | 150 people in 12 of 20 | **6 of 20** | **missed** |
| **B. It is the pull** | more than without it in 15 of 20 | **20 of 20** (2,200 people against 179) | holds |
| **C. Thinking no longer kills** | 0.9 times as many as without ideas | **1.39** (2,200 against 1,586) | holds, but see below |
| Check on myself: the pull ten times weaker, ten times stronger | within a third | 1.16 and 0.97 | holds |

**The first test is not passed. The large run is not started.**

**What the numbers say beyond the marks**
- People fall from 150 to about 110 a country in the first twenty years and then stay there: 2,220, 2,266 and 2,200 people in the years 20, 40 and 60. In sixty years they don't fill an almost empty country, and they don't die out either.
- C is weaker than it looks. On practice countries it was 0.87, more people with ideas in 9 of 20; on the fresh ones 16 of 20. Between countries there is much luck.
- B tests everything the pull brings together: feet, eyes that find food, and going on looking when hungry. Which part does how much was not taken apart.
- Camps: about 5 people on average with the pull, 1.2 without. **That is not something people built.** Being alone pulls, and I gave that. In one practice country they moved about three times a year, and of two who lived together about 6 in 10 still did a year later (`folk/examples/camps.rs`).

**What I did wrong:** the reader for hidden rules was agreed for *before* the fresh countries. I forgot it and ran without it. It read afterwards.

## The search for faults

Two found and repaired after the test:
1. **Ideas were counted wrongly.** This page says so many ideas *a year*. The program gave so many *each time* somebody thinks, and people think 4 to 8 times a year because bad months upset them.
2. **A rule for people, on this page itself:** whoever has a field where they live isn't pulled away. The line makes no sense if nobody had ever farmed. It is out. A test did not catch it, and nor did I while writing it.

On practice countries people become slightly fewer with both repaired: 2,091 instead of 2,277 after 60 years, 4 instead of 5 of 20 countries with 150. That is 0.80 of what they are without ideas, so C would be missed there (`practice-repaired.txt`).

**The repeat on 1521 to 1540 was not run.** Where nobody has ideas, neither fault does anything, and there A is missed too (3 of 20 fresh countries, 5 of 20 for practice). So these faults are not why A was missed. The countries stay unused.

## What the reader found that still stands in the program

Checked line by line by me. These are older than the pull:

| What the program does | Why it is one of my rules |
|---|---|
| Whoever comes across a better stuff for digging, hitting or keeping takes it at once, and is never wrong (`tries_things`) | People don't find out what is better. The program tells them |
| Whoever has a pot that stands great heat gets a hotter fire (`tries_things`) | That is a furnace, and nobody thought of it |
| Each month one hears *everything* somebody else knows, without a mistake (`learns`) | Nobody decides to tell, keep back or lie |
| Going through the coming year uses the true amount in heaps and the true hours of others within 3 km | People see through walls |
| Who fathers a child: never kin, closer ones sooner (`meets`) | Perhaps inborn, but it stood nowhere openly |
| Only seeds that will grow come to mind for sowing | People don't find out which |

The first was told openly as a simplification in `results/folk/README.md`; the others were not told clearly enough.

## Corrected on 29 December 2026: thinking still costs lives

An outside review pointed to a column I had overlooked. How many ideas somebody has is born and inherited, so living settles it. Among people who use their ideas, the middle number of ideas falls between year 20 and year 60 in 17 of 20 fresh countries, to 0.36 times. Where nobody ever uses one, so that the number means nothing, it doesn't move (0.88 times, within luck). With ideas counted correctly it still falls, in 16 of 20 practice countries, to 0.63 times.

**So people who think much leave fewer children than those who think little.** Mark C holds as it was written, but it doesn't show that thinking has stopped being harmful. The sentence "thinking no longer costs lives" in `docs/DIARY.md` is wrong.
