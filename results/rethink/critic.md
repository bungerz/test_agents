# Is the rebuild the right next step? Findings of an independent critic

Code read: /home/user/test_agents at commit 800d8fe. Nothing there was changed. All changed code is in `critic.patch`.

How to read this: **[measured]** = I ran it. **[project]** = measured earlier by the project, I only read the result. **[code]** = read in the code, not run. **[inferred]** = my conclusion, can be wrong.

**The weak spot of all my measurements: one practice map (163), one run for each case, one year range. Differences under about 5% mean nothing.** Work was stopped on request before the 8-map comparison; see "Open" at the end.

## 1. Verdict

**Change the plan. Do not start with groups that own and give out work.**

What binds first is that a family gains almost nothing when somebody else makes its things. All the making a family needs is about 60 hours a season, of about 1,600 it can work. A perfect master would save it at most 17 of these, about 1% of its time, and 44 to 64% of its time is idle anyway. A group that owns a workshop changes none of these numbers.

## 2. The arithmetic of one full-time maker [measured]

Map 163, 12 x 12 squares, 16 bands. "Growing" is year 510 (7,702 people). "Full" is year 688 (14,605 people, growth nearly stopped, close to the state of the big world in year 1000).

| Per home and season | Growing, 510 | Full, 688 |
|---|---|---|
| Hours it can work | 1,626 | 1,613 |
| Of these idle | 1,045 (64%) | 715 (44%) |
| Hours of food work it needs | 520 | 768 |
| Hours to keep up everything it uses, made by itself | 58 | 63 |
| The same by a full master (practice at its limit) | 41 | 46 |
| **Most a customer can save by buying everything** | **17** | **17** |
| Homes in the square of a usual home | 31 | 66 |
| Customers a maker of everything needs, at the highest price (1.2 x own cost) | 7 | 10 |
| The same at a price half way | 11 | 14 |

What the maker loses: the food it does not gather, 768 hours' worth. What it gains, in the full world: 10 customers x 46 hours = about 460 hours of making in place of 768 of food work (at the highest price); 14 x 46 = about 650 hours (half way).

- **Does it pay?** On paper yes for the maker, if it makes everything for 10 to 14 homes. For the customer hardly: 0 to 17 hours a season.
- **One product is not enough.** Customers needed to live from one kind of thing (growing world): fishing net 20, storage vessel 32, loom parts 128, a bone blade 177 to 955. A square has 31 to 66 homes.
- **How many makers could there be?** If masters made everything for everybody, that is 46 of 1,613 hours: at most about 3 families in 100 working full time, or about 7 to 9 in 100 working only as long as their food takes. No town comes out of that. [inferred from the numbers above]
- **The number that decides: 60 hours.** Practice (at most twice as fast, craft.rs:254) comes second: even an endlessly fast master could save a customer no more than these 60 hours.

## 3. What a perfect outcome would bring

| Case | Result | Kind |
|---|---|---|
| Best things anybody in the square knows how to make, free for all, full world, 24 years | people 16,473 against 14,605 (+13%), hours a year 947 against 1,105 (-14%) | measured, 1 map |
| The same, growing world, 60 years | people +14%, hours -18% | measured, 1 map |
| The same, "hand tools for everybody, free", 4 maps, 300 years | people 2,126 against 2,446, hours 914 against 926: nothing | project, results/summits |
| All five big works standing everywhere, full world, 16 years | people +1%, hours -1% | measured, 1 map, cut short |
| The same, growing world, 60 years | people +1%, hours -4% | measured, 1 map |
| The same on empty land (map 161), year 300 | people 4,424 against 1,001 | measured, 1 map |
| Finding and reaping food twice as quick, growing world, 60 years | people -4%: nothing | measured, 1 map |
| Big machines work for everybody, 4 maps | people +82%, hours 735 against 926 | project, results/summits |
| Heads hold 600 things in place of 160, 8 fresh maps | people x 2.1, kinds 493 to 1,143 | project, results/minds |

My first line does not agree with the project's own zero. Mine also shares all knowledge of the square and charges nobody for the work, so +13% is an upper limit of what your village could bring, not a forecast.

