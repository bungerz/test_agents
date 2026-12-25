# Where the work stands, and what comes next

Last changed on 25 December 2026, in step 4 of 5. Read this first, then PLAN.md (the phases and when each one ends) and DIARY.md. How to run worlds at home: AT_HOME.md. Where it could go in the long run, and why laws of nature should replace the list of facts: VISION.md. The newest proposal, one mind that finds its own words: ONE_MIND.md.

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

## Round 1: the rules stand still

Between 24 and 25 December the rules of the world were changed about 35 times, and in step 4 no version ever ran longer than 500 years. Worlds that are thrown away every few hours show mistakes in the program, but not what a people does in the long run. That was tried first with the version of 25 December, 06:05 UTC (`eba55dd`), which still gave people rules by mistake. It holds for good from the cleaned version on:

1. **Nothing about how the world works changes while a round runs.** Making the program faster is allowed only if saved worlds come out byte for byte the same (`lab alike A B`). What looks wrong goes on the list below. Only a mistake that makes the world impossible (things from nothing, a crash) ends a round early, and then all its worlds start again.
2. Twenty small lands (`--size 12`, seeds 1000 to 1019) grow with the cleaned version to year 600, then the first four of them (1000 to 1003) to year 1,500. When the round ends: PLAN.md, phase 1.
3. Then everything on the list is weighed together, by one question: what holds back the climb most? At most a few changes, all at once, facts of nature or abilities of the head only. Then the next round.
4. **Many worlds on a big computer** (`ON_A_CLUSTER.md`) only make sense for a version that has stood for a whole round and has a question that needs many worlds: how often does a step come, and did A make B possible?

What the worlds before showed (version `091643e`, four small lands, 400 to 500 years): 15 to 16, 13 to 14, 11 and 10 storeys. World 4 held 15 to 16 from year 150 to 500 with about 4,000 hungry people, no farming, iron tools and hand mills. Height does not follow numbers.

### First: the program against the main rules

The user asked whether the plan contradicts the main rules. It did in places (states and countries as goals, 300 years instead of 500), and so did the program. All of `world/src` has been read against the main rules, and everything found was taken out in one go on 25 December (BUILT_IN.md, "Given by mistake, and taken out"). The four old worlds were practice only. They were stopped at years 500 to 575 (DIARY.md).

**The same check comes before every later round.** If a rule has to be written for people, they have not discovered it.

### To weigh after round 1

**First, what the reviewer found (25 December, checked in the code):**

- Punishing hours are added to a group's common work (`p.did` in `act_on`) without being taken from anyone. Layers, acting as one and "state" rest on them.
- The scoring of rules about what the dead leave favours those closest to them by hand. Take it out, and let people carry the rule out themselves, so that it can fail.
- When people judge a gift from the common heap, a gift to the robber counts as if they all shared it. It has to count as nothing for everyone but the robber.
- An empty heap does not count as a broken word as long as any other rule that fills it is unused.
- `lean_on_someone`, "first one" and "obey", the ladder of marks and "things to pass on" come too close to outcomes. Each has to be built from something more general, or go.
- "Law" fits after one punished breach, "writing" in every home that can read. Both need stricter definitions.
- What stops the climb? Three suspects: the list of facts, full heads (96 to 98 of 100 ways, but only about 45 in use), full land. World 1004 climbed from 12 to 22 storeys although the first two held there too. Test: from the saves of year 200, several futures each with heads for 200, with all facts known, and unchanged.

**Then the older points:**


- **Large groups do little.** Since whole groups can join others, more than 1,000 people act as one within 175 years on a small land. But when all groups made of groups are taken away (`lab without --cut over`), little changes. In three practice worlds, six pairs of futures of 15 to 20 years each, homes lost 59 instead of 33 hours a year to others, 95 instead of 75, and 80 instead of 60 (worse in 17 of 18 pairs), and 4 to 6% fewer ways of doing things were in use (15 of 18). Hunger, births and storeys did not clearly change. On a small land one group soon holds nearly everyone and has no rival. Is a larger land what is missing, or something large enough to need so many hands?
- **A few homes work more hours than the month has.** Found on 25 December with the strict version of the program (`debug_assert` in `step.rs`): when they get food, and sometimes in the fields or when they make things. In four worlds it was at most 0.03% of all hours, but in single months up to 1,900 hours instead of 490. Too little to bend a history, still work from nothing. Run the strict version before the next round.
- Lifted water has no use, though people can build what lifts it. In nature it brings river water to fields that lie higher, and keeps deep mines dry.
- Ore costs the same to dig at any depth. In nature, deep ore is harder to reach, and below the water table pits fill up.
- The best tools stay with one to three homes, though neighbours would gain by them. Do they not see them, or can nobody afford them?
- Of 1,078 homes in world 4 nobody ever noticed that dung feeds the soil or that sickness jumps between people.
- After that: saltpetre, magnets, lenses, medicine.
- `lab climb` and the first real use of `lab remove`; *Kept* and *Next problem*; one separate reviewer; the page with new worlds.

## Later: villages, towns and countries as one body

Measured: about a thousandth of a second for each person and year on one core. A million people for 1,000 years are about 12 days on one core, billions are out of reach. So above some size a group whose people have become predictable has to be carried on as one body. Rules for that, so that it stays honest:

1. Not before groups of that size come about by themselves among single people. It only saves computing; it must not create anything.
2. How such a body acts is learned from watching its own people, never written by hand.
3. The same village grows both ways, person by person and as one body. Only if births, food, inventions, quarrels and splits come out alike may it be carried on as one.
4. It opens up into single people again when something unusual happens: an invention, a revolt, a war, a sickness, people leaving or arriving. Inventors and founders always stay single persons.
5. A person can belong to several bodies at once (a family, a village, a band of traders).
