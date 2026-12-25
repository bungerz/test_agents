# The plan from here to a whole civilisation

Written on 25 December 2026. Where the work stands from day to day: NEXT.md. What happened: DIARY.md.

**Where we are.** Four worlds of about 6,000 to 10,000 people have villages, fields, herds, iron and copper tools, trade over distance, marks that stand for words, and thousands of groups, some made of groups. None of these was given, but the program did decide a few smaller things that people should decide (BUILT_IN.md, "Given by mistake"). Those come out before the twenty fresh worlds begin. In the last worlds tools stood on up to 16 storeys (a storey is something that can only be made with something from the storey below). But at most about 400 people act as one.

## The main rules come first

They stand above everything in this plan. Where the plan and a main rule disagree, the plan is wrong.

1. People start with almost nothing: they gather food and move when hungry.
2. Nature is rich, bodies have needs, minds notice, remember, learn, invent, teach and copy with mistakes.
3. **People's rules are never given.** Not farming, property, trade, money, cities, armies, tribute, law, states, companies or science, and not small ones either, such as who gets what a dead person leaves.
4. What people build is the starting point for the next generation. There is no ceiling.
5. Groups of any size can act as one, change what they are after, and be made of groups.
6. Aim as high as possible, never fake it. If it stops climbing, add what is missing in nature or minds, **never the outcome itself**.
7. **No outcome is a goal.** Worlds are judged by how high they climb, by any path. A state, a town or a country is one thing that may come. Something that never existed on Earth is worth just as much.
8. Say plainly when nothing happens.

## Rules for every phase

- Before a round, the whole program is read against the main rules. While the round runs, nothing changes in nature or minds. Problems go on a list. After it: a few changes at most, all at once, aimed at what holds back the climb most.
- If something breaks a main rule, the round does not count and starts again without it.
- A phase ends when its question is answered, also if the answer is no. The climb does not end with it: the next round starts from what was learned.
- If the same wall survives three different approaches, the user decides what next.
- Every result says how many worlds were tried and what never happened.

## Phase 1: the village world (running)

**Question:** what do people build by themselves with the nature and the minds they have now?

**It ends when all five are done:**

1. The rules given by mistake are out (done on 25 December), and twenty fresh worlds without them (seeds 1000 to 1019) have reached year 600. Then every step that came has a number: "x of 20".
2. The first four of the twenty (seeds 1000 to 1003, fixed before they run) have reached year 1,500 under the same rules. Or earlier, once three of the four have not climbed on any of the five heights for 500 years, beyond a control world where people copy at random.
3. One link is proven or refuted by four sets of 20 futures. The first question was: did seeing what grows on dug ground make villages of more than 1,000 people possible? It was dropped on 25 December before it ran, because no place in the first eight worlds ever held more than 405 people. **The new question, written down before it runs:** from year 100, 250 years on, did seeing that plants grow better in loosened ground (`BareGrows`) make possible: farming, 5,000 people, and 12 storeys? Each gets its own answer. (Two more, 1,000 people acting as one and a state, were struck out the same day, also before it ran: the reviewer found that both rest on hours nobody works.) Something unrelated: that a bent rod jumps back (`Springs`). My guess beforehand: farming yes, 5,000 people yes, 12 storeys no.
   - On a small computer only for one history: world 1001, the first of the four in which all of them came. The answer then holds for that history only.
   - On a cluster for all four (1000 to 1003): `bash cluster/start.sh proof`. A step counts as shown in general if it is shown in at least three.
4. A second Claude who has not seen the reasoning has tried to prove the results wrong. (Done on 25 December with the first four finished worlds. It succeeded in part: see DIARY.md.)
5. Report and page show the new worlds.

**A second set, if a cluster is at hand:** forty more fresh worlds (seeds 1100 to 1139) to year 1,500, with the same program. Phase 1 does not wait for them. Written down before they run, what they are to tell:

- Are the first twenty a fair picture? A step counts as reliable only if it came by year 600 in at least half of the worlds of both sets.
- Does the climb go on? In how many of the forty is at least one of the five heights greater at some time after year 1,000 than it ever was before?
- What comes so seldom that twenty worlds may not show it?

**At most two days of computing.** After that it ends with what there is. By the measured speed (about a thousandth of a second for each person and year) the four worlds need about 4 hours, the twenty about 4 to 5, the proof about 8 for one history (measured on 25 December: more like twice that for the worlds).

**Before phase 2:** at least 10 of the 20 fresh worlds must have climbed to 10 storeys, by whatever path. Otherwise the next round asks first what is missing.

