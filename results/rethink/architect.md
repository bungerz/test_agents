# How this could go on growing: an independent look

26 December 2026. Line numbers refer to commit 800d8fe.

How sure each statement is: **[M]** I measured it, in a private copy. **[R]** I read it in the code. **[D]** It stands in the project's own result files; I did not repeat it. **[T]** Seen only in a toy I wrote, with an invented nature. **[I]** I infer it.

## In short

Every home does everything for itself. Nobody can decide to live from making, nobody can buy a step of a chain, and a home soon has enough of everything. So nobody makes metal, cloth or tools for others, and nothing forms for towns, companies or states to grow out of. More maps, more years and better numbers will not change that.

I recommend opening this in the present world, not starting over. A first rough trial on one map did make people live from making. It did **not** bring more kinds of things, metal or more people. That is the question to settle first, and it costs a few hours.

## 1. What really holds it back, in order

### 1. Nobody can live from making. Hard ceiling. Sure.

- A home always looks for its own food first (`people/src/live.rs:138`). Making for others may use half of what is left after that (`people/src/craft.rs:403-413`). [R]
- What a home earned from others is counted, but no decision reads it (`social.earned`: written in `together.rs`, read only in `record.rs`). Success as a maker changes nothing. [R]
- A home must know **every step** of a chain itself (`cost2`, `craft.rs:180`). Only finished things for a known use are swapped (`thing_for`, `together.rs:1392`). Ore, charcoal, thread or a blade without a handle never change hands. [R]
- Measured on two maps up to year 450: 5 to 6% of working hours go into making, and about 0.7% into making for others. [M]
- That is why copper dies out. For a home that does everything itself it saves only 1 to 4% of hours, over 12 steps. [D]

### 2. People want too little. Hard ceiling. Fairly sure.

- Things count only for work and for four needs of the home: clothes, roof, storing, cooking. Each has a point where it is enough (`trouble`, `craft.rs:296`). `docs/GIVEN.md:77` says only food, hours and harm have a worth. [R]
- In 8 real small societies adults spend 19% of their work on making things (range 4 to 30%), about 500 hours a year [1]. I computed this from the published data. The simulated people spend 5 to 6%. [M]
- One inhabited square of 100 km² wants about 1,400 hours of made things a year. One worker has 3,240. **If everything were bought, a square could not keep one maker busy.** [M]

### 3. The market ends at the edge of the square. Hard for crafts. One map only.

In my rough trial, homes that got half their food from making rose from 0.2% to 34% when neighbouring squares could order and buy. The program had also changed slightly in between. [M, weak]

### 4. The way of testing cannot see locks in a row. Sure as logic.

Each new ability is tested alone. If two locks hang on one door, opening either shows nothing, and both good ideas are thrown away. In the toy, open wants alone gave 0% of people living from making and livelihoods alone 2 to 3%. Both together gave 17 to 20%. [T] In the real world the effect was much weaker on the one map tried (section 4).

### 5. Groups cannot hold, owe or plan. Hard for companies and states. Sure.

`Group` (`together.rs:151`) has rules, members, squares and parts, but no stock, no debts, no posts and no plan. Its sentences know five acts (`together.rs:63`). So groups of 50,000 form and bring no advantage. [R, D]

### 6. Nothing is hidden, and marks cannot say an amount or a promise. Hard for accounts and science. Fairly sure.

Whoever makes a thing sees all its uses at once (`see`, `craft.rs:642-682`). There is nothing to measure and nothing to dispute. Marks (`marks.rs:16`) have no "how much", "who owes" or "until when". [R]

### 7. Brakes, not ceilings

- **Room in the head.** Larger heads passed on fresh maps: twice the people and twice the kinds [D]. That moves the ceiling, it does not remove it.
- **No places inside a square, no journeys, hardly any lasting shared equipment.** Needed for towns. My toy grew no town even with yearly journeys. [T]
- **Batches.** Nature makes large batches cheaper (`nature/src/acts.rs:913, 956`), but people never read it. [R] In the toy this did not help crafts. [T]
- **Energy.** `Try.place` is always 0 (`craft.rs:597`), so nothing is ever tried at a river, a kiln site or a windy hill. [R]
- **Land and computing time.**