**A trap in the method:** most practice runs (about 300 to 350 years, few people) measure how quickly empty land fills. The big works look like the best thing in the world there and are worth nothing where the land is full. Earlier choices that rest on such runs may have the same fault. [inferred]

## 4. The four walls

1. **Only 24 kinds of use: true, but not what binds now.** nature/src/senses.rs:75 (18 tasks + 6). It is a real ceiling for science. But inside the 24 much is unused: the project's searcher reached 182 against 4.6 in digging and 52 against 5.3 in grinding [project]. Removing most false beliefs (4.8% to 0.7%) brought nothing [project], so better measuring would bring little today [inferred].
2. **Only families work and own: half true.** Groups already keep heaps of food (together.rs:675) and call members to work (Act::Toil, together.rs:63). They cannot own things, order things or promise pay [code]. But one family that makes tools needs no group at all.
3. **Nothing big can be built: half true.** One *thing* must fit into one season of one family (craft.rs:372 and 382). *Works* add up over many homes and years (works.rs:64), and take 1,500 to 12,000 hours or more (works.rs:36-45). The long fence stands almost everywhere; the ditch hardly anywhere. Having all five everywhere brings about 1% in a full land. So "that is why they do not need each other" is not supported. Things that take longer than a season, and using other people's things, were already built once and failed on fresh maps [project].
4. **Knowledge lives in heads: true, and the only wall whose removal has a proven large effect.** You put it last. But a library of everything for full heads brought little (20.9 to 22.0 steps) [project]: the room in the head was the limit, not where knowledge is stored.

## 5. What was missed

1. **The need is too small** (section 2). Needs in the code end: food, warmth, roof, keeping, cooking (craft.rs:296). Pleasure in new things has no effect on what anybody would pay. No want goes on growing.
2. **Hours saved turn into nothing.** Births and deaths follow food and health, not free time (live.rs, `bodies`). With half the time idle, saving hours pushes nobody.
3. **The search for a buyer ends at the first "no"** (together.rs, `of_their_own`: `if ... !self.swap(i, t) { break; }`), and starts only every second season. I let them ask up to 50 others at half an hour each, count what a worn thing is still worth, and not buy only to sell on [measured, year 520]:
   - swaps for food per home and season 0.35 to 2.7; homes that got a quarter of their food for things in the last year 0.2% to 25%;
   - but after taking off the food they themselves paid for things: 0.1% to 1.7%, and nobody reached half;
   - people 8,293 to 8,160, hours 747 to 762. **Much more trade, nobody better off.** Necessary, not sufficient.
4. **Everybody makes first and trades afterwards** (world.rs, `square`: all homes live their season, then the table). Whatever broke is already replaced when the seller comes. No mind weighs "make or buy" [code].
5. **Nature gives away the reasons for a workshop** [code]. One pot pays only its share of a full fire (acts.rs:885, 913, 956; `batch` is never used in people/). Whoever lacks the needed tool pays about a fifth of it, and a tenth of an oven, without having one (craft.rs:230 and the lines after it). On Earth both are main reasons for a potter or smith.
6. **Practice is shallow** [code]: at most twice as fast after about 1,500 hours and more, never better quality, and children start with 60% of it (world.rs:556).
7. **Nobody can build for somebody else.** Only what can be carried is swapped, 25 kg a hand (together.rs:1406). Storage rooms of about 400 kg, among the dearest things a home makes, can never be bought [code].
8. **Makers do not stay.** 12 years later 17 to 39 of 77 maker homes were still in their square [measured]. How many of all homes stay I did not measure.
9. **Fields do not pay better than wild food.** In the growing world about 8 of 10,000 ha are sown. Fields bring about 630 to 1,180 kcal an hour, other food 1,100 to 1,300 [measured].