## Phase 2: beyond the village

**Question:** what stops the climb in worlds of ten thousand people, and does it go on when that is gone?

One wall is already known: at most about 400 people act as one.

**Why.** In two worlds each home lost about a quarter of all its work to thieves and raiders, so there is a reason to stand together. But the program holds back the reason to do so in thousands:

- A band, however strong, can only fall upon a single home. When it wins against a whole village, it still takes from one home.
- Nobody goes further than about 15 km to take something, and nobody comes to help from further than 16 km. On Earth people walk hundreds of km in a month.
- A strong group can threaten a weaker one into an agreement. But if the weaker one says no, nothing follows: nobody can carry out such a threat against a whole group.

None of these limits comes from nature. They are mine, and they break the rule that only nature may refuse an act. So nobody ever faces an enemy larger than a band, and nobody gains by being more than a few dozen homes. Taking the limits away must not become a program for war: no armies, no leaders, no way to share what was taken. Only the "no" goes. What follows may be large groups, ruin, or something else.

**What I build:**

1. Fewer limits: whoever goes out to take can go as far as their food lasts and do to a whole place what they can do to one home. Who goes, who decides and who gets what is for them to settle.
2. New problems from nature that many hands solve better than few: ore that gets harder to reach the deeper it lies, pits that fill with water, river water that has to be lifted to higher fields.
3. **New software: one world on many cores.** The land is cut into regions, each on its own core. At the end of each month they exchange people, goods, news and inventions. The hard part: every region must give the same name to the same invention. The test: the same seed gives the same history on 1 core and on 64.
4. Land for 100,000 people.

**Reached if** in at least 10 of 20 fresh worlds at least two of the five heights (storeys, ways of doing things, layers of groups, people acting as one, energy) climb to twice the best of phase 1 and stay there for 100 years. Which two, and by what path, is up to them. **Proof:** the same futures with the old limits back in. **It ends without success** if three approaches fail.

This is where a big computer first pays: 100,000 people for 1,000 years are about 30 hours on one core, so twenty worlds need about 600 processor hours.

## Phase 3: a million people and more

**Question:** can a large group, whatever it is, be carried on as one body, without inventing anything?

**New software: the zoom.** A group whose people have become predictable runs as one body with a store, people by age, know-how, rules, friends, enemies and a history. It opens up into single people again when something unusual happens: an invention, a revolt, a war, a sickness, strangers arriving. Inventors and founders always stay single persons. A person can belong to several bodies at once.

- How a body acts is learned from thousands of villages that were lived person by person. A graphics card can help here. Nothing is written by hand.
- **The twin test:** the same village grows person by person and as one body. The two may not differ more than two person-by-person runs with different luck differ from each other: in births, food, inventions, quarrels and splits. Without passing, no zoom.
- Bodies are only used for sizes and kinds of group that have already come about among single people. The program knows no "village" or "country", only groups.
- **The danger:** a body that has learned from the past can only repeat it. That would be a ceiling. So it opens up into single people as soon as it meets something unlike what it learned from, and a part of the world, picked at random, is always lived person by person to check.

**Reached if** the twin test passes for small groups, then for large ones, and a world of a million people lives for 1,000 years with new things still being invented as often per head as before. **It ends without success** if three approaches fail the twin test. Then the limit is about a million people, person by person, on a big computer.

## Phase 4: beyond

**Question:** does it go on getting more complex, and does it become something that never existed on Earth?

- More of real nature above steam: lenses, magnets and electricity, acids and salts, medicine. Only what people get near to.
- An ability every head has and mine still lack: trying something only to find out.
- **New software: the reader.** Nobody can read a million lives. It looks for lasting patterns that no known word fits, follows them back to where they began, and tells their story on the page. It begins small in phase 1, since the surprises are the point.

**Reached if** in at least 10 of 20 futures of the best world at least three of the five heights are still rising in the last 500 years, well above a control world where people copy at random. There is no end after that: every such world is the start of the next.

## How sure am I? (guesses, not measurements)

| Phase | Chance to reach its goal | Main risk |
|---|---|---|
| 1 | It ends in any case | Nothing, it only asks |
| 2 | Better than even | Another wall stands right behind this one |
| 3 | About even | Averages lose just what makes history surprising |
| 4 | Unknown. Nobody has done it | Complexity stops rising, as in every artificial world so far |

If a phase fails, what stands until then stays: a world where people with no knowledge of our history build their own, with every step on record.
