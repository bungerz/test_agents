# Who decides?

27 December 2026. Agreed with the user. **The goal, in their words:** people end up "making decisions to live in groups and what are the group organizations. Like does democracy come up naturally? [...] are there better ways to organize we do not know of?"

This page is written before the engine is finished, so that nobody can move the goal afterwards.

**The idea.** People can say what they want done. Everybody else learns one thing: *is this one's word worth following?* It is, when things went well after going along with it, or when it hurt not to. Leader, tyrant, democracy, office, law are patterns that may come of this. None of these names is in the program that runs people.

## Step 1: can it carry a small piece of our world?

A town with a company, a court, a school, an elected council, and a neighbouring town. It is placed by hand: only what stands in people's heads, who holds which thing, and what lies where. It is a **test only** and never counts as something people built. Then 100 years go by, and everybody is replaced by their children.

| | What is placed | "It works" is measured by | What is missing in the twin town |
|---|---|---|---|
| Company | somebody holds a workshop, others work there and are given food for it; what is made is swapped | useful things in use for each person | nobody can give anything for work that was done |
| Court | who was robbed says so; people go by the word of whoever wears the judge's band, and that word is to hit the robber or make them give back | things taken by force for each person in a year (few is good) | nobody can see who wears the band |
| School | whoever knows a hard craft shows it to the young and is given food for it | how well people older than 25 master the hard craft | nobody can show anything |
| Elected council | everybody names the one they would go by; in what is done together people go by whoever is named by most | how often what is done together is what the most-named wants, when most others by themselves would have wanted something else | nobody can see who is named by how many |
| Neighbouring town | each town has a food the other lacks; people go over and swap | of the food each person eats: the scarcer kind | the road is closed |

**One of the five holds** if in the years 80 to 100 it reaches at least 60% of what it was in the years 10 to 20, **and** is at least one and a half times as good as in the twin town in the years 80 to 100. (For things taken by force both the other way round.) In at least 4 of 5 runs with fresh luck (11 to 15; luck 1 to 5 is for practice).

*Added before the test, 27 December 2026: in practice I had used luck 1 to 20, so 11 to 15 were no longer fresh. The test uses 111 to 115 instead. The council counts only if there was something to keep (at least 5% in the years 10 to 20). "Taken by force" also counts what somebody handed over because they were hit after refusing. The marks did not change.*

**Step 1 passes** with at least 4 of 5. The engine may not get anything that serves only one of them. If it does not pass, I stop and say so.

### Result of step 1, 27 December 2026: **not passed**, 3 of 5 instead of 4

Luck 111 to 115, once, after 100 years with everybody replaced (`town/test1.txt`; program ca8382e):

| | holds in | years 10 to 20 | years 80 to 100 | twin town |
|---|---|---|---|---|
| Company: useful things for each person | **5 of 5** | 1.42 | 1.19 | 0.51 |
| School: how well the older ones master the craft | **5 of 5** | 0.71 | 0.56 | 0.01 |
| Neighbouring town: the scarcer food for each person | **5 of 5** | 1.27 | 1.30 | 0.06 |
| Elected council: the one listened to most gets their way | 3 of 5 | see below | 0.94 | 0.46 |
| Court: things taken by force, for each person in a year | 1 of 5 | 2.01 | 0.73 | 1.04 |

**The council.** The two runs that count as "no" are gaps in my measuring. In their years 10 to 20 the one most listened to never wanted anything else than the others (0 of 0 times), and the program writes that down as "never got their way". Before and after they did (`town/council.txt`): in luck 111 8 of 8 times in the first five years and 17 of 20 in the years 75 to 80. The test stays failed all the same: a test is not re-scored after it was seen.

**Second try, agreed with the user; this rule was written and saved before it was run.** Only the counting of the council changes: its early share is taken over all occasions of the years 0 to 20 instead of 10 to 20, the late one over the years 80 to 100 as before. With fewer than 5 occasions in either, it counts as not held. Everything else stays: the engine, the town, the marks. Fresh luck 211 to 215, once. At least 4 of 5 parts, each in at least 4 of 5 runs.

**Result of the second try: not passed again**, 3 of 5 parts (`town/test2.txt`; program ba1e166). School 5 of 5, neighbours 5 of 5, council 4 of 5, **company 3 of 5**, court 2 of 5. In its two misses the company was 1.4 times as good as in the twin town; 1.5 was needed.

**How often does each part really hold?** Two tests with different misses say that five runs are few. So once 80 more runs (luck 301 to 380, `town/many.txt`), as information and not as a third test: neighbours 80, school 79, company 73, council 62, court 15 of 80. The council lies just under the four in five that were asked for. The court does not hold. A town like this would pass a test of five runs about two times in three.

