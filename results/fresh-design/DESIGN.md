# A world made of days

A design on paper, 27 December 2026. Nothing here has been built or tested. It was made from the brief (`docs/PROMPT.md`), the project rules and the measured facts I was given. I have not read the code or the earlier results. Numbers marked *assumed* are mine.

## 1. The idea

**A mind holds no values and no rules, only days: days it lived, saw, was told, or imagined.** To judge whether something is worth doing, a person takes the last year they really lived, puts the one change into it, lives it again in their head, and feels the difference. Everything between people is made of the same stuff: telling someone a day that has *not* happened yet is a plan, a promise, an offer, a threat or a custom, depending only on what is in it.

So this is both things you asked for. The architecture is one kind of record and five things that can be done with it: *live, keep, relive, change, tell*. The better judgement is the reliving.

### One person, one day

The numbers are invented for the picture.

Ona lives by a river, and last winter was thin. Today her day went worse than she expected, so tonight she thinks.

1. **She recalls her year.** Twenty-four of her own days come back, spread over the seasons. Each stands for about two weeks like it.
2. **She feels where it pinched.** On eleven of those days she cut reeds, and the cutting took most of the light. In her head, a slightly keener edge would have made all eleven days easier. That is her wish: not "I want a knife", but "something like this stone, only keener". Nobody told her that. It falls out of her own year.
3. **The wish travels backwards.** She remembers a day when she struck a grey stone and a sharp flake came off. The wish for a keen edge becomes a wish for grey stone, and a smaller wish for a heavier striking stone.
4. **She lives the year again with the flake in it.** The weather and the luck stay as they were on each of those days. Only the cutting changes. It saves her many hours. Making it costs one afternoon. It wins.
5. **Another change needs two people.** With someone at the other end of a net, four of her autumn days would have fed her far into winter. By the fire she tells her brother that day, as if it had been: you hold this side, we share the fish like this.
6. **He lives his own year again with that day in it.** He would rather have the bigger half, because he is carrying the net. He tells the day back with that change. She checks it against her year. It is still far better than none. She says it back unchanged. Now both hold the same day.
7. **In the morning they try.** The net tears. What really happened is kept beside what was told. Next time, both imagine better, and each knows a little more about whether the other comes when he said he would.

Nowhere in this is there a line of code about knives, sharing, or keeping one's word.

## 2. What is taken for granted elsewhere, and thrown away here

| Usual assumption | Here |
|---|---|
| A mind holds values or a trained network that says how good each deed is | A mind holds days. Worth is worked out fresh, by reliving |
| People learn from how much a deed brought | They learn from what physically happened, then compare *the same days* with and without the change |
| People choose from a list of deeds, so a richer world makes choosing harder | They change a day they already know. The number of things weighed stays about 20, however rich the world is |
| Everyone thinks at every step | People think when something surprised them, when they heard something, or when the season turns |
| Memory, message, plan, agreement, custom and writing are different parts of the program | They are one record |
| A group is an object with members and a leader | A group is a set of heads that hold the same days. Only the observer counts it |
| The code of the minds knows what things are | The mind's code is blind: it sees unnamed numbers, and a test proves it |

## 3. The architecture

### 3.1 The data

```
Act  { verb, hours, hand, on, other : Slot, x[64], y[26] }
         # x = how things stood, y = what came of it
Slot { id or none, likeness }          # "this stone", or "something like this stone"
Day  { id, acts[up to 8], season, place, body_on_waking, felt[11], repeats,
       how : LIVED | SEEN | TOLD | IMAGINED,
       instead_of : Day?,              # "on days like that one, live this one"
       changed_from : Day?, teller : Person? }
Person { body, feel_weights[11], eye[24 x 64],
         days : up to 400 Day ids with how often each was used,
         holding : up to 8 short rows of imagined days,  now : Day }
```

