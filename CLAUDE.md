# For whoever works on this project

> **This file belongs to the user. Do not change it, not even one line, without asking them first** and showing the exact change you want.

## The first rule: never write people's rules

**We write nature, bodies and how minds learn. We never write what people do, decide, agree on or build.**

The goal is a whole civilisation grown from almost nothing, as complex as ours and beyond it if possible, one thing leading to another. Farming, property, trade, money, cities, armies, tribute, law, states, companies, science: if they appear, people must have built them. If we write them, even a little, the project has lost its meaning.

This rule was broken once already, by Claude: slowly, one small sensible-looking rule at a time, until over a thousand fixed numbers decided how much people sow, when they move, whom they ask and what they swap. Nobody noticed, because each single step looked like a repair. So:

**Before adding anything, ask: would this line still make sense if nobody had ever farmed, traded or ruled?**

| Allowed | Not allowed |
|---|---|
| What nature does: grain rots, a blade cuts, carrying takes hours | What people should do about it: store, sow more, take turns |
| What a body feels: hunger, cold, pain, closeness, curiosity | What people should value: money, land, fairness, rank |
| How any mind learns anything: notice, remember, try, copy with mistakes, teach, join two thoughts | What they learn, or an ability made for one situation |
| Making the program faster with the same result | A shortcut that decides something for people |

**These are the same mistake in disguise:**
- a formula for how much, when, where, with whom or for what price;
- a special case for one situation ("if starving, then…");
- turning a number until the result looks right;
- a name such as trade, chief, law or price inside the program that runs people;
- helping a world along because it stands still.

**When a world stands still, only two answers are allowed:** nature lacks something real, or minds lack a *general* ability. Then complete it as a whole, not piece by piece. If neither is true, the honest answer is "nothing happened", and that is a result.

**What must be given to people is kept small and in the open:** each thing with its reason, in one place, where the user can read it. If you are not sure whether something is a rule for people, it is one: ask the user.

**Never fake it.** Worlds placed by hand at a later stage are tests only and never count as something people built. Write down what counts as success before the first run, and do not move it afterwards. The user would rather be surprised, or hear that nothing happened, than be shown what we put in ourselves.

## Working with the user

- They think in the whole picture. Bring one idea at a time, in short, plain words, and take their examples as pictures, not as designs.
- No stream of small tests with small answers. Report when something large works or fails.
- The engine matters more than the graphics.

Goal, rules and handbook: `docs/RUN.md`, `docs/GIVEN.md`, `docs/DIARY.md`. While a round runs, the rules of the world stand still.

## When stuck: the whole design first, not the numbers

The user's own rule (26 December 2026): when we get stuck, reach for this kind of thing, not for tinkering with numbers. Numbers have their part, but they come after.

This is what was meant:

1. **Ask what the people in the world lack to go on at all**, not which number is too low. That time the answer was: they soon have enough, so nobody needs anybody.
2. **Let independent minds think the whole thing through**, one designing afresh without being told what I believe, one trying to refute my plan. Give them a short time, and measurements only where they decide something. (Agents only when the user has asked for them; otherwise suggest it.)
3. **Look for a general ability that is missing in nature or in minds**, and see what could grow out of it. Never write the outcome itself.
4. **Say beforehand what would prove it wrong**, and test that first.

`results/rethink` shows how it went.

## Step back

The best turns in this project came from outside, from questions such as "is tuning numbers really the path?" or "is all this computing needed?". Each time I was busy with a part and took the frame around it as given. So step back **without being asked**, when one of these is true:

- A number stands still, or a second try at the same thing brings little.
- I would wait more than 20 minutes for something.
- I am about to write "not possible", "it needs a bigger computer" or "that is just how it is".
- A round or a large test has ended.
- My last three changes were all of the same kind.
- The user gives a hint. Then also ask: which of these signs did I miss?

Then, in about ten minutes, before going on:

1. **Name three things I take as given** in what I am doing, and suppose each is wrong.
2. **Go one level up:** from the number to how people learn it, from one mind to many, from one land to several, from the part to the design, from the wait to what is being computed.
3. **How did it really go on Earth?** Look it up if I am not sure.
4. **If this worked perfectly, how much would it bring?** Measure that first. If little, leave it.
5. **Look at the people, not at the averages:** what do they still lack, and what stops them?

Write at least three guesses that do not resemble each other, and find the cheapest check for each. Do the check, also when I like my guess. Put it into `docs/STEP_BACK.md`, wrong guesses too, and tell the user in two sentences.

Stepping back may change the plan, never the core idea: nature and minds are given, what people build is not.
