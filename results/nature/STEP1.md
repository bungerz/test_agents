# Step 1: nature alone, without people

28 December 2026, after the user's yes ("Yes build the nature, and think big scale"). Written before the first line of code. The six marks are those of `README.md`, unchanged. Here stands how each is counted.

## Thinking big: energy

Looking at the whole way from a camp to a city and beyond, one thing was missing in the design. Everything that changed people's lives last came from a stuff that **turns one flow into another**: food into strength, fire into motion, motion into current, light into current. So the law of inside and outside gets its last piece, and then it is one sentence:

> **Whatever stands in a flow holds it back, lets it through or turns it into another. And where the flow is too strong for it, it becomes something else.**

Flows are force, heat, water, light, and one that nobody can see (on Earth we call it electricity). Every stuff can turn each flow into each other one, nearly always next to nothing, very rarely a lot. Never more comes out than goes in. Which stuffs those are is drawn by luck.

## How I keep from steering it

1. **First the laws are checked against Earth.** A dozen things that were measured on Earth (how fast one digs, how hot an open fire gets, how much a store loses). Each has to come out within a factor of 2, or 3 where the measurements themselves differ as much. **That is the only thing numbers may be fitted to.**
2. **Then the laws are frozen** and committed. Practice worlds 1 to 50 only serve to find faults in the program.
3. **Then the 50 fresh worlds, 1001 to 1050, once.**

## How the marks are counted

A planner that knows all laws, acts for all, and has everybody do what it says. It is an instrument, not part of nature: it knows sowing, storing and building, nature doesn't. *Ease* is 1 divided by the hours a working person needs each day for the same life: fed, warm, dry, children looked after. Group sizes 4, 8, 16, … to 8,192. Family alone is 4 people, 2 of them working. More than 14 hours a day can't be done.

| Mark | Counted so |
|---|---|
| 1. Together pays | ease at the best size against 4 people, both with what 10,000 tries have found; at least 1.5 times in 38 of 50 |
| 2. No size is written in | the 40th best size of the 50, in order of size, is at least 4 times the 11th |
| 3. No single law carries it | six reasons, each switched off alone: *size* (one large thing instead of many small), *force* (many hands at one moment), *practice*, *presence* (one stays for all), *luck* (chance evens out, large finds don't rot), *way* (one goes for all). Which loss of the gain, in logarithms, is largest; none in more than 25 worlds |
| 4. The ladder goes on | ease of 128 people with the best that 1,000, 10,000 and 100,000 tries have found; each at least 1.3 times the one before, in 38 of 50 |
| 5. What one has can be lost | ease with twenty others nearby who take what they can, against ease without them. For the family alone at most 0.5, for the best size at least 0.75, in 38 of 50. All can hide things, build walls, keep watch or have nothing worth taking |
| 6. It can be learned | 200 changes seen, by what shows alone; at least half of what comes of new ones is foretold (share of the variation, mean over the properties), in 38 of 50 |

If 1 or 6 is missed: stop. If 2, 3, 4 or 5 is missed: look for a law that nature lacks, once, and say so.

Besides: one answer of nature has to take less than a millionth of a second, since people will ask it billions of times.

## What the practice worlds corrected, before the fresh ones

Written before the fresh worlds were used. The first version had a family living on 25 minutes of work a day, because it built itself a water wheel in 36 hours. So besides the single laws, **whole lives** are now checked against Earth: `cargo run --release -p earth --example knows` without anything behind it.

| Life on Earth | By these laws, hours a day for each working person | Measured |
|---|---|---|
| Camp of 25, stone and hides, nobody sows | 6.0 | 45 to 55 hours a week with everything at home, in eight small societies [1], so 6.5 to 8 a day |
| Family of 5, stone, pots, hoes | 5.5 | |
| Village of 150, stone, pots, hoes | 4.0 | |
| Village of 500, iron, oxen, a mill | 2.1 | not measured for so simple a life; people there wanted and owed more |

A planner that never errs has to come out somewhat below what was measured. Digging and weeding a hectare with a stick: 986 hours (West African maize and rice, all work by hand: 484 to 1,064 [2]).

What was wrong and is repaired, each with its reason:

1. **A mill cost 36 hours.** Now whatever moves has to be as heavy as its strength asks for: some 3 kg a watt of wood, 0.13 of iron. A village mill of wood takes some 6,000 hours. That is my own estimate, I found no good measurement.
2. **Practice counted twice.** What was measured on Earth was measured on practised people. Now nobody is faster than that, and beginners are 1.5 to 4 times slower.
3. **Cooking and keeping house were nearly free.** Housewives around 1917 spent 56 hours a week on it [3]. Half of it is strength that something else can give, half is hands and eyes: machines have roughly halved it on Earth.
4. **Nobody had to learn how to make things.** Now each step of making is a skill of its own.
5. **What is sown came fully bred, for nothing.** Now the best has to be kept for seed, season after season, and each season is one of the tries.
6. **No house held more than 64 people,** because I had set that limit. It's gone.
7. **Fields, herds and what lies in a house could not be taken from people who hide.** Now they can.
8. **A hand could not feel whether something bends or is cold.** The design said "size, colour, feel". That lifts what can be foretold by what shows from 0.32 to 0.41 in the middle world.

How smoothly stuffs change was compared with Earth too, and nothing had to be turned. With the whole make-up known and 300 examples, a usual learner gets its mean error down to 0.47 to 0.64 of plain guessing in my worlds. On Earth: 0.45 for 312 steels, 0.74 for 636 thin crystals [4].

**What I expect from the fresh worlds, after practice:** marks 1 and 2 on the edge, 3, 4, 5 and 6 missed.

1. [Work time and market integration in the original affluent society](https://consensus.app/papers/details/w:43615e12-fa09-4230-ac1f-1d8471e0c50c/?utm_source=claude_desktop) (Bhui, Chudek and Henrich, 2019, PNAS)
2. From a study in West Africa found by web search (UK government research archive, R5198); only the search summary was read
3. [Time Spent in Home Production in the 20th Century](https://consensus.app/papers/details/w:cc48378c-3028-4c4d-a4ef-d2f4aa247ab2/?utm_source=claude_desktop) (Ramey, 2008, NBER)
4. [Matbench](https://matbench.materialsproject.org/), random forest against guessing; [the test set](https://consensus.app/papers/details/w:030ff624-d147-4da7-b2e2-6d4af1c369b0/?utm_source=claude_desktop) (Dunn and others, 2020)