- **There are six verbs, all of the body:** go, take or put, work one thing on another, eat or wear, rest, tell. Putting something into another's hands is "put". Striking someone is "work a thing on a person". Nature decides what comes of each.
- **`x` holds 64 numbers:** verb 6, thing in hand 12, thing worked on 12, place 6, season 2, own body 6, hours 1, how many hands 1 (for a told day: how many already hold it), amounts 2, likeness of the other person 8, likeness of who told it 8. A likeness of a person includes a private mark set at the first meeting, so that people can be told apart.
- **`y` holds 26 numbers:** amount got, hours it took, wear, the 12 properties of what came out, hurt, tiredness, whether the other took part, what they gave or took, how fast it spoils, and the six feelings that are not of the body (section 4).
- **Amounts and properties are held as logarithms,** because real senses work roughly that way. It also means that laws of the kind "twice as sharp, a third faster" become straight lines, which can be learned from few examples.
- **A finished day never changes.** People hold pointers to days. If I hear the same day from three people, it still counts once. A day retold with mistakes is a new day that points to its parent. A day nobody holds, and no thing carries, is deleted. That is how knowledge dies.

This is close to what programmers know as event sourcing plus Git: a log of things that never change, with branches and parents.

### 3.2 The main loop

```
each stretch of 10 days:
  NATURE.weather_growth_rot()
  in parallel, each p:  if p.surprised or p.heard or season_turned:  p.now = think(p)
  evening(people near each other)                   # telling, 3 rounds
  lived = NATURE.live(every p.now)                  # the only place where anything really happens
  in parallel, each p:  keep(p, lived[p], what p saw of others)
```

A chosen day is repeated until it surprises. *Surprised* means that something came out further from what p imagined than p's own doubt allowed. After a bad surprise, p goes back to the usual day for the rest of the stretch and then thinks again. A bad idea therefore costs a day, not a month. Trying a new combination costs as long as it takes, perhaps an hour at the end of a normal day.

### 3.3 What learns, from what, and when

**The days do most of the learning.** There is no training step for knowledge: one lived day can be used the next morning. To imagine an act, a person looks up similar remembered acts and draws a line through them:

```
fn answer(p, x):                                    # what would come of this, going by my days?
  z = p.eye · x                                     # 64 numbers seen as 24
  N = the 48 remembered acts nearest to z, weighted by nearness
  B = ridge_regression(N)                           # the slopes: what changes when x changes a little
  y = mean(N.y) + B · (z − mean(N.z))
  doubt = spread left over in N, larger the further z lies from N
  return y, doubt, B
```

Ridge regression is ordinary line fitting that stays calm when examples are few. Its one setting is chosen by each person, by how well they predict days they already know.

**The eye learns slowly.** It is a small table that decides what counts as similar. Once a season it moves one step towards predicting the person's own days from their other days. Every child starts with the same untrained eye, so no knowledge leaks through birth.

Two signals, kept apart: *what happened* teaches how the world is; *what was felt* decides what matters. Nobody is ever taught by a score.

### 3.4 How judgement arises

```
fn relive(p, year, change):
  body = year[0].body_on_waking;  at_hand = what p had then;  life = 0
  for d in year, in order of season:                # 24 days, each standing for d.repeats days
    d2 = d with the change put in where it fits     # a thing goes into the slot where it helps most;
                                                    # a day replaces the days like its `instead_of`
    for a in d2.acts:
      if nothing that flows into a has changed:  y = a.y                      # as it really was
      elif a was lived:  y = a.y + answer(p, changed x) − answer(p, a.x)      # keep that day's luck
      else:              y = answer(p, x), one draw from within the doubt
      pass what a made on to later acts and to at_hand
    hours won go to rest; hours missing come off the end of the day
    body, felt = BODY(body, d2, d.repeats)          # hunger, cold and so on; the other feelings come from y
    life += p.feel_weights · felt
  return life

fn worth(p, row, year):                             # a row is one to four days
  now   = Σ over days in row: how that day would feel − how my usual day would feel
  after = relive(p, year, with everything the row leaves behind) − relive(p, year, nothing changed)
  return now + after × years_left                   # the chance, year by year, that I and the thing
                                                    # are both still here, read from my own days
```