**How it went on Earth** (abstracts and excerpts read, not whole papers). The earliest specialists seem to have made beads, part-time and in season, without much surplus food: [Thuesen and others 2023](https://consensus.app/papers/details/w:443c6c9b-51b8-475e-a1d8-5d27f6775d85/?utm_source=claude_desktop). In small societies feasts and valued goods created the demand: [Spielmann 2002](https://consensus.app/papers/details/w:14e9eba9-ec48-4029-bdf5-83a1d973f0c7/?utm_source=claude_desktop). That fits point 1: demand beyond bodily need came first, not the organisation.

## 6. Is "groups own, store, work and give out tasks" an outcome in disguise?

**Largely yes.** Owning, storing, working and giving out tasks together is close to the definition of a company. More basic abilities, from which it could arise or not:

- **A promise over time:** "I do this now, you give that later." Today there is only a general feeling of owing.
- **Words for things and places in agreements.** They can speak of who, what happened, give, take, hit, stay away, toil, but not of "this oven" or "that field" (together.rs:58-86). With "who may use this" in the language, common property is something they can say, not something the code provides.
- **Expecting others:** "I can get that from her, so I do not make it."

This suits the owner's rule of one general ability in place of special rules.

## 7. Is the village test fair?

No. I ran a version of it without any groups: in 77 places with 15 homes or more one family got full practice and all knowledge of the place [measured, years 9 to 12]. "Net" = food got for things less food given for things, as a share of what the maker needs.

| | Today's search | Search repaired |
|---|---|---|
| The others also know how to make things | net 2% | net 15%, 28% of makers live a quarter or more from it |
| Nobody else knows how | net 2% | **net 78%, 89% of makers live a quarter or more from it** |

- **It can fail for the wrong reason:** the search ends at the first "no".
- **It can pass for the wrong reason:** the others have forgotten how, or members obey an agreement. Neither shows that anybody is better off.
- With the search repaired and secret knowledge it nearly passes today, with no group that owns anything. So it does not test your walls 2 and 3.

**Fair measure:** customers must have more food or free time than in the same world without the maker, and the maker must live at least half, net, from it, for more than one generation.

## 8. The cheapest test that could prove me wrong

Take today's world **without** group ownership, repair the search, and make the gain large by force: everything made costs 5 times the hours, practice reaches 10 times. In my copy: `CRAFT=5 PRAC=9 ASKS=50 ASKT=0.5 WORN=1 NOPASS=1`, against the same with `CRAFT=1 PRAC=1`, starting from the growing world of map 163, then maps 161 to 168.

- **I expect:** homes that live at least half, net, from making rise from 0% to above 5%, without any groups.
- **If that does not happen, I am wrong:** then the gain is not what binds, and promises, groups or something else must come first.

This is a probe, not a rule for the world. I expect about 1 to 3 minutes a case on one map (what similar runs took), plus about 2 minutes for the starting world.

## 9. Order

For people who live from work for others (villages with trades, towns):

1. **The gain from dividing work is too small.** Repair nature first: a fire costs a whole fire, a tool must be there, practice takes years and changes quality. Then a want that does not end (liking what is rare, beautiful, new), as a property of minds.
2. **Search, and make or buy.** Small repair, needed, brings nothing alone.
3. **Big machines that only pay for many** (largest measured gain, +82%). Here promises and shared use begin to matter, and so does your wall 2.
4. **Room for knowledge.** For more people and more kinds of things this comes *first*: it is the only step with a proven large effect.
5. **Open-ended uses.** Needed for science, not yet binding.

I have not shown that repairing point 1 leads to towns. I have shown that without it the perfect result of the planned rebuild is small.

## 10. Open

- The comparison over 8 maps (free things for all, all works) was stopped; only map 161 was partly done.
- All works in the full world: 16 of 24 years. Quicker food and repaired search in the full world: not run.
- Test of section 8: not run.
- A fire that must be paid for whole: built into my copy (`FIRE=1`), never run.
- How many of all homes stay in a square for 12 years: code written, not built or run.
- Why farming stops near 25 to 30%: only looked at, not explained.

My programs were stopped, and the build folder, programs and saved worlds deleted. Kept: src (about 1 MB), scripts and raw outputs in out/. To build: in src, `cargo build --release --offline -j1 --bin crit` with an own CARGO_TARGET_DIR. Growing world: `crit --seed 163 --size 12 --bands 16 --years 510 --save FILE`.

[View these results in Consensus](https://consensus.app/quick/?q=origins+of+craft+specialization+in+prehistoric+small-scale+societies%3A+part-time+specialists%2C+demand%2C+population+size+and+economies+of+scale&utm_source=claude_desktop)