### 8. Nature's list of materials and effects is finite. Hard ceiling, far away. Sure.

About 65 compounds, no electricity. It does not bind now. It rules out anything like today.

## 2. How it went on Earth, in brief

- **Metal began as beauty, not as a tool.** Coloured ores and native metal were first worked to adorn the body [2]. Shell beads are at least 142,000 years old [3]. The world here gives beauty no worth.
- **Wants do not close.** People get used to what they have and compare themselves with others [4, 5].
- **Cloth ate more hours than pottery and food production together** in the ancient Aegean world [6]. Here nobody wears clothes at year 450 on the map I looked at. [M]
- **Complicated things come only if simpler ones paid first** [7].
- **Division of work grows with the number of people who can reach each other.** Seen in Roman cities [8]; bigger settlements produce more per head [9]. In the Near East this scaling is absent in the Neolithic and appears in the Bronze Age [10].
- **Weighing spread through merchants, without a ruler** [11]. **Writing served only accounts for its first 500 years** [12].
- **Large states** go best with productive farming and military technology [13].
- **Steady growth** came late, with coal in place of wood and muscle [14] and with skilled instrument makers [15].

Without a counterpart here: beauty, habit and comparison, buying a step, merchants, amounts in marks, things that must be measured, bodies that own.

**What other simulations reached.** Each got one step and then stood still.

- Markets and specialists from barter [16, 17]; specialisation with more people and larger settlements [18].
- Firms: 120 million agents form 6 million firms, in a steady state [19].
- Large states, but with costly institutions given as traits [20].
- Tierra and Avida typically level off [21].
- Societies of language models show roles and rules [22, preprint], but such models have read about them.

I found none that climbs from foraging to states without being given the steps. So this project has no proven recipe to copy.

## 3. Three ways to build it

### A. Dealings (recommended). Keeps `nature`, rewrites how people decide

Three general mechanisms:

1. **Felt worth.** About 8 to 10 feelings of the body and mind: hunger, cold, tiredness, pain, care for kin, pleasure in what shines or sounds, standing among others, curiosity. All wear off with habit and are compared with neighbours.
2. **Ways of living.** Food is one way among many to get what one wants.
3. **Promises.** One form for credit, wages, shares, rent, tribute and office.

```rust
struct Live   { out: Vec<(Thing,f32)>, ins: Vec<(Thing,f32,From)>, place: Spot, hours: f32, got: f32, tries: u16 }
enum   From   { Gather, Make, Swap, Ask, Promise, Take, Stock }
struct Promise{ by: Who, to: Who, what: Thing, n: f32, when: When, if_: Cond, kept: f32 }
enum   Who    { Home(Id), Body(Id), Whoever(Cond) }        // "whoever holds this mark", "whoever keeps the store"
struct Body   { stock: Pile, promises: Vec<Promise>, says: Vec<Said>, made_of: Vec<Who> }
struct Spot   { square: u32, at: u8, stock: Pile, built: Vec<Thing>, given_for: Vec<(Thing,f32)> }
```

**A season:** nature; promises that fall due; each home follows its ways of living, getting each step by the cheapest `From` it knows; what is left is laid out; people meet, carry and talk. **Once a year** a home reconsiders one way of living: keep it, copy someone who fares better, try what others asked for, or give it up.

**The worth of something nobody foresaw** is the sum of what it does to the feelings by its physics, the hours it saves, what others gave for it lately, and how those who have it seem to fare. No list of uses is needed.

**How things could arise:**

| | |
|---|---|
| Workshop | A home finds that making feeds it better than fetching, and buys its inputs |
| Town | Makers and buyers save walking by being at the same spot |
| Company | A body whose stock is worked by people who were promised a share |
| State | A body to which "whoever lives here" promises something, and which promises something back |
| Library | A spot with marks that people pay or promise to look at |
| Instrument | A thing that shows a difference the senses miss, worth it because a buyer disputes the amount |

**Groups** own and owe exactly as homes do, because both are `Who`. A body may be made of bodies.