**Why this should work so much better than trial and error.** Suppose one gathering trip varies by 50 % from luck (*assumed*). To see from yields alone that a tool brings 30 % more takes about 57 trips with it and 57 without: ten years at twelve deeds a year. For 10 % more it takes 784 trips, or 65 years. Hardly anyone could notice the first, and nobody the second. Reliving compares the *same* days, so their luck cancels, and all that must be learned is what the blade does to the reed. That can be seen directly. With 10 % scatter it takes two or three tries.

There is no patience setting. Later counts as much as now, times the chance of being there.

### 3.5 How long chains become possible

```
fn think(p):
  year = 24 lived days spread over my last round of seasons
         (a child uses the days of whoever it lives with)
  wish = backward(relive(p, year, nothing changed))
         # one backward pass: how much better the year would have felt for a small change
         # in any number of any act: a thing's properties, hours, hands
  up to 6 times:                                    # the chain rule, through remembered makings
    for the 8 strongest wishes, and the 8 remembered acts whose product comes nearest:
      wish for its ingredients, tools and hands += B(that act)ᵀ · wish − cost of its hours
  rows = [go on as now]
       + p.holding + days heard since last time
       + strong wishes answered by something I have or know of, or someone near me
       + strong wishes answered by [fetch, make, then have]
       + one day of someone else, just as I saw it
  score each row with worth(); live the best one
```

A **wish** is the gradient of one's own remembered year, that is, the direction in which it would have got better. One backward pass, the same trick that trains neural networks, gives all wishes at once for about three times the cost of one reliving.

- **Chains follow from this.** A wish for a blade becomes a wish for a stone, then for a hammer. Something with no use of its own gets worth because of what it leads to.
- **Tools for tools come free.** Once making is part of the remembered year, whatever makes making easier is worth something.
- **A new invention** is a remembered act with one slot filled by whatever best answers the wish. Mistakes in retelling and plain accidents add the rest.
- **Wishes only suggest, reliving decides, living corrects.** If a wish points the wrong way, one of 20 suggestions is wasted. No false belief is formed.
- **Doubt is handled by drawing.** Each reliving draws one possible outcome from what the memories leave open. So uncertain things are tried sometimes, with no "curiosity setting".

### 3.6 How people come to do something together

```
fn evening(near):                                   # 3 rounds
  each p may tell one day to those near:
     the best imagined row that has one of them in it, or else
     the day that comes to mind most strongly with them there
  each hearer h keeps a copy, each number blurred by h's own doubt at that point
     if h is in it:  h scores it like any row, also with up to 2 changes along h's own wishes
                     and says back the best version if it beats what h holds; else says nothing
  a day said back unchanged is held by both, and all who were there saw that
```

Today two people would have to pick the same joint deed at the same moment by chance: one in 400 if each weighs 20 things. Telling an unlived day and saying it back removes that barrier. Nothing binds anyone. Next morning each may think again. But "he said he would, and did not come" is now a lived day beside a told one, and the next imagining of a day with him takes it into account.

**The blur matters.** You understand precisely only what you nearly know. A child must be shown; an expert can be told. If trades, apprentices or schools ever appear, this will be one of the reasons, and nobody wrote them.

### 3.7 How deciding for a group could arise

Nothing in the program knows what a leader or a vote is. Three plain facts are enough to make different ways of deciding *possible*:

1. **Who told a day, and how many already hold it, are part of what a mind sees.** If days told by one woman went well, the memory shows it, and her next day scores higher. If days held by many went well, or if joint days fail when too few come, numbers weigh more. One voice, a few old ones, whoever knows the matter, or simply the most heads: all are different slopes in people's memories, and different peoples can end up with different ones.
2. **An imagined day can say what happens to whoever does something.** The hearer relives their own year with that in it. It works, or it does not.
3. **A slot holds a likeness, not only a name.** When the person who filled a place in a shared day dies, the day still has the place, and it is offered to whoever is most like it. An office would be exactly this: a place in a shared day that outlives the one who filled it.

