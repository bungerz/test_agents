# Short, middle and long term

29 December 2026. The user: *"The design of this thinking by year seems wrong"*, *"there should be short term mid term and long term thinking"*, and *"I just want the project to advance"*.

## What was measured before building

A coin decides now and then whether somebody goes where they feel like going (`results/whole/README.md`, "The clock was mine"). Then one looks at how life went on for eight months.

- **Going away when well fed does harm in the long term**, going away when hungry doesn't. In the first month both look good (`results/whole/clock/a-month-by-hunger.txt`).
- **By waiting and comparing** one needs about 14,000 comparisons to see that harm.
- **Put together out of short pieces** about 450, already one moment after leaving. The size comes out the same (-0.028 and -0.027). `pieces.txt`
- **One head needs little for it:** 800 short stories were enough to see the harm in 12 of 12 tries, tested on other lives than those learned from. `few.txt`

## The design

Seven minds failed because they judged deeds by one span that I had chosen. This one has no such span.

1. **How things stand.** Everybody senses how they are and what is around them: hunger, tiredness, being alone, how rich it is here, how many people, how long I've been here, what lies here.
2. **How life goes on from there.** From stories ("so it stood, and so it stood and had felt a while later") everybody learns how life usually goes on. The next moment first. Two moments are one moment and what follows from there. Four are two and two. So up to almost three years, each span built out of the shorter one. **Nobody ever has to wait three years to learn something about three years.**
3. **What a deed does to how things stand** shows at once. That is all one has to learn about a deed.
4. **A deed draws** by what one feels now (inborn, as before) plus how much better or worse life goes on from where it leads.
5. **Each span counts as far as it has come true.** Whoever keeps being wrong about the long term gives it little weight. Whoever knows nothing yet follows their feelings.
6. **Stories pass on.** Those who are together hear what the others have lived, also what those had been told. So knowledge can live longer than people. How somebody died is a story too.

**Openly given:** the list of what one senses; that one hears stories when together; that one tries something else now and then when nothing hurts; how many looks something new needs before it counts (inborn, so it can change over generations). **Not given:** which span counts, what is good, what to do.

**Is it new?** Learning how things go on from one's own foresight is old in machine learning (Sutton), so is building long spans from short ones. What I haven't seen, and didn't search for: people who each weigh every span by how often their own foresight came true, over inborn feelings, and who pass the pieces on as stories.

## Marks, fixed before the program exists

Countries 1701 to 1720 (unused until now), 150 people, 45 by 45 km, 150 years, once, frozen. Four lives each: **everything**; **feelings only**; **short** (nobody foresees further than a month); **alone** (nobody hears stories).

| Mark | Pass |
|---|---|
| **A. Learning helps at last** | with everything, people starve less often than with feelings only, and at least as many people live at the end, both in 15 of 20 |
| **B. The long term is worth something** | with everything, people starve less often than with short, in 15 of 20 |
| **C. Stories are worth something** | with everything, people starve less often than alone, in 15 of 20 |

If A is missed, it is dead. If A holds, speaking comes next: asking others for something, and with that, groups that decide.

**My guesses:** A 55%, B 60%, C 50%.

---

# In practice (countries 1 to 3 only, no test)

**Three things changed between the design and a head that works.** None of them turns a number; each is a place where the first head broke its own principle, "what one is unsure of counts little".

1. **How things stand is only what lasts.** The first head counted the weariness of today as part of how things stand. So every deed that took hours seemed to spoil life for years. (Starved in the first year, country 1: 16 in 100 years lived with it, 0.7 without.)
2. **A head averages, it doesn't draw lines.** The first head laid the straightest line through everything seen and went on along it into situations nobody had been in. Two single lives show it: one starved with food in the hand, sure that eating makes life worse; one did nothing, sure that gathering harms. The new head remembers a thousand stories and asks of a new situation: which of them are like this one? What it says is their middle, and as far as there are few of them, what the next larger group says. So it never says more than what has happened. (Starved in the years 3 and 4: 61 → 9 and 23 → 3 in 100 years lived.)
3. **Knowing is told from luck, and nothing counts twice.** A story one knows already says nothing new; whether one foresees well is measured only on what was new; and foresight that luck could explain counts as none. Before that, pure chance passed for foresight of 0.7.

The small calculation is a test in the program now: a deed that is good for a moment and wears one out for long. Whoever sees one moment ahead finds it good or can't tell, whoever sees all spans finds it bad, in 8 of 8 tries (−0.9 to −2.2, truth about −2.7).

## It learns, but it doesn't help: the design doesn't hold in practice

With those three changes the head sees up to four months ahead and what it foresees comes true. Still:

| Country, year 12 | feelings only | everything | nobody hears stories |
|---|---:|---:|---:|
| 1 | 171 people | 126 | 145 |
| 2 | 219 people | 160 | 187 |

Two more faults of the program were repaired on the way: what those close to one feel was part of what draws, but not of what one learned from (so a life beside a hungry child looked like a good life); and stories began at the quiet end of a moment, when only people in trouble are hungry and still hold food, while deeds are judged in the middle of it. Both helped (country 1: 52 → 126, country 2: 59 → 160), neither enough. That is four repairs because people die out, one more than my own rule allows, so I stopped there.

**What kind of failure is it?** In six countries only every second person went by what they learned (year 9):

| | learners | the others beside them |
|---|---:|---:|
| how bad their own life was | 3.67 | 3.57 |
| small children starved in 100 years lived | 14.0 | 9.2 |

So it isn't "good for me, bad for all". What people learn isn't even good for themselves.

**Why: they take a sign for a cause.** Whoever is hungry mostly lives in a poor place in a poor year. So lives that begin hungry go on badly, and the head holds the hunger for the reason, and eating at once for far more important than it is. Giving them a sense of how it has been lately, for a month and a year, didn't change it (4.0 against 3.9) and made the head's far sight weaker, so it was taken out again. The proof on paper had only looked at one deed, going away, where this trap is small. That was the hole in my proof.

**By the marks above this design would be missed, so the test on countries 1701 to 1720 isn't run and they stay unused.**

## Is there anything to learn at all?

Measured with one common book: everything everybody lives in eight countries goes into it, over six rounds of ten years, and causes are told from signs by letting luck decide a little which deed is done (`terms/examples/book.rs`, `book.txt`). Then six countries the book had never seen, year 10, one luck each:

| | feelings only | with the book |
|---|---:|---:|
| how bad life is for grown people | 4.5 | 2.7 |
| small children starved in 100 years lived | 15 | 27 |
| people | 1,329 | 1,215 |
| food from fields, thousand kcal for each person and year (of about 700) | 0.05 | 0.16 |

So single deeds, judged with the experience of hundreds of lives, bring grown people a more comfortable life, at the expense of the small ones: they give less and walk off more often. (One book and one way of learning it; a better one might find more.) Nothing new gets done.

While this ran, the user asked: *"But do they do things?"* No. In a year somebody gathers, gives something away about thirty times, takes something ten to forty times, strikes a few times and moves twenty to thirty times. Nobody sows. People who only feel never make an edge or a container; people who learn do about once in fifty to a hundred years lived.

**So this design is closed.** Not only because it misses, but because even its perfect version wouldn't lead anywhere. What comes next stands in `results/sake/README.md`.
