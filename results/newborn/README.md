# The society is the network

27 December 2026, agreed with the user, who asked for something "so new, nobody thought about it", built "around new ai/ml capabilities". Written before there is any code.

**The goal stays:** see how people behave all in all, how they organise, and which kinds of organisation arise.

**The idea.** People share one small network that has learned to learn and has read nothing: it was raised only on worlds drawn by luck, never on a person or a society. After that its weights stand still. All else is learned by living, in what each one holds of past moments. What one can look at is decided by the world: who is near, what still exists, who is still alive. So **the world is the wiring of the network, and people change it by living.** How they are organised is the shape of that wiring.

**The line that is not crossed:** the network is trained to foretell, never to behave.

## The gates

Each can end the plan. A missed mark is told, never moved.

### Gate 1: the newborn

*Does it learn an unknown nature better than everything built by hand?*

- **Natures:** those of `results/ideas/ideas.py`: 24 nameless things to sense, 8 laws, 6 numbers that come of it. Two things must come together (`depth` 2).
- **Learning:** 150 own tries, picked by luck. Then 1,000 cases nobody has tried. Counted is how much of what comes is foretold, 1 is everything (`Mind.right`).
- **Mark 1:** at least **0.60** on average over natures 5001 to 5060. The best mind built by hand reached 0.40 on three practice natures. It is measured again on the same 60.
- **The left-out kind:** natures without any law of the form "more than". There are 12 hidden patterns over 4 of the 24 senses, and what comes depends only on which pattern a case is **nearest** to. Nothing in the training worlds works by nearness.
- **Mark 2:** in at least **3 of 4** of the left-out natures 6001 to 6060 at least as good as the best hand-built way. That is the one of the four (straight, fixed mixes, own ideas, looking up) that is best on average over these 60.
- **Raising:** at most ten hours on this computer. Practice natures are numbers below 5000. The test runs once, with the network as it is at the end.
- If the mark is missed but the result was still clearly rising, I say both and ask the user. The mark stays missed.

**What the training worlds are:** small random programs over the senses. Their steps are weighing up, comparing, both, either, bending, cutting off, switching. Comparing and "both" are among them, so the natures of mark 1 can come up as a rare special case. That is why mark 2 exists.

**The newborn that takes the test** (written on 27 December 2026, 16:39 UTC, as its raising began and before any test nature was seen):

- **How it thinks** (`newborn/think.py`, 6,028 numbers learned before birth). It weighs up what it sees by least squares. What still surprises it is held against every pair of things it sees, joined in many ways. The best are varied and tried again on what it remembers. What adds something to all it sees already becomes an idea, and is from then on one more thing it sees. Eight rounds, four ideas each.
- **Born different:** in which ways a head tries to join two things is drawn by luck at the start of each train of thought. What can be made of such a draw is learned before birth.
- **Six trains of thought** in one head; what it foretells is what they say together. On six practice natures: one 0.54, three 0.59, six 0.60 (network raised for 15 minutes).
- **Raising:** two newborns side by side, luck 1 and 2, three hours each on two cores. **Luck 1 takes the test**, luck 2 is only for gate 4. Command: `BORN=1 python grow.py born1 3 1`, then once `python compare.py born1.pt test`.

**How the raising ended** (27 December 2026, 19:40 UTC, written before the test). On the practice exam, with one train of thought, luck 1 sank from 0.84 / 0.52 / 0.24 (one, two, three things at once, after 72 minutes) to 0.73 / 0.44 / 0.26 at the end. Luck 2 ended at 0.85 / 0.51 / 0.28. Luck 1 also fails one of the checks with known answers: where everything is chance it should say that it isn't sure, and it is too sure. Its foretelling itself stays right there. **The test is run with luck 1 all the same**, because that was fixed before. Choosing the better one now would be picking.

**What I gave it, openly:** weighing up by least squares; joining always two things at a time; trying an idea out on what is remembered, as if each moment had not been lived; that a new idea counts only by what it adds; six trains of thought and the number of rounds. Which ideas, how to join, how far to trust a lucky fit, how much doubt, when to stop believing in more thinking, and how unsure to be are learned in worlds drawn by luck.

**What I changed from the plan:** it is not a transformer of 800,000 numbers. Two of that kind learned nothing on the practice exam (`docs/STEP_BACK.md`). Moving things and "how life goes on from here" are not in the training worlds yet; they are needed only from gate 3 on.