**Cost [I].** Ordinary homes with the same place, livelihood and knowledge think once, as a "strand" with a count: the owner's idea of people behind a flag. Whoever holds a post stays a single person. One million people would be about 20,000 strands, roughly today's cost of 70,000 people: 3.3 s a season on one core [D for that figure], so about 4 hours for 1,000 years, and about 400 MB. It must first be shown that strands of 1 and of 50 give the same history.

**What could be called an outcome in disguise:** `Promise` (is it a contract?), pleasure in shine, comparison with neighbours, and any switch called "maker". Defence: feelings are nature; a promise is one sentence form with no penalty built in; there must be no list of occupations.

**Most likely failure:** much trade in the same few things and no climbing. My trial points that way.

### B. Practices. Throws away the minds

The living thing is not a person but a **practice**: a recipe, a custom, a rule, a way of settling. Practices live in places, are carried by counts of people, need other practices and compete for hours.

- `Practice{needs, gives, hours, rules, parts, carriers: Vec<(Place,u32)>}`. Each season they gain or lose carriers by what they yield there, and are copied with mistakes. A workshop, company or state is a bundle that is copied together.
- **Worth:** whatever keeps its carriers alive and copied.
- **Cost [I]:** goes with the number of practices, not of people, so ten million people are cheap.
- **In disguise:** what counts as "yield" for a rule must be written by someone.
- **Failure:** nobody judges anything, there are no lives to follow, and it can end like Tierra: many copies, no ascent.

### C. One language. Making, agreeing, noting and measuring are all small programs

People hold short programs of about 20 basic steps (take, join, heat, compare, count, if, repeat, tell, give, wait) and combine and copy them. A recipe, a law and an account are the same kind of object.

- A workshop is a program run by several people; a state is a program that many run and that checks others; a library is stored programs; an instrument is a program with "compare" in it.
- **Worth:** as in A.
- **Cost [I]:** every program must be tried out, so a few thousand people at most.
- **In disguise:** least of all three.
- **Failure:** nearly all random programs do nothing. It would probably never leave the Stone Age.

**Rejected:** persons played by language models. They already know what money and a state are, so nothing they found would count.

**On the owner's ideas.** Groups made of groups: yes, as bodies. People behind a flag: yes, as strands. Contact and libraries: yes, but both need something worth carrying first. **Starting at later stages is the best test available:** put a workshop, a market or a company into the world by hand. If it falls apart within 50 years, this world cannot hold one, and waiting for one to arise is pointless.

## 4. Recommendation, and how to prove it wrong

**Take A, step by step, in the present program.** Keep nature. Take the locks together and test them crosswise.

### What a rough trial already showed [M, one map, known fault]

I put open wants and living from making into a private copy. Map 163, year 300:

| | Work for others | Homes with half their food from making | Trades | People | Kinds in use (5+ homes) | How well equipped |
|---|---|---|---|---|---|---|
| As it is | 0.1% | 0% | 0 | 2,917 | 50 | 15.6 |
| Open wants | 0.2% | 0% | 0 | 2,409 | 78 | 15.3 |
| Living from making | 5.6% | 11% | 47 | 1,517 | 34 | 18.0 |
| Both | 9.0% | 34% | 51 | 1,710 | 32 | 12.9 |

Read it with care:

- **For the diagnosis:** people do begin to live from making once they can, as they never did before.
- **Against it:** both together brought *fewer* people and *fewer* kinds than the world as it is, and no home had metal. Both together was 1.6 times the sum of the two alone. I had expected at least 3 times.
- **A fault:** makers could buy a thing and lay it out again at a higher price. That inflates the second and third columns, perhaps the first.
- **I changed the trial after a poor result.** Without trade between neighbouring squares, both together gave only 4% and 0.2%. I then added that trade.
- One map proves nothing. The fault is repaired, but the repaired version was only begun on map 161 when I stopped.

### The experiment

`trial.patch` in this folder holds the repaired code. Four arms: as it is, wants, living from making with neighbours, both. Eight fresh maps (not 163), size 16, 500 years. I expect 2 to 3 minutes a run and 1.5 to 2 hours on one core.

Fix this before the start:

1. **The diagnosis is wrong** if both together put less than 3% of working hours into making for others, or fewer than 5% of homes get half their food from it.
2. **The recommendation is wrong** if, in year 500, both together show no more kinds in use than the better single arm, **or** clearly fewer people than the world as it is. Then living from making gives trade but no climbing, and the real lock is in what there is to discover and how knowledge adds up.
3. **Stand test.** Place five makers with stock by hand. If none still lives from making after 50 years, stop.

The strength of the wants is set once, from the real 19% of work [1], and never tuned to the result. The switch called `maker` in the patch is a testing device and must not go into the world.

## 5. Steps, each with a check that can fail

| | Build | Check | Stop if |
|---|---|---|---|
| 0 | Counters for hours by purpose; the stand test | A workshop placed by hand can be followed | |
| 1 | The experiment above | As above | 1 or 2 fails |
| 2 | `Live` and `From` for all homes, raw matter too, no `maker` switch | A three-stage metal chain placed by hand still stands after 100 years; trades grow with people | The chain dissolves on most maps with ore |
| 3 | Promises, and marks with amounts | Debts outlast a season and are mostly kept; marks with amounts are used without being asked for | Nobody uses them in 200 years on 8 maps |
| 4 | Spots, journeys, lasting shared equipment | The largest place holds over 5 times the usual number, and loses it when trade is cut | Places grow only where food is richest |
| 5 | Bodies that hold and owe | Groups with a stock do at least 5% better than those without and outlive their founders | No gain, as today |
| 6 | Amounts the senses miss; tools that show them | Somebody pays for a measuring thing | No disputes to settle |
| 7 | Strands | Strands of 1 and of 50 give the same history within chance | They differ. Then stay small |
| 8 | Rivers, wind, coal, machines | Hours per person fall for good | |

Strands may come right after step 2 if size becomes the limit. For every step, first **give it away for free** and see how much it could bring at best. If little, skip it.

## 6. What I think cannot be reached

My guesses, not calculations:

| | Chance with this plan |
|---|---|
| Craft villages and markets | 55 to 65% |
| Tribute to a chief | 40% |
| Towns of thousands | 35% |
| Notes for accounts | 20 to 25% |
| States with offices | 15% |
| Science that feeds back into crafts | under 5% |
| Something as complex as today | under 1% |

- **Too few lives.** A world here is some 60 million person-years. Humanity had many thousand times that. A larger computer moves this but does not remove it.
- **Closed nature.** What is not in the list of materials and effects can never be found. "No ceiling" is not possible with a finite list, only a high one.
- **No recipe.** Nobody has shown open-ended growth of this kind.

An honest and still remarkable goal: **markets, metal that lasts, towns, debts written down, and a chain of proof from one to the next.**

## 7. Open

- The four-arm test on more than one map, and with the fault repaired.
- Why people and kinds fell on map 163: chance, too much food fetched for payment, or a real effect.
- Whether strands keep the history the same. All costs in section 3 are estimates.
- Whether towns need more than spots and journeys.
- How all this combines with the larger heads and the new package, which are not in my copy.

## Sources