Whether any of this happens, and whether it makes groups wiser or more foolish, is the question to watch. The design gives no push in either direction, except perhaps through pride (question 2).

### 3.8 How knowledge outlives its owner

- **By telling and by showing.** Closeness and fear keep children near those who raise them. They see their days, and hold them.
- **By things.** A made thing outlasts its maker and shows its properties. A wish can land on it.
- **By signs, in a second stage.** One general ability: *something can stand for a day, for those who share how.* A sound does this between two people. A scratch on something lasting does it for anyone who has learned that kind of scratch. People's own words and, perhaps, writing would both come from it. A shared sign makes telling quicker and takes away the blur. I would leave it out of the first build.

### 3.9 Groups acting as one, and groups made of groups

If many people regularly take up the days one person tells, that person's "yes" moves all of them. From outside, others learn this like any other fact: when she says it back, twelve come. Her word can then stand in a day told by someone from another valley, who also moves many. This nests without limit and without any group object. A separate observer program reads the store of days and reports: whose days are taken up, by how many, for how long, and whether it survives a death.

### 3.10 The new way of programming it: blind code

The program has three parts that cannot see into each other. The compiler enforces it.

- **Nature** knows what grain and stone are.
- **Body** knows what hunger is.
- **Mind** gets only unnamed numbers. It cannot contain a rule about food, because it cannot know which number is food.

Two things follow, and both answer the brief directly:

- **The scramble test.** Shuffle the order of the properties and the numbers of all kinds of things, take 10,000 stored decisions, and decide again. Every choice must be the same. If someone slips in a special case for one thing, this test fails the same day. The rule that was once broken slowly, with nobody noticing, gets an alarm. It cannot catch a *general* rule that is unwise, so the list in section 4 still needs a reader.
- **Ancestry.** Every day knows its parents. For any custom we can print the line back to the first lived days: who first imagined it, who changed it, who carried it on. This is the proof the brief asks for, that a thing "really came from what was there before".

### 3.11 Many people

Cost grows in a straight line with the number of people who are *thinking*, not with days passed. A quiet year costs little, an upheaval costs much. Days held by many are stored once. That carries a few hundred people on this computer and some ten thousand on one graphics card (section 6). Beyond that I have no proven answer. People with nearly the same days could share one reliving, but that must first be shown not to change results.

## 4. Everything given to people

| Given | Reason | Why it is not an outcome |
|---|---|---|
| Hunger, cold, pain, tiredness, sickness, age, birth, death | A body | They only feel; what to do is open |
| Closeness: grows with days and talk shared, fades apart; part of what I see close ones feel, I feel too; starts high at birth | Caring, being near | Says nothing of whom to feed or obey |
| Fear: part of the pain in an imagined day is felt already | Lets the future hurt now | Same for a cliff and an enemy |
| Curiosity: pleasure when a doubt shrinks | Learning for its own sake | Blind to the subject |
| Anger, minding being treated badly: displeasure when another's act made my day worse than what they told me, or than I expected of them | In the brief | Only the feeling. On purpose *not* "less than others got": that would write fairness. **Question 1** |
| Pride: pleasure when someone takes up or retells a day of mine | In the brief | May feed a wish to lead. **Question 2** |
| How strongly each feeling counts: drawn at birth over a wide range, mixed from both parents | People differ | No right mix is set; those who live pass theirs on |
| Remembering days, up to a limit; the least used is forgotten | Memory | Holds for any day |
| Imagining: changing a remembered day; using one's own body to feel it | Thinking ahead | Any change to any day |
| Wishes: sensing where a year pinched | Wanting | Points at properties, never at named things |
| Telling a day, lived or not; hearing it with blur; changing it and saying it back | Speech | No binding, no reward for agreeing. **Question 3** |
| Evening talk: what comes out is the day felt most strongly that the other does not seem to know; talking brings people closer | People do this almost always ([20]) | Decides *that* people talk, not what about. **Part of question 3** |
| Seeing who tells, and how many hold a day | Eyes and ears | Whether it matters is learned |
| Six verbs | Hands, legs, mouth | None is special to food, trade or war |
| Later: something can stand for a day | Words, marks | **Question 4** |
| May people tell an unlived day as if lived? | Lying is human | Left out until you decide. **Question 5** |