**What the council really is.** The table above says "everybody names the one they would go by". While building I found that this is already half an election, and changed it: now people only *see* to whom the others listen. So what holds here is a person whom people follow because others follow them. That is less than an election.

**The court** really makes little difference. Without it people defend themselves, and by the end robbery is only about 1.4 times as frequent.

### The user's verdict: a warning, not a fail. And what is a court good for?

By the marks written down beforehand step 1 was missed twice, and that stays written here. The user reads the whole of it as "pretty good, a warning at most", and asked what makes a court useful to people, on a big scale. That question found a mistake of mine.

**I had measured the wrong thing.** I counted robberies for each person. What a court changes is **how many people can live together**. Years 80 to 100, the same luck in each line, luck 601 on (`court/size.txt`, `groups/examples/size.rs`):

| People in each town at first | Runs | More people with a judge than where nobody sees the band | than where the band is seen but means nothing at first |
|---|---|---|---|
| 50 | 40 | +30% (+- 11) | +17% (+- 8) |
| 150 | 40 | +63% (+- 8) | +39% (+- 8) |
| 400 | 24 | +73% (+- 10) | +45% (+- 9) |

**The larger the town, the more a judge is worth.** The single person does not live better there (5.6 against 6.2 in the largest), because it is more crowded. This was found while looking and is not a test passed: the first hint came from luck 401 to 424 and 501 to 524, the table from fresh luck. Why more people live is not known yet: robberies fall by only 10 to 20%.

**Two guesses that did not hold.** Size makes robbery itself no more different (25 to 400 people). And feuds are not the reason: with a switch that makes people resent every blow (`resent`, off), only about one in ten person-years sees revenge, and a judge who forbids it changes nothing.

## Step 2: does it come by itself?

300 invented worlds nobody has seen (1001 to 1300; practice only on 1 to 100), 500 years. People begin in small groups. They know how to fetch food, and at first they trust their own word most. Each world is lived again with one thing changed.

1. **It finds what Earth found.** (a) people can leave more easily: more people decide; (b) what somebody has can be hidden: more people decide; (c) somebody can sit on the source of wealth: fewer decide. At least two of three come out clearly, none the wrong way round.
2. **It outlives people.** In at least half of the worlds with an organisation it is still there when everybody who began it is dead.
3. **The worlds don't die.** In at least three of four there are at the end at least 70% as many people as at their best time.
4. **There is variety.** At least five clearly different ways to organise, each in at least 3% of the groups.

**How many decide** is a number between 1 and all: one over the sum of squares of everybody's share in what the others go by. "Clearly" means: the difference between the paired worlds is more than twice its standard error. "An organisation" is a group in which what people do together is decided by fewer than all acting for themselves, that is: people go by others' words for more than half of the weight. How ways to organise are told apart is written here before the 300 worlds are lived, and before then only practice worlds are looked at.

If a mark is missed, I say which one and why, and do not patch it.

### Written down before the 300 worlds are lived

**The worlds.** Twelve places each; some feed twenty, some many hundreds. Eight groups of 25 begin, who know how to fetch food and trust their own word. Each world has three things people can do together; each needs its own number of hands (3 to 300) and brings its own yield. As drawn, leaving costs much, nothing can be hidden and there is no source to sit on. The three changes: leaving costs a tenth; what somebody has stays unseen four times in five; every place has a source that only its holder can let others work with.

**Whose word counts** (`read.py`, function `way`). A look at every place with ten or more people, every 20 years. In this order:

1. Fewer than half of the seasons bring anybody to a joint work: *nothing together*. There is nothing to decide.
2. People go more by their own word than by all others': *each by their own word*.
3. One person has at least 0.4 of all weight: *one person*, or *whoever wears the band* / *who holds the source*, if that is the reason that stands in people's heads.
4. The people with one sign have at least 0.15 more of the weight than of the heads: *the old*, *the poor*, *those often right* and so on.
5. Otherwise *all alike* if at least 40% count, else *a few, by no one sign*.

*Nothing together*, *own word* and *a few, by no one sign* are not counted as ways to organise.

**How many decide** is compared on a scale that does not depend on size: the logarithm of the deciders over the logarithm of the people. 0 is one, 1 is all alike. The mean of all groups in the last 200 years, world by world.

**Outlives its founders:** the same way in the same place 80 years later, and at two of the three looks between. Nobody lives longer than about 65 years after growing up.

**Best time:** the largest number at any look, or the 200 of the beginning.

Marks 2, 3 and 4 are read from the worlds as drawn; the changed ones are shown beside them.

**What practice (worlds 1 to 100) let me expect, so that nobody can say later I did not know.** Marks 2 and 3 hold, mark 4 hangs by a thread, and mark 1 fails: where things can be hidden, slightly *fewer* people decide, not more.

