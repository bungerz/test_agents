# The first review of the whole code

26 December 2026. After each round somebody looked for faults in the results. The program itself had never been read from end to end by a second pair of eyes. Now all of `nature`, `people` and `run` was (about 10,300 lines). 14 faults were found and repaired, and one more while checking them. No rule for people was added.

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

Do large groups, all agreements, and gifts and swaps of things help? One practice world (map 162, year 350) is being asked again with the repaired program. The answer will stand here.