**Sizes, not settings.** 10-day stretches, 24 days in a year relived, 48 neighbours, 400 days remembered, 20 rows, 6 links, 3 rounds. These are set by what the computer can carry. The rule for them: halve or double any one, and the main findings must stay the same. If one of them decides a result, that result does not count.

**What nature must bring.** The design cannot replace this. There must be things worth doing that one person can't do alone, things that last, places that differ, hard seasons, work that tires, and makings that help other makings. If nature lets everybody have enough, reliving will honestly report that no change is worth much, and the world will stand still.

Birth, growing up, ageing and death stay as nature already has them.

**The start.** Nobody is given a day. The first people handle things at random through one mild season, like infants, and those are the first days.

## 5. Against the measured facts

These explanations are my reading of the facts, not something I checked.

1. **Stuck at 1.3 times, though 3 to 7 is possible.** As I understand it, the outside calculation asks: how much better would all later gathering go with this thing? Reliving asks the same question from inside. If people knew nature perfectly, the two should agree, apart from costs, wear and what is known to exist.
2. **Perfect foreknowledge of each deed did not help.** Then not knowing was not the bottleneck. A deed's immediate result says nothing about what it makes possible. This design makes a sharp prediction: *with* reliving, the same foreknowledge should suddenly help a lot. That is the first test.
3. **Parents matter, whom one watches does not.** Fits. A day is worth what it says about nature, not who lived it, and a year's yield is mostly luck, so success is a poor guide to whom to copy. I expect this fact to stay for skills. It may change for joint days, where who is there matters.
4. **Hardly anything is done together.** If the barrier is meeting by chance (section 3.6), told days remove it. **It might not help** if, after sharing, joint work really is no better than working alone. Then nature is missing something, not minds.
5. **More kinds of choices made life worse.** Here whole days are changed, and they already contain rest, walking and work that fit together. The number weighed stays about 20. **It might still hurt** if tiredness is learned badly at first.
6. **The raised network became a specialist.** Nothing here is raised beforehand. If the simple lookup proves too weak, a small attention network could take its place, raised on *scrambled* numbers so that no fact about any world can settle in it. That has worked elsewhere ([1]), but your measurement is a warning, so it comes second.
7. **Few deeds, little experience.** Twelve deeds a year give 360 in thirty years. Days of five acts, 36 stretches a year, give about 5,400 acts lived, many of them repeats, plus those seen and told.

**Where it may not do better.** Things that do nothing until two or three parts are all in place give no wish at all; only luck, curiosity or a told day gets there. Reliving also assumes that next year resembles last year, so people will be slow when the world changes fast.

## 6. Cost

Per person who thinks, per stretch (one lookup is 0.25 million steps of arithmetic, one changed act 0.004 million):

| Part | Million steps |
|---|---|
| Refresh 10 lookups | 2.5 |
| Backward pass over 120 acts, then 6 links through makings | 2.7 |
| Match wishes to 500 known things | 0.1 |
| Relive 20 rows | 7.2 |
| Hear and answer 12 told days | 4.3 |
| Eye, spread over a season | 1.3 |
| **Sum** | **18** |

- 300 people × 36 stretches × 500 years = 5.4 million thinkings × 18 million = about 10¹⁴ steps.
- Four cores do about 60 billion useful steps a second together (*assumed*, about 15 % of what such cores can do at best). That is **27 minutes** if everybody always thinks, and **9 minutes** if about a third do (*assumed*). With nature and memory traffic I would plan for 15 to 30 minutes. Twenty worlds take a night.
- Memory: at most 300 × 400 days × 1 KB = 115 MB, plus 55 MB for days as each person sees them. No problem.
- One consumer graphics card at 2 trillion useful steps a second (*assumed*): 10,000 people over 500 years in roughly 10 to 30 minutes, if they fit its memory. At 0.6 MB each they need about 6 GB.

