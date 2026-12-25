# Do people run out of ideas without others to meet?

25 December 2026. The question came from the user: without other land and other people to encounter, do they run out of ideas?

## Decided before anything was seen (19:57 UTC)

A test in a private copy of version 0071a4e. The world of round 4 is not touched. 16 fresh maps (1701 to 1716), 16 x 16 squares, 16 bands, 400 years. Each map is lived four times, with the same land and the same people at the start:

1. **open**: as it is.
2. **walls**: four regions of 8 x 8 squares, nobody ever crosses.
3. **narrow gates**: as 2, but each time somebody would cross, it works in 2 of 100 cases.
4. **walls that fall in the year 250.**

If the user is right, tools and kinds of things in a walled region are behind those of the same region in the open world, and the gap grows. A study with people ([Derex and Boyd 2016](https://doi.org/10.1073/pnas.1518798113)) would lead me to expect that narrow gates do at least as well as the open world.

## What came of it

**The user is right: people who meet nobody else fall far behind.** Means of 16 maps, year 400. Steps and kinds are for one region.

| | Tools, steps better than bare hands | Kinds of things in use in one region | Kinds in all regions together | Homes |
|---|---|---|---|---|
| open | 21.6 | 98 | 159 | 2,686 |
| walls | **15.6** | **58** | 152 | 1,368 |
| narrow gates | 19.4 | 81 | 159 | 1,769 |
| walls that fall in 250 | 19.3 | 78 | 126 | 1,643 |

- Walls against open: luck alone gives such a difference in tools less than once in 1,000 times. The gap grows: 3.6 steps in the year 200, 6 in the year 400.
- **A narrow gate closes about two thirds of the gap**, although only 2 of 100 crossings succeed.
- When the walls fall, people catch up quickly, but not fully within 150 years.
- **Is it only because fewer people live behind walls?** No. This I asked after I had seen the first result, so it counts for less. Among regions with equally many homes, walled ones are still 2.4 steps behind (luck 4 in 10,000). With narrow gates there is no difference left (0.3 steps, luck 54 in 100). So about half of the gap comes from fewer people, the rest from not meeting others.
- The four walled regions together know nearly as many kinds of things as the open world, with half the people. Each finds something else.
- **Not confirmed:** that narrow gates do better than an open world. They do a little worse here.

**What this does not show:** that contact ends the standstill. These worlds end in the year 400, before it begins. And round 3 had four times the land of round 4 and about four times the people, all in contact, and stood still as well. More of the same land is not enough.

## The second wall: they find the doors and do not go through

At the end of round 4 I looked at what is known to anybody alive, though hardly anybody uses it:

| World | Homes | know something to spin with | know an oven of clay or earth hot enough to melt copper | know a pot to cook in |
|---|---|---|---|---|
| 1581 | 4,844 | 17 | 3 | 0 |
| 1582 | 4,113 | 2 | 0 | 0 |
| 1583 | 2,951 | 0 | 13 | 0 |
| 1584 | 5,069 | 11 | 6 | 602 (of stone) |

Stones with specks of metal in them were made in all four worlds too. **So people do not run out of ideas. The ideas die again, because nobody has a use for them.** A spindle pays for whoever spins a lot. An oven pays for whoever makes pots or metal for many. Here every home makes everything for itself, and only a little of each. On average they do not wish at all for a better way to spin.

My guess, not tested: the way through is that somebody can live from making one thing for others. For that there must be others who want it, which leads back to contact. One thing in the program stands in the way for certain: **clothes, pots and houses can never be swapped** (a gap that is known since the review and not repaired).

## Why some live in the forest while others go to space

What research says, in short. None of it is about how clever people are.

- **Contact:** small, lonely islands in the Pacific had simpler tools for fishing ([Kline and Boyd 2010](https://doi.org/10.1098/rspb.2010.0452)). How much a group can do depends on whose knowledge it reaches, not only on its size ([Ben-Oren and others 2023](https://doi.org/10.1098/rsbl.2023.0020)). Others disagree that size explains the past ([Vaesen and others 2016](https://doi.org/10.1073/pnas.1520288113)).
- **Land:** where plants and animals suited to farming lived, farming began early ([Hibbs and Olsson 2004](https://doi.org/10.1073/pnas.0305531101)). In rainy forests heavy farming hardly works ([Medupe and others 2023](https://doi.org/10.1098/rstb.2022.0300)), and living from the forest can be the better choice.
- **History:** complex societies also grew in the Amazon ([Capriles and others 2019](https://doi.org/10.1126/sciadv.aav5449)).
- **Speeding up:** more people have more ideas, which feed more people ([Jones 1999](https://doi.org/10.3386/w7375)). New things are mostly put together from old ones, so there is a long flat stretch and then an explosion ([Koppl and others 2023](https://doi.org/10.1017/9781009386289)). In Britain libraries and learned societies made knowledge cheap to reach ([Dowey 2017](https://doi.org/10.21953/lse.2ffwlvh69ywu)).

## To repeat it

`program/walls.patch` is for version 0071a4e, `program/main.rs` is the measuring program: `WALL=8 LEAK=0.02 heads MAP 400 1 16 16`, `OPEN=250` lets the walls fall. `count.py` and `equal_size.py` read what it prints.