**Result, 27 December 2026, once: missed.** Every nature stands in `gate1.txt`.

| | Newborn | Best by hand | Mark |
|---|---|---|---|
| Two things at once, 60 natures | **0.49** | 0.36 | 0.60: **missed** |
| The left-out kind, 60 natures | **0.42** | 0.08 | as good in 45 of 60: **met**, 60 of 60 |

It is better than everything I had built by hand in all 120 natures. But mark 1 is missed, and the result was not rising any more. So there is no "still rising" to plead. More hours of the same raising would not help.

**Looked at afterwards** (practice natures only, 24 of each kind, not a test; `newborn/why.py`):

| Head | Two things at once | Left-out kind | New worlds of the kind it was raised in |
|---|---|---|---|
| Never raised, luck 1 | 0.53 | 0.37 | 0.81 |
| Never raised, luck 2 | 0.38 | 0.30 | 0.80 |
| Raised 2.4 minutes | **0.62** | **0.46** | 0.83 |
| Raised three hours, luck 1 (took the test) | 0.50 | 0.42 | 0.87 |
| Raised three hours, luck 2 | 0.56 | 0.44 | 0.87 |

1. **Long raising makes it a specialist.** It gets better in worlds like those it grows up in and worse in others. My training worlds are too easy and too much alike.
2. **Most of what it can do is the way of thinking I built,** not something it learned before birth. A head that was never raised already beats the hand-built ones. "It has learned to learn" promised more than is true so far.
3. **More living helps a lot.** With 400 own tries instead of 150 the heads get from 0.62 to 0.78, 0.56 to 0.73 and 0.49 to 0.63 (eight natures each). So there is something to gain for people who can use each other's moments.
4. **It is slow.** One thought about 150 moments takes about three seconds on one core. A hundred people who think once a season for 500 years would need about a week per world. I should have measured that before.

### Gate 2: nature

*Is there something to gain?* Who knows all laws gets at least 3 times what bare hands bring, and five rounds of making bring more than four, in 3 of 4 of 50 worlds.

*How it is counted* (written after looking at practice worlds 1 to 50, before the test on worlds 51 to 100): `meet/examples/knows.rs`. In each place a maker who knows every law uses everything on everything, round after round, and keeps what is best for each purpose. Counted is the food one go of gathering brings with the best tool and the best way of preparing the food, with the goes for making the tool taken off (a tool is good for 30 goes). Averaged over the places of a world where something can be eaten. "More" means at least 2% more. What working on the ground brings is told next to it.

**Result, 27 December 2026, worlds 51 to 100, once: narrowly missed.** Both conditions hold together in 36 of 50 worlds; 38 were needed. Each alone would have been enough: at least three times bare hands in 43, five rounds more than four in 41. I first counted them each alone and wrote "passed" (commit before this one). The mark says "and", so that was wrong. On the practice worlds both held in 43 of 50.

The usual gain after 0 to 6 rounds: 1.8, 2.7, 3.2, 3.8, 4.3, 4.7, 4.8 times. Working 60 goes on the ground makes 2.4 times as much grow there. All worlds: `gate2.txt`. Nothing in nature is changed because of this. Whether to go on is the user's decision.

**What it means all the same:** I had guessed that nature might be at fault, because people in `meet/` gained nothing from making things. It was not: how food is gathered and prepared has not been changed, only the ground. In most worlds a gain of about four times lay about and nobody found it. So most of the fault is in the heads.

### Gate 3: handing on

*Does knowledge grow although nothing in the network changes any more?* 20 people, ten lives long. The tenth generation foretells better than the first in 3 of 4 worlds. It is worse when they can't look at each other, and worse when nothing lasts, each in 2 of 3. How many worlds, and how it is counted, is written here before the first run.

### Gate 4: the society

60 fresh worlds, 2001 to 2060, 500 years, once.

- **Organising:** in half of the worlds, whose mind counts for whom is clearly not chance (compared with faces mixed up), and has the same shape 100 years later, when all who began it are dead. Over all worlds at least three clearly different shapes.
- **Snowball:** in half of the worlds one go of work brings at least twice what bare hands bring, and more in year 500 than in year 400.
- Two newborns raised with different luck, 30 worlds each. If the shapes follow the newborn and not the land, I say so.

## My guesses beforehand

Gate 1 55%, gate 2 75%, gate 3 50% if the first two hold, each mark of gate 4 35% if we get there. Everything together about 4%.
