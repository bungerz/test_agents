# Why does looking for reasons harm them?

Found on 25 December 2026 while round 3 was running. The rules of the round were not touched. It goes on the list for afterwards, **and I think it should come first.**

**What was found.** People who look for reasons end up with worse tools after 250 years than people who do not. Seen on the mind exam (16 fresh maps: 12.5 against 14.7) and again on 16 practice maps (61 to 76, 32 x 32 squares, 12 bands). In the exam 42 of 1,000 of their tries are better than all they knew, without reasons only 26. So they choose better and still get less far.

| 16 practice maps, year 250 | Tools (steps better than bare hands) | Skills known | People |
|---|---|---|---|
| as it is | 12.3 | 88 | 970 |
| without looking for reasons | **15.2** | 134 | 1,200 |
| with reasons, but chance has four times the say in what they try | 14.3 | 96 | 1,092 |
| with reasons, but what they try is left to chance half of the time | 13.1 | 92 | 976 |
| with reasons, but what they try is always left to chance | 13.9 | 93 | 1,027 |
| with reasons, and more room in the head (206 instead of 160) | 12.5 | 104 | 1,059 |
| without reasons, and less room in the head (114) | 15.9 | 99 | 1,196 |

**What follows:**

- The harm is real: luck alone gives such a difference less than once in 1,000 times.
- **Part of it** seems to be that they only try what already looks promising, and nothing odd. When chance has more say, a quarter to two thirds of the harm goes away. Each of the three ways alone could be luck (2, 4 and 20 in 100), so this is likely but not certain.
- It is **not** that thoughts take the place of skills in their heads. I thought so, and it was wrong: more room does not help, less room does not hurt.
- The rest is not explained.

**What to look at next:** the other places where a guess is used (`guess(` in `people/src/craft.rs`), one at a time.

To repeat it: apply `measure.patch` to version c259a52 and run `heads MAP 250 1 32 12` with `ODD=2`, `PLAY=1`, `ROOM=206` or `NOREASON=1` in front.