## 7. What is new and what isn't

**Not new, and I say so plainly:**

- **Predicting by looking up similar cases and fitting a line** is from the 1990s ([2], [3]). I chose it because it learns from single examples. It is one replaceable part.
- **Changing real past experience instead of inventing new experience** is known in machine learning ([4]). A preprint from August 2026 makes the same argument about shared luck cancelling when one learns only what an action *changes* ([5]).
- **Judging by "what if I had done that instead"** is regret matching ([6]). There is a proof that crowds who do this settle into stable arrangements ([6]). It does *not* say good ones, and it covers fixed games with known payoffs. Plain regret also ignores that others would have reacted ([7]), which is why here others' acts are imagined anew. So the proof encourages, but does not cover this design.
- **Following gradients through a learned model to design tools** works ([8]). So does working backwards from a goal through recipes ([9]).
- **Agents sharing imagined plans** do coordinate better ([10]). Psychology has argued that unwritten rules are bargains people simulate in their heads and that these layer into institutions ([11]), that remembered events carry obligations ([12]), and that people decide from single remembered episodes ([13]).

**New, as far as I could find:**

- One unchanging record that is memory, teaching, plan, promise, threat, custom and office, with nothing else between people.
- Wanting as the gradient of one's own remembered year, passed backwards through remembered makings and answered by other *people*.
- A society of learning agents where every tie is a day that has not happened yet.
- Blind code with a scramble test, and a family tree for everything that appears.

**The nearest neighbours.** Societies of language-model agents, such as Project Sid ([14]) and SwarmWorld ([15]), show rules, roles and technologies, but those models have read all of human history, so they can't answer your question. JaxLife ([16]) evolves networks instead of letting people learn within a life. The closest in spirit is a 2026 preprint in which farming appears among learning agents; its authors name *valuing delayed rewards* as one of four key ingredients ([17]). That supports the diagnosis here. I made about twenty searches, so "as far as I could find" means only that.

**A known warning.** Gradients mislead where outcomes jump or are chaotic ([18], [19]). That is why wishes only suggest.

## 8. How it could fail

Marks are set now and do not move. "Times" means gathering compared with bare hands. All tests use worlds never used before.

| # | Objection | Cheapest test | Pass | Fail means |
|---|---|---|---|---|
| **1** | **Judgement is not the bottleneck at all** | **Under a day.** Existing world, unchanged. Let imagination use nature's true laws, swap only the judging for reliving. No learning, no wishes, no telling of unlived days. Suggestions: 20 makings drawn at random from things that person knows. 20 worlds, 100 years, measured over the last ten, beside the old judging on the same worlds | Median at least **2.2 times**, and above 1.8 in at least 15 of 20 | Below 1.7: **the idea is dead.** Between: one search for mistakes in the program, one repeat on 20 other worlds. Below 2.2 again: dead too |
| 2 | It works only with perfect knowledge | Replace true laws by `answer()`. 2 to 3 days | At least 70 % of the gain above 1.3 is kept, and at least 1.8 times | The lookup is too weak. Try the scrambled network once, then stop |
| 3 | Wishes are a pretty story; random suggestions do as well | Same number of rows, half the worlds with random suggestions | 2 times is reached with at most half the deeds | Drop wishes, keep reliving |
| 4 | People still do nothing together | Nature has work that needs 2 to 4 hands. Same luck, with and without telling unlived days | In 15 of 20 worlds at least 10 % of working hours need several people, and 5 times more than without | The social half is dead |
| 5 | More choices still make life worse | Add tiredness and free lengths | No more than 5 % worse than without | Whole-day thinking is no cure |
| 6 | Arrangements die with those who made them | 40 worlds, 300 years | In at least 10 of 40, some joint day that began as a told, unlived one is still being lived by 20 or more people after all its first holders are dead, with a place in it refilled at least twice. With telling of unlived days switched off, joint days of any origin last like this in at most a quarter as many worlds | "Nothing happened", and we say so |
| 7 | We smuggled something in | Scramble test on 10,000 decisions | 99.9 % the same (the rest is rounding) | Find it and remove it |
| 8 | The sizes decide the result | Halve and double each | Tests 1 to 4 still pass | That result doesn't count |

