# Where the work stands, and what comes next

Last changed on 25 December 2026, in step 4 of 5. Read this first, then DIARY.md. How to run worlds at home: AT_HOME.md.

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
| `world/src` `matter` `things` `acts` `facts` | heat and stone, what things can do, what hands can do, 56 facts of nature |
| `land` `life` `body` `place` `ills` | map, seasons, plants, animals, sown ground, bodies, sickness |
| `people` `ideas` `plan` `heads` `habits` `marks` | persons, homes, ways of making things, planning, noticing and trying, habits, signs |
| `deal` `pact` `force` | swapping and owing, agreements and groups, taking by force |
| `step` `world` `log` | the month, the whole world, the record |
| `trials/src` | tireless search, Earth's ladder, one against many, the 41 ways of living together (test scenes only) |
| `watch` | reads worlds: height, names, records for the page |
| `page` | the page to explore |

```
cargo test --release
./target/release/lab many --seeds 1-12 --years 2000 --out worlds   # many worlds, carries on when stopped
./target/release/lab run --seed 1 --years 200 --gear --story       # one world, told
./target/release/lab run --load FILE --years 1 --work              # where the hours go, and what better tools would save
./target/release/lab reach --load FILE                             # can they think of the next step?
./target/release/lab herds FILE                                    # which animals they keep
./target/release/lab same --seed 5 --years 100                     # the same history twice
./target/release/lab room | stairs | earth | together              # the early tests
./target/release/lab climb --load FILE --futures 20 --years 200    # many futures from one moment, follows the highest
./target/release/lab remove --load FILE --cut A --watch B --other C --futures 20 --years 200   # did A make B possible?
./target/release/lab balance --load FILE --step 25                 # births, what people die of, what they do with the crop
./target/release/lab lives --load FILE                             # do groups change what they are after, join, split, outlive their founders?
./target/release/lab hungry | falls | lessons | taking | most --load FILE   # single homes: who goes short, what they learn, who robs whom
```

## The early tests

| Test | Mark | State |
|---|---|---|
| Staircase | 15 storeys or more, each paying, still climbing | between 13 and 22 on seeds 1 to 3, depending on the version |
| Together | 10 live 30% better than 1, 100 than 10, 1,000 than 100 | first yes, second about 20%, third 3 to 4%: missed |
| Alive | gatherers last 1,000 years on 8 of 10 maps | not run in full |
| Next problem | each of the first ten steps brings a new shortage or danger | not run |
| Speed | 5,000 people for 1,000 years under 10 minutes on one core | missed |
| Reach | the next storey turns up within a tenth of a century's tries | measured by `lab reach`; better since long thoughts, no pass mark checked |
| Kept | a skill known to 1 in 50 is still there after 300 years in 8 of 10 worlds | not passed: 6 of the 9 that could be tested, 7 could not be. To be done again, since much was repaired after it |
| Room | about 40 ways of living together can be set up by hand | passes: 40 of 41 over three scenes |
| Look-alikes | staged false successes are rejected | passes, after "law" and "money" had to be made stricter |

## The wall, and what to look at next

Up to the evening of 24 December every world stopped at 6 to 9 storeys and about 18,000 people. Height needs people: with 2 people on each km2 climbing above 7 storeys hardly pays, with 10 it pays up to about 12, with 30 up to about 14 (`lab stairs --people 1000 --per-km2 N`). So the question became: what keeps people few, in a land that could feed far more?

Nearly every answer was a mistake of mine that stood between people and something they wanted to do. Each was found by following single homes:

| What went wrong | What it did |
|---|---|
| Inventions were lost right after they were made; people looked at random things of random neighbours | nothing piled up |
| Fixed formulas for how much to sow and store | people starved beside free land. Now these are habits that families try, judge and copy |
| Every ox was stolen about once a year, since people expected the same trouble for taking an apple and an ox | no herds |
| Raids were judged without what a wound costs | raids far too often |
| Prices rested on other prices | a kilo of copper was worth billions of hours |
| Things were made from stuff nobody had | up to 247 tonnes a year from nothing |
| New sicknesses jumped from animals 400 times too often | a plague every 15 years |
| People looked for the last crumb of the month and crossed off their own crop | five sixths of the harvest was left on the fields |
| A part cut with a better tool counted as another thing than the one a way asked for | better tools made people forget what they could build. Height was held at 6 to 8 storeys. After the repair: 10 and 11 within 25 years |

Since the last repair four new worlds are growing from year 0. Look at next, in this order:

1. Do people grow past 30,000, and does height follow? If numbers rise and height does not, the reason above is wrong.
2. `lab climb` on the best worlds, then the first real use of `lab remove`.
3. *Kept*, *Next problem* and the staged scenes of a group that changes its goal, splits and outlives its founders.
4. **More of real nature** above about 15 storeys: steam that pushes, lenses, magnets, acids, springs. Not before worlds get near it.
5. Then rounds (step 5): many futures, proof by four sets of 20 futures, one separate reviewer after each round, a short plain report, the page.
