# A society that learns

27 December 2026. This page is written before there is an engine, so that nobody can move the goal afterwards.

**The idea.** Not parts built by hand, but one step, repeated: people meet. Everybody **looks** at a few others, **foresees** what comes next, **does** what they foresee to feel best, **is surprised** and learns from it, and **shows** what the others' deeds mean to them. The others feel that. People are born and die, and children start with their parents' nature, slightly changed. Nothing else is given: no signs with a meaning, no trust, no promises, no groups.

## What was tried before, in small calculations

The code is next to this page. All very simplified, few runs, numbers chosen by me.

| | Question | Answer |
|---|---|---|
| `1-talk.py` | Does it help to hear what others are about to do? | **Hardly**, about 2%. This had been my proposal after step 2 of `groups/`. It is dropped |
| `2-room.py` | Where could people live much better together than clever people who each look after themselves? | A protection for all +20%, something that can be used up +6 to +69%, bad luck that hits one at a time +12%, all going the same way +47 to +52% |
| `3-word.py` | Do people get out of the trap if they can agree and hold each other to it? | **Hardly**: 1.15 to 1.17, where 1.28 is possible. With people who decide for all it gets worse |
| `4-word-feelings.py` | The same people with human feelings? | 25% of the way instead of 9% |
| `5-faces-first-try.py` | No agreements at all. Only: others' reactions are felt | **Failed**. They learned almost nothing, also not what was good for themselves. They added up how they felt over the next seasons |
| `6-foretelling.py` | The same, but they learn to foretell what comes next | They learn. Reactions help in three of four situations; shown to the wrong person they don't |
| `7-size.py` | Larger groups, more people seen | Protection for all: 76% of the way with 25 people, 71% with 100, 88% with 400 (one run). Things that can be used up: 65%, 41%, and nothing with 400 (one run). Going one way together: nothing |

In `7-size.py` a feeling for others ten times weaker brought almost nothing. So that strength has to come from births and lives, or I would be turning a number.

## Step 1: does it learn anything?

**Situations drawn by luck.** Five deeds that mean nothing to anybody. Luck decides what each does: for whoever does it, for everybody, for later, for somebody else; whether it pays more when many do the same; how fast all this changes. Nobody, me included, can have fitted the people to them. Situations 1 to 50 are for practice. The test is on 1001 to 1200, once, with the engine frozen. Groups of 25, 100 and 400 people; for 400 only the first 60 situations, because of the time.

**How well they live** is what the body feels, without what they feel from others' faces, in the last quarter of the time.

**The best possible** is calculated from outside by somebody who knows how the situation works and decides for all.

**Marks:**

1. **Half of the way.** Added up over all situations: (with everything - without faces) / (best possible - without faces) is at least 0.5, for each of the three sizes.
2. **Also where all must do the same.** In situations where a deed pays at least twice as much when all do it as when one does: (with everything - without faces and without looking) / (best possible - the same) is at least 0.5, for each size.
3. **My hands off.** Everything inborn (how strongly one feels others, how far back one remembers, how far one looks ahead, how curious one is) starts ten times too small, and in another life ten times too large. The end differs from the usual one by less than a quarter of what was gained in mark 1. On the first 60 situations.

How many people one can look at and meet in a season is a limit of the body and not inborn in this sense. It is tried at half and at double and told, without a mark.

**Also lived:** without looking; with faces that are shown to the wrong person. If the wrong person does as well, faces mean nothing.

**If a mark is missed, I say so and stop.** No number is turned to save it.

## Fixed before the test: what exactly is lived and counted

Written after the practice and before the first look at situations 1001 to 1200. The marks above have not been touched.

- Every life lasts 700 seasons, about nine generations. Groups of 25 live in 12 places, groups of 100 in 8, groups of 400 in 6. The last 175 seasons count.
- **Mark 2 is taken in the stricter way:** only situations where a deed *works* only together. Where a deed pays more because others' work helps me too, faces have an easier time, so that number is told but doesn't count.
- **"Without looking"** means: seeing neither what others lean towards nor keeping an eye on anybody.
- **Mark 3** holds only if both starts, too small and too large, hold.
- The step as a whole is passed only if every mark holds for all three sizes. That's nine yes.
- `marks.py` does the counting. The engine is the commit that adds these lines.

**What changed in the engine during practice**, on situations 1 to 50 only:

| Change | What it did |
|---|---|
| People show what they lean towards and can think again before they act | Better at first; in the end it brings nothing |
| Curious about what they are unsure of, instead of trying at random | Better, also for people without faces |
| Everybody in a small place sees what everybody does | Better |
| A second learner for "what is the future worth" thrown out; they walk forward in their minds instead | Simpler and better |
| Judging by "what if we *all* did that, me too?" instead of "what if the others did that?" | Feeling others ten times more strongly stops doing harm |
| A need grows as long as it isn't met, and one gets careful with what has cost one something; both in parts of themselves | The four starting numbers nearly stop mattering |
| Frowning only as far as one is sure; and looking forward to what nobody knows yet | Groups get out of ways they were stuck in |
| Taking after those who live better | **Worse.** Caring for others died out exactly where it was needed. Taken out |
| Getting to know one's own doubt | **Worse.** Taken out |

I saw the numbers of situations 1 to 50 many times while doing this, so they flatter the engine. Only the test counts.

## The test: passed

Once, on situations 1001 to 1200, with the engine of commit 8bb7c10. All lines are in `test/`; `python3 results/meet/marks.py results/meet/test/*.txt` counts them again.

| | 25 people | 100 people | 400 people |
|---|---|---|---|
| **Mark 1:** part of the way to the best possible (needed 0.50) | **0.67** | **0.65** | **0.75** |
| **Mark 2:** where a deed only works together (needed 0.50) | **0.69** | **0.66** | **0.82** |
| **Mark 3:** every start ten times too small, off by (allowed under 25%) | **6%** | **4%** | **14%** |
| every start ten times too large, off by | **4%** | **4%** | **0%** |
| *Faces shown to the wrong person* | *-1.31* | *-0.73* | *-0.51* |
| *Without looking* | *0.70 against 0.74* | *0.75 against 0.74* | *0.75 against 0.75* |

**How sure:** drawing the situations again by chance, mark 1 lies between 0.58 and 0.74, 0.56 and 0.73, 0.63 and 0.84.

**What is not good, plainly:**

- **Faces also do harm.** People live clearly worse with them in 18 of 200 situations with 25 people and in 35 of 200 with 100. Clearly better in 69 and 72. In the rest there is little to gain together. The first look says it happens where the world changes and people hold each other to what was good before; not checked for all.
- **Looking at certain people brings nothing.** I had expected leaders to come from there. Here everybody sees the same, so nobody is worth following.
- **Faces for the wrong person don't bring nothing, they do great harm.** People then bend to blame that has nothing to do with what they did.
- **Five nameless deeds are not a society.** No land, no things, no hunger. The step shows that the way of learning works, no more.
- **Not lived:** half and double the number of people one can see in a season, which I had announced without a mark. Still to do.