**Other weak points, honestly:**

- **Herds.** If everyone relives a similar year, all may run to the same place. Staggered thinking softens it; it may still swing.
- **Believing one's own dreams.** The best of 20 imagined rows is often the most *over*-imagined. Trying is cheap and corrects it, but people will chase many false hopes.
- **Telling is a strong gift.** Changing a day and saying it back is close to bargaining. I believe it is general speech and passes the first-rule question. You should judge that, not I.
- **It may end at villages.** I see how arrangements *can* nest. I have no argument that they *will*.

**If test 1 passes,** I would not polish the judging. The brief is right that this is the trap. I would put the whole rough thing together at once, with 60 people in one valley, and only then sharpen parts.

## 9. The two ideas I rejected

**Life run backwards.** Write the whole world so that it can be differentiated, live a year forwards, then compute exactly how much every deed of every person contributed to every later feeling. It is cheap (about three runs) and gives perfect hindsight. I rejected it as the way people learn: it hands them truths nobody could see, such as who stole at night, and it says nothing about things never yet done. It would still make a good measuring tool for the observer.

**Ideas as the living beings, people as their soil.** Simulate practices instead of minds: each practice collects the experience of all who use it, spreads, changes and dies. Cost then follows the number of ideas, not of heads. I rejected it because pooled experience is telepathy, and without pooling it needs people to copy the successful. Your facts say that whom people copy makes no difference. Five hundred years are only about twenty generations, which is too few for blind selection. What I kept from it: a day held by many is stored once.

I also set aside language models as minds. They already know farming, kings and money, so whatever appeared would be remembered, not grown.

## 10. My honest estimate

| Step | Chance, if the step before worked | Chance overall |
|---|---|---|
| Test 1 passes: reliving with true laws reaches 2.2 times | 70 % | 70 % |
| Test 2 passes: it still works when people must learn nature themselves | 55 % | 39 % |
| Test 4 passes: people regularly do together what one can't do alone | 45 % | 17 % |
| Test 6 passes: arrangements that outlive those who made them | 30 % | 5 % |
| It goes on climbing towards something like a civilisation | perhaps 1 in 4 | about 1 % |

These are judgements, not calculations. The first row costs one day to find out. The blind code with its scramble test, and the family tree of days, are worth having even if everything else fails.

## 11. Questions for the owner

1. **Being treated badly:** is "worse than what you told me, or than I expected of you" the right feeling? I left out "less than others got".
2. **Pride:** pleasure when others take up my days. Or rather pleasure when something of mine turned out better than I imagined?
3. **Telling:** may a mind tell a day that has not happened, and may the hearer change it and say it back? And may people talk in the evening by nature, telling what is strongest on their mind? Everything social here rests on this. I recommend yes to both.
4. **Signs:** may something stand for a day, for those who share how? I recommend yes, but later.
5. **Lying:** may people tell an unlived day as if it were lived? I recommend yes, once the rest runs. Without it, trust means little.

## Sources

All were read as abstracts, excerpts or search summaries. I read none of them in full.

