# What would knowledge outside of heads be worth?

25 December 2026, after round 3. The idea came from the user: if people discover writing, libraries or even something like an internet, they can learn from far more than whoever sits next to them.

Today knowledge lives only in heads. It is passed on by watching somebody near by, and it dies with the last one who has it. So I measured what it would be worth if that were different. **This is a measurement in a private copy. In the real world nobody will be given a library.**

16 practice maps (61 to 76), 32 x 32 squares, 12 bands, year 250. "Luck" is how often chance alone would make the tools that much better than "as it is".

| | Tools (steps better than bare hands) | Best tools anywhere | People | kcal for an hour of food work | Luck |
|---|---|---|---|---|---|
| as it is | 12.3 | 42.0 | 970 | 1,149 | |
| a library in every square: the best that was ever in use there | 13.7 | 41.8 | 847 | 1,151 | 2 in 100 |
| an internet: the best that was ever in use anywhere | **16.6** | 52.2 | 1,091 | 1,251 | 1 in 10,000 |
| the internet, and more room in the head (400 instead of 160) | **17.1** | 54.6 | 1,272 | 1,435 | 1 in 10,000 |
| the internet, without looking for reasons | 17.1 | 57.2 | 1,338 | 1,400 | 1 in 10,000 |

**What follows:**

- Knowledge that reaches everybody helps more than anything else I tried on these maps. Not only do more people have good tools, the best ones get better too: whoever has more to start from finds more.
- **Reach counts more than keeping.** A library that only holds what was known in that place hardly helps.
- **More room in the head pays only when there is something to fill it with.** Alone it brought nothing (12.5, see [reasons](../reasons/README.md)).

**What it does not show:** that people would ever invent writing. The readers here also always find the best entry, and nothing in it is wrong. So this is what could be gained at most, not what will be. These are small worlds and practice maps, used many times before.

To repeat it: apply `measure.patch` to version c259a52 and run `heads MAP 250 1 32 12` with `LIB=1`, `LIB=2`, `LIB=2 ROOM=400` or `LIB=2 NOREASON=1` in front.