**A piece I built and took out again before the freeze.** Seeing that, I gave people a voice on who should hand over what to whom: to all alike or to the bearers of one sign. Only 4% ever handed anything over, which is no more than they try out by chance. And it was against the first rule: an ability for one situation, with the list of possible receivers written by me, added because a mark looked bad. It is not in the program.

**Three guesses from the practice worlds, written down before the 300 worlds were looked at for them** (`where.py`; not marks, and they change no mark):

1. *What decides whether all count alike is how much of the common yield falls to everybody, also to those who did nothing for it.* Rank correlation in 70 practice worlds +0.58, by chance up to 0.24. It holds if it is above +0.3 in the 300 worlds.
2. *The harder it is to leave, the fewer worlds have all count alike* (-0.33 in practice). It holds if it is below -0.15.
3. *Groups go through ages:* first one person or whoever wears a band, then all alike, then those who are often right or most listened to. It holds if each of the three is most frequent in that order of time.

4. *The turning point is the day people begin to answer robbers together* (`turning.py`). In 79 places of the practice worlds the number of deciders jumps from 0.64 to 0.86 on the scale of mark 1 at the very look at which a lasting word about robbers comes to stand, and blows for not obeying rise from 0.12 to 0.55. Before and after that it hardly moves. It holds if the jump in the 300 worlds is above 0.1 and more than twice its standard error.

### What was repaired in the engine before the freeze, and what that means for step 1

- **A thing's worth fed on itself.** What people thought a thing was worth could climb without end. Now what one got counts by what the body gets of it, or by what it brings once passed on.
- **Ties favoured one side.** Between equally listened-to people the longest resident won, and between equally good wishes "everybody for themselves" won. Now a tie means nobody, and one's own wish.
- **One size of work for a whole world.** Now there are three, each with its own number of hands.

The placed town of step 1, 80 runs (luck 301 to 380), how often each part holds:

| | company | court | school | council | neighbours |
|---|---|---|---|---|---|
| engine of step 1 | 73 | 15 | 79 | 62 | 80 |
| engine of step 2 | 76 | 54 | 59 | 19 | 80 |

So the court holds far more often, the school less often, and **the elected council now holds in only one run of four**. Part of the good result of step 1 rested on the faults above. `cargo test -p groups --test town`, which asks for the mark of step 1, is red with this engine. It stays red; nothing was turned until it fits.

### Result of step 2, 27 December 2026: **not passed**, and the reason goes deeper than the missed mark

300 worlds, each lived four times, run once with the frozen engine (2b31693). All numbers in `step2/`, all worlds to look at in `docs/public/groups`.

| Mark | Result |
|---|---|
| 1. What Earth found | **Missed.** Leaving is easy: more count (+0.020 ± 0.006), as expected. Things can be hidden: fewer count (-0.020 ± 0.005), the wrong way. A source to sit on: not clear (+0.010 ± 0.006) |
| 2. Outlives people | Met, 257 of 300 worlds |
| 3. Worlds don't die | Met, 240 of 300; 38 died out |
| 4. Variety | Met, exactly the five ways that were needed |

**The four guesses written down beforehand.** (1) The more of the common yield falls to all, the more often all count alike: **holds**, +0.64. (2) Harder to leave, fewer all alike: **does not hold**, -0.10. (3) Ages, first one person or a band, then all alike, then those often right or most listened to: **holds**. (4) The turning point is the day robbers are answered together: **holds**, from 0.59 to 0.84 in 471 places. And the guess in `docs/STEP_BACK.md`: where nobody can hit, fewer decide: **holds**, -0.26 ± 0.02 in 51 worlds; all alike in 0.5% of looks instead of 37%.

**Found after the test, and it takes away most of what the marks seem to say** (`made.rs`, `made.py`). "Whose word counts" was read from what stands in heads *for* others. But heads hold as much *against* others, and people do the opposite of what those want. So I looked at what groups really do:

| First 60 worlds, years 100 to 500 | made of the possible |
|---|---|
| what they really made | **0.49** |
| if each had done what they wanted | 0.64 |
| if all had followed the one most listened to | 0.77 |
| if all had done what most wanted | 0.90 |

- What most want gets done in only half of the seasons, also where "all count alike". **That is no democracy.**
- Where people can't hear each other they live better (+0.46 ± 0.05, about a tenth), and just as many live there.
- With signs shuffled between people everything stays the same. What they learned about each other brought them nothing for their work.
- What does matter: being able to hit robbers. Without it a third as many people live.

**Why they decide so badly is open.** My guess, that opinions pile up over centuries and cancel out, was tried once on 12 practice worlds in a separate copy: with fading opinions 0.52 instead of 0.50. Not the main reason. The engine was not changed.

Marks 2 and 4 therefore count ways of *listening*, not ways of *deciding*. Step 3 does not begin.

## Step 3: groups of groups

Goes on if groups of groups last longer than a lifetime in at least a quarter of the worlds. Details follow before it is run.
