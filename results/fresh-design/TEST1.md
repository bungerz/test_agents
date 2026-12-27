# Test 1: is judgement the bottleneck?

27 December 2026, written before any code. The user: "Yes run the first test, and think big scale".

**Question:** if people know nature perfectly and only *judge* differently, by living their last year again with one change in it, do they get far beyond 1.3 times bare hands?

## The two sides
Same land, same first people, same bodies, same law of time and tiredness (`results/society/TIME.md`).

| | Knows what a single deed brings | Judges by |
|---|---|---|
| **old** | perfectly | the learned feeling for how life goes on (`society/` as it is) |
| **relive** | perfectly | reliving the coming year as the last one was, with and without the change |

**What a person in *relive* does.** They have a usual year: what they fetch in each month, and how much. Once a month they imagine changes and take the best one, if it is better than going on as now:
- 20 makings drawn by luck: use something on something, out of what they have and what grows here;
- fetching something raw as it is, picking up something that lies here;
- fetching something else, more, less, or nothing, in this month, this season or all year;
- going to a neighbouring place; living the year of somebody who is here.

Each is lived through in the head for two years with the true laws of nature and of the body, and felt with the same feelings as in *old*. The second year counts for as many years as one can expect to live and the new thing to last. No number for patience, none for curiosity.

**Left out, and told:** in *relive* nobody gives, takes, strikes, works the ground or tells of a day. They think of nobody's help. Somebody can stop fetching when they have as much as they wanted (*old* always goes for a full go, but can rest).

## Marks (from `DESIGN.md`, they don't move)
Fresh worlds 4001 to 4020, 100 years, once, program frozen and committed. Counted over the last ten years: all food fetched, against what bare hands would have brought in the same time and place. A world without people counts as 0.
- **Pass:** the median is at least **2.2**, and at least 15 of 20 worlds are above **1.8**.
- **Dead:** the median is below **1.7**.
- **Between:** one search for faults, one repeat on 4021 to 4040. Below 2.2 again is dead.

Practice only on worlds 1 to 50. A check that must hold first: what one person foresaw for a year is what then comes, when nobody else is there.

**What a pass would not show:** that people can do it when they have to learn nature themselves (test 2), nor anything about living together.

**My guess:** 70% that it passes.

## Before the run: what practice changed (worlds 1 to 20)
- **A fault in the law of time, repaired for both sides:** tiredness was felt only at the end of a season. People in *relive* found that out, did all their work in the first month and never felt it. Now it is felt for as long as one is tired.
- **A fault in the new judging:** a thing made from a larger piece was looked for under the wrong description, so it seemed to last 0 years.
- After both: median 1.84 in *relive*, 1.39 in *old* (60 years).
- The check holds: in 12 worlds, what somebody alone foresaw for a year is what came.
- For reading the result, not for the marks: many of the best tools are made of something that feeds, so they rot or get eaten. With lasting things only, a maker who always takes the best next step reaches 1.6 times after one step, 2.2 after five, 2.6 after ten (average of these 20 worlds).

## The run, 4001 to 4020 (once, `test1.txt`)
**In between.** *relive*: median **2.05**, above 1.8 in 11 of 20. *old*: median 1.27, above 1.8 in 3 of 20. The pass needed 2.2 and 15 of 20. So, as written before: one search for faults, one repeat on 4021 to 4040; below 2.2 again is dead.

## The one search for faults
A code review and my own reading. Only what differs from the description above was repaired; nothing new was given to people.
1. The head took today's amount of wild things for the whole coming year. Now each month is as it was a year ago ("as the last one was").
2. Somebody still busy with a plan judged a change of their usual year only for as long as the thing they were busy with lasts.
3. Full hands: what to drop was judged with the second year counting five times, a number for patience that this page rules out. Now it counts for the years one can expect to live.
4. Whoever moved away went on feeling with those they had left.
5. *old* didn't know what working the ground brings, though it should know every single deed.

The check now also holds with nothing held still: somebody alone, two years in, foresees the third year to within 0.01 in 24 worlds. (The first version of this check put the wild things back each month, which I had not written down.)

**The repairs did not lift the practice worlds** (1 to 20, 60 years: 1.72, before 1.84; that is before repair 3). They stay, because they are faults, not because of the result.
One proposal of the review was left out: that people can give up a plan. It is not in the list above, so it would be something new.

## The repeat, 4021 to 4040 (once, `test1-repeat.txt`)
**Dead.** *relive*: median **1.41**, above 1.8 in 6 of 20. *old*: median 1.13, above 1.8 in 2 of 20. The mark was 2.2. Judging by reliving the year does not carry people beyond 1.3 to 2 times bare hands, even when they know nature perfectly.

## What it did change (seen afterwards, no mark was set for it)
All 40 fresh worlds, median per world after 100 years:

| | old | relive |
|---|---|---|
| people | 6 | 389 |
| worlds without people | 7 | 0 |
| how life feels in a season | -1.5 | +0.1 |
| time spent resting | 12% | 84% |

In all 37 worlds where the last ten years of both can be compared, life feels better in *relive*. Part of this can come from being able to stop when one has enough, which *old* can't; the two were not taken apart.

## Why no further? Three quick checks
Practice worlds 1 to 20, 50 years, in a copy outside the project; not a test.

| | median | above 1.8 |
|---|---|---|
| as it was | 1.66 | 7 |
| **They don't hit on the right thing:** five times as many makings come to mind | 1.87 | 12 |
| **They forget how it was made:** one remembers the last twelve makings | 1.79 | 9 |
| **They need no more:** a body needs three times as much food | 1.93 | 14 |

Each helps a little, none reaches 2.2. The largest lift comes from needing more. People here have enough after about a sixth of their time, so a better tool can spare them at most a little tiredness (0.13 a season, where being half hungry is 1).

**My reading, not tested:** I was wrong that judgement is what holds growth back. Poor judgement made life miserable, and that is mended. But whoever judges well and has enough has no reason to go on. The two independent agents of 26 December said the same about another world: "they soon have enough".