1. [General-Purpose In-Context Learning by Meta-Learning Transformers](https://consensus.app/papers/details/w:84c974ca-788d-4792-8c2c-65e734eba9d6/?utm_source=claude_desktop) (Kirsch and others, 2022, preprint, arXiv 2212.04458)
2. [Memory-based robot learning](https://consensus.app/papers/details/w:4e49adaa-5e8e-4397-97db-d2ef998bba46/?utm_source=claude_desktop) (Schaal and Atkeson, 1994)
3. [Locally Weighted Learning](https://consensus.app/papers/details/w:2476c9c1-52ae-494d-a85a-b6f0ad5efb31/?utm_source=claude_desktop) (Atkeson, Moore and Schaal, 1997)
4. [Woulda, Coulda, Shoulda: Counterfactually-Guided Policy Search](https://consensus.app/papers/details/w:d4d79a9d-2710-4065-8fd8-aff443703eec/?utm_source=claude_desktop) (Buesing and others, 2018, preprint, arXiv 1811.06272)
5. [Counterfactual Quotient Models: Learning What Actions Change, Not What the World Does](https://consensus.app/papers/details/w:5858c04e-3397-4a8b-a060-c7417f016d05/?utm_source=claude_desktop) (Chen, Wang and Li, 2026, preprint, arXiv 2608.22092)
6. [A Simple Adaptive Procedure Leading to Correlated Equilibrium](https://consensus.app/papers/details/w:75bdf86a-a8c9-4968-a9ec-09b94abd4caf/?utm_source=claude_desktop) (Hart and Mas-Colell, 2000)
7. [Online Bandit Learning against an Adaptive Adversary: from Regret to Policy Regret](https://arxiv.org/abs/1206.6400) (Arora, Dekel and Tewari, 2012)
8. [Physical Design using Differentiable Learned Simulators](https://arxiv.org/abs/2202.00728) (Allen and others, 2022)
9. [BAR: A Backward Reasoning based Agent for Complex Minecraft Tasks](https://consensus.app/papers/details/w:2cb036f1-46e4-41c9-bc93-5a303bce7751/?utm_source=claude_desktop) (Du and others, 2025)
10. [Communication in Multi-Agent Reinforcement Learning: Intention Sharing](https://consensus.app/papers/details/w:a1d05e12-6b66-4252-92cd-f64c0dc4026a/?utm_source=claude_desktop) (Kim, Park and Sung, 2021)
11. [Unwritten rules: virtual bargaining underpins social interaction, culture, and society](https://consensus.app/papers/details/w:5f07bda6-e6a3-4a79-aa96-2402336bdaab/?utm_source=claude_desktop) (Misyak and others, 2014)
12. [Why do we remember? The communicative function of episodic memory](https://consensus.app/papers/details/w:0acdfca2-d12f-4ca5-9e57-53adb5d55dac/?utm_source=claude_desktop) (Mahr and Csibra, 2017)
13. [Reminders of past choices bias decisions for reward in humans](https://consensus.app/papers/details/w:677a5a26-d29c-401a-ae6b-488e53129129/?utm_source=claude_desktop) (Bornstein and others, 2017)
14. [Project Sid: Many-agent simulations toward AI civilization](https://consensus.app/papers/details/w:3c27de56-eadc-474a-bba6-2a68e567f416/?utm_source=claude_desktop) (Altera.AL and others, 2024, preprint, arXiv 2411.00114)
15. [SwarmWorld: Stigmergic technological evolution in societies of language-model agents](https://consensus.app/papers/details/w:21bd01c9-342f-4e31-a763-6bc82c811d12/?utm_source=claude_desktop) (Pal, Wang and Buehler, 2026, preprint, arXiv 2608.26081)
16. [JaxLife: An Open-Ended Agentic Simulator](https://consensus.app/papers/details/w:93786439-058f-4fc9-961d-8ce47e9a7fd0/?utm_source=claude_desktop) (Lu and others, 2024)
17. [Emergence of agriculture in an artificial society of reinforcement learning agents](https://arxiv.org/abs/2605.22256) (Hamon and others, 2026, preprint)
18. [Gradients are Not All You Need](https://arxiv.org/abs/2111.05803) (Metz and others, 2021, preprint)
19. [Do Differentiable Simulators Give Better Policy Gradients?](https://arxiv.org/abs/2202.00817) (Suh and others, 2022)
20. [Beyond the emotional event: Six studies on the social sharing of emotion](https://consensus.app/papers/details/w:af2c6626-4783-4e24-a5d5-0cbe9f26ea12/?utm_source=claude_desktop) (Rimé and others, 1991)

[View these results in Consensus](https://consensus.app/quick/?q=counterfactual+replay+of+past+episodes+with+a+learned+model+to+evaluate+alternative+actions+in+reinforcement+learning&utm_source=claude_desktop)