[1] [Work time and market integration in the original affluent society](https://consensus.app/papers/details/w:43615e12-fa09-4230-ac1f-1d8471e0c50c/?utm_source=claude_desktop) (Bhui et al. 2019; my own computation from their public data)
[2] [Roberts, Thornton, Pigott 2009, development of metallurgy in Eurasia](https://consensus.app/papers/details/w:4b080558-f098-49a8-8f4b-e8ed9bd8839d/?utm_source=claude_desktop)
[3] [Sehasseh et al. 2021, early shell beads](https://consensus.app/papers/details/w:a42ce861-fc40-401f-928e-34872afe19d3/?utm_source=claude_desktop)
[4] [Clark, Frijters, Shields 2008, relative income](https://consensus.app/papers/details/w:1b762d41-0f5c-446b-9519-0c0922a02058/?utm_source=claude_desktop)
[5] [Di Tella et al. 2007, adaptation to income and status](https://consensus.app/papers/details/w:2a08970b-8b6e-46b8-a270-9d925df50e2a/?utm_source=claude_desktop)
[6] [Barber 1991, prehistoric textiles](https://consensus.app/papers/details/w:d1592d84-cd33-4fa2-b7d3-eca0c17d0624/?utm_source=claude_desktop)
[7] [Arthur and Polak 2006, evolution of technology in a computer model](https://consensus.app/papers/details/w:62710e82-3377-4f01-a969-c43cc3268a05/?utm_source=claude_desktop)
[8] [Hanson, Ortman, Lobo 2017, Roman division of labour](https://consensus.app/papers/details/w:222854e9-fb1a-4cb6-a33a-7049e4a86317/?utm_source=claude_desktop)
[9] [Ortman et al. 2015, settlement scaling](https://consensus.app/papers/details/w:88f7fa33-3d31-4635-b5ea-86b32b3fbd0a/?utm_source=claude_desktop)
[10] [Chelazzi and Lawrence 2026, scaling from Neolithic to Bronze Age](https://consensus.app/papers/details/w:09608608-e6e4-4bf1-8044-0b2b3e039a29/?utm_source=claude_desktop)
[11] [Ialongo et al. 2021, Bronze Age weighing](https://consensus.app/papers/details/w:fb801d54-5029-4054-b2a2-2ac7ad8e2b09/?utm_source=claude_desktop)
[12] [Schmandt-Besserat 2010, origin of writing](https://consensus.app/papers/details/w:dc2878bb-3ae3-4601-a0fe-da581e9eda18/?utm_source=claude_desktop); a critical view of the token theory: [Bennison-Chapman 2018](https://consensus.app/papers/details/w:5a6cd27d-4a5c-468b-b32d-63095c06d74b/?utm_source=claude_desktop)
[13] [Turchin et al. 2022, drivers of social complexity](https://consensus.app/papers/details/w:697e9fce-3d55-4d32-ac97-d1dc15a78561/?utm_source=claude_desktop)
[14] [Wrigley 2016, the organic economy](https://consensus.app/papers/details/w:1ff62719-f20b-44cb-977a-1c3802c3e8a8/?utm_source=claude_desktop)
[15] [Kelly and Ó Gráda 2022, instrument makers](https://consensus.app/papers/details/w:96acff96-fbdb-49f6-9932-84029b889bef/?utm_source=claude_desktop)
[16] [From Barter to Market, Kim, Conte et al. 2024](https://consensus.app/papers/details/w:4cefcf38-f743-4527-91a4-513dbc2d1b51/?utm_source=claude_desktop)
[17] [Howitt and Clower 2000, emergence of economic organisation](https://consensus.app/papers/details/w:7935989f-3581-4fee-b2af-f0e03b430857/?utm_source=claude_desktop)
[18] [Cockburn et al. 2013, specialisation in the Village project](https://consensus.app/papers/details/w:d2352d0c-387f-484e-918a-789fef4efca1/?utm_source=claude_desktop)
[19] [Axtell 2016, 120 million agents](https://consensus.app/papers/details/w:08ee93f9-78ce-4579-b8b3-f4a90c373f0f/?utm_source=claude_desktop)
[20] [Turchin et al. 2013, War, space](https://consensus.app/papers/details/w:99b78a54-f7c8-4376-8b7d-a952d0bb7ca2/?utm_source=claude_desktop)
[21] [Hu and Rong 2025](https://consensus.app/papers/details/w:f0c3c4a8-cee5-4a4d-9f22-9c5fb53ffccb/?utm_source=claude_desktop); [Standish 2003](https://consensus.app/papers/details/w:0a02ea59-d30f-4fd3-b8b8-8fe620f50ad2/?utm_source=claude_desktop)
[22] [Project Sid 2024](https://consensus.app/papers/details/w:3c27de56-eadc-474a-bba6-2a68e567f416/?utm_source=claude_desktop) (Preprint)

I read these mostly as abstracts and search summaries, not in full.

Searches used: [View these results in Consensus (1)](https://consensus.app/quick/?q=agent-based+model+emergence+of+markets%2C+specialization+and+division+of+labor+from+household+production%3B+transaction+costs+and+market+size&utm_source=claude_desktop), [View these results in Consensus (2)](https://consensus.app/quick/?q=Bronze+Age+weight+systems+merchants+market+integration+emergence+of+weighing+without+states&utm_source=claude_desktop), [View these results in Consensus (3)](https://consensus.app/quick/?q=drivers+of+social+complexity+Holocene+states+warfare+agriculture+quantitative+test%3B+information+processing+thresholds+in+social+evolution&utm_source=claude_desktop), [View these results in Consensus (4)](https://consensus.app/quick/?q=earliest+metallurgy+copper+used+for+ornaments+and+display+rather+than+tools%2C+aesthetic+color+motivation%2C+development+of+metallurgy+in+Eurasia&utm_source=claude_desktop), [View these results in Consensus (5)](https://consensus.app/quick/?q=time+allocation+study+horticultural+or+foraging+society+hours+per+day+manufacture+of+tools+clothing+housing+versus+food+acquisition+Machiguenga&utm_source=claude_desktop), [View these results in Consensus (6)](https://consensus.app/quick/?q=evolution+of+technology+simple+computer+model+combinatorial+evolution+needs+building+blocks+logic+circuits+Arthur+Polak&utm_source=claude_desktop), [View these results in Consensus (7)](https://consensus.app/quick/?q=settlement+scaling+increasing+returns+ancient+society+house+monuments+population+pre-Hispanic+Basin+of+Mexico+division+of+labor&utm_source=claude_desktop), [View these results in Consensus (8)](https://consensus.app/quick/?q=many-agent+simulation+AI+civilization+large+language+model+agents+specialization+roles+cultural+transmission+Project+Sid&utm_source=claude_desktop), [View these results in Consensus (9)](https://consensus.app/quick/?q=agent-based+self-organization+of+firms+increasing+returns+Axtell+millions+of+agents+firm+size+distribution+emergence+of+firms&utm_source=claude_desktop), [View these results in Consensus (10)](https://consensus.app/quick/?q=origins+of+writing+Mesopotamia+accounting+tokens+clay+administrative+control+temple+institutions+credit+debt&utm_source=claude_desktop), [View these results in Consensus (11)](https://consensus.app/quick/?q=economic+structure+and+agricultural+productivity+in+preindustrial+Europe+share+of+population+urban%2C+rural+non-agricultural%2C+agricultural+1300-1800&utm_source=claude_desktop), [View these results in Consensus (12)](https://consensus.app/quick/?q=spinning+labour+hours+preindustrial+textile+production+share+of+women%27s+working+time+Roman+or+early+modern+cloth+making&utm_source=claude_desktop), [View these results in Consensus (13)](https://consensus.app/quick/?q=open-ended+evolution+artificial+life+systems+plateau+complexity+stops+increasing+Tierra+Avida+activity+statistics+unbounded&utm_source=claude_desktop), [View these results in Consensus (14)](https://consensus.app/quick/?q=extent+of+the+market+division+of+labour+empirical+urban+occupations+number+of+professions+scales+with+population+historical+cities+guilds+Roman+inscriptions&utm_source=claude_desktop), [View these results in Consensus (15)](https://consensus.app/quick/?q=agent-based+simulation+emergence+of+polities+chiefdoms+Pueblo+groups+tribute+public+goods+hierarchy+%22how+to+make+a+polity%22&utm_source=claude_desktop), [View these results in Consensus (16)](https://consensus.app/quick/?q=useful+knowledge+scientific+instruments+artisans+precision+measurement+industrial+enlightenment+access+costs+Mokyr+origins+of+sustained+growth&utm_source=claude_desktop), [View these results in Consensus (17)](https://consensus.app/quick/?q=energy+transition+organic+economy+limits+to+growth+coal+machines+Industrial+Revolution+Wrigley&utm_source=claude_desktop), [View these results in Consensus (18)](https://consensus.app/quick/?q=hedonic+adaptation+relative+income+social+comparison+well-being+aspiration+habituation+evidence&utm_source=claude_desktop), [View these results in Consensus (19)](https://consensus.app/quick/?q=earliest+personal+ornaments+shell+beads+Middle+Stone+Age+symbolic+adornment+100%2C000+years+signaling+identity+status&utm_source=claude_desktop), [View these results in Consensus (20)](https://consensus.app/quick/?q=War%2C+space%2C+and+the+evolution+of+Old+World+complex+societies+cultural+evolution+simulation+model&utm_source=claude_desktop)
