# A review of the whole code

26 December 2026. A separate reader went through the whole program once, before round 1. Much was added since, and only single parts were looked at again. Now all of `nature`, `people` and `run` was read (about 10,300 lines). 14 faults were found and repaired, and one more while checking them. No rule for people was added.

**Round 5 is not touched.** It runs with the version from before. Its worlds can not be continued with the new one.

## What was wrong in the world

| | Fault | How much it mattered |
|---|---|---|
| 1 | **The wrong home moved away, or the program stopped,** when in the same season somebody nearby crossed the water | The review saw it only in test worlds full of boats. In truth it **ended a world of round 5** (1844 as one land, after the year 900) and one life of the test on fresh maps (1918) |
| 2 | **Clothes and tools from hides, bones and sinews nobody had.** A little was enough to make any number of things | Large: a third to three quarters of all such material came from nothing in the worlds looked at |
| 3 | Food for a common heap, and work agreed on, **vanished** when given while people of two places were together | Large: some 600,000 hours in one world of 500 years. Agreements were worth less than they should have been, so "groups do not help" has to be asked again too |
| 4 | A worn-out thing became **almost new** when given to somebody who had one like it | A third of all things that changed hands went to such a home; one in six of these was nearly worn out |
| 5 | Whoever died in a fight or on the water was **not missed at home**, so no agreement about the dead could begin there | Rare, but it hid a reason for agreements |
| 6 | Two groups could get the **same name**; the second lost what it had agreed on | 74 of 9,806 |
| 7 | One home could lose **several people at sea** in one season, with the same bad luck each time | Only with boats |
| 8 | **Casting** from finished metal things made copper from nothing | Only with metal |
| 9 | A **furnace** that gives more metal was forgotten, because the other result was the same | Nobody had got that far, but it stood in the way of whoever would |

## What was wrong in the tools for looking at it

| | Fault | What follows |
|---|---|---|
| 10-12 | `twins` did not take everything away for `things`, `uses`, `use:wearing`, `act:NAME` and `large:20` | **What the diary says about large groups (three comparisons) and about gifts and swaps of things (one) does not count any more.** It is asked again below |
| 13 | A world that died out was not saved, though the program said so | |
| 14 | A change in the tables of nature did not change the version number | Worlds of two natures could have been mixed. I know of no case |
| 15 | Found while checking: whoever knows more than 255 things confused one source of food with another | Not possible today (heads hold 160), but it would have been with larger heads |

## Checks

- All 49 tests pass, nine of them new, for these faults.
- Scenes with a known answer, two sets of 20 practice maps (221 to 240, 241 to 260): all passed.
- Eight practice maps (161 to 168), 350 years, before and after:

| Year 350 | Before | After | t |
|---|---|---|---|
| People | 3,630 | 3,635 | 0.0 |
| Usual home | 17.5 | 18.7 | 1.9 |
| Best anywhere | 50.3 | 49.1 | -0.7 |
| Kinds of things in use | 256 | 243 | -1.0 |
| kcal an hour | 1,297 | 1,306 | 0.4 |

**No difference that could not be luck.** So the faults made single things wrong, but they are not what holds people back. The earlier comparisons of one version with another had the same faults on both sides.

## Asked again

Practice worlds of 350 years, lived on for 24 years with and without, 12 pairs each, with the repaired `twins`:

| Taken away | Map 162 (5,375 people): people | toil and loss | Map 164 (about 4,950): people | toil and loss |
|---|---|---|---|---|
| nothing | +0.5% | -0.2% | -0.3% | +0.2% |
| all groups and agreements | **+3.8%** | -1.8% | **+2.2%** | **-2.2%** |
| groups above 20 homes | **+3.3%** | **-2.2%** | +1.9% | -1.0% |
| gifts and swaps of things | -1.0% | +1.3% | not asked | |
| holding a deed against a whole people | not asked | | +0.9% | -0.6% |

**In these young worlds people are a little better off without large groups.** Their most common agreement is to take from those who are not of them: "When somebody brings in a lot, all of us take twice as much from those not of us."

**My guess that robbing keeps worlds from climbing is not supported.** The same eight maps, 350 years from the beginning (a copy of the program, only to find out; forbidding it would be giving people a rule):

| Year 350 | As it is | Nobody ever loses anything to robbers | No agreements at all |
|---|---|---|---|
| People | 3,635 | 3,568 (t -0.1) | 4,193 (t 1.3) |
| Usual home | 18.7 | 18.7 (t 0.0) | 20.5 (t 1.0) |
| Kinds of things in use | 243 | 285 (t 1.5) | 257 (t 0.6) |

Not looked at: old, crowded worlds.

## A second report from outside, 26 December 2026

Another AI read the code of version ddf0e78 and sent the user a report. Every claim about a fault was checked in the code. **All six it calls new are really there**; for two the consequence is smaller than it says.

| What it found | True? | What follows |
|---|---|---|
| A machine driven by water or wind never makes work on a thing faster (`Try.place` is always 0) | Yes | Nobody has built such a machine so far, so nothing has changed by it yet. A ceiling for later |
| A home with good coats counts as naked when it thinks about another kind of coat, and makes a full set of it | Yes | Repaired in the test copy. It changes nothing on seven of eight practice maps, because hardly anybody ever wears anything: see `docs/STEP_BACK.md` |
| Whoever learns from the marks of others how something is made does not count that as useful | Yes, for the marks of others; with their own it counts | Repaired in the test copy. No clear effect on tools or people by year 350 (eight practice maps); whether marks spread more was not measured |
| People who look for reasons take every tool with a handle for softer than anything | Yes | Repaired in the test copy. No clear effect by year 350 (usual home 28.5 and 29.1, t 0.6) |
| Whoever crosses the sea loses the boat on landing | Yes | Repaired in the test copy |
| A steam engine burns nothing | Half: its fuel costs hours of work, but no wood is missing afterwards | No engine so far |
| Hides and bones come with hunting, fat as a material never does | Yes | To repair |
| Raw matter cannot be swapped | Yes; found here the same day (`results/born`) | Fetching is being tested, swapping not yet |
| Mortar never sets, dangerous animals are not dangerous, wool, wax, dung and shell cannot be had anywhere | Yes | Gaps in nature, on the list |
| Tanning goes by the names "bark" and "hide", not by what they are made of | Yes | Against my own rule for nature. To repair |
| The test for forbidden words proves little | Yes: it finds words, not ideas. What people are given stands in `docs/GIVEN.md` | |

Not taken over: that the first world should go (it stays, documented, as the user wished). Its remark that words, large groups and marks have not passed their tests is right and stands in the diary too.
