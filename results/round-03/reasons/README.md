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

Then I switched off reasoning about one topic at a time, on the same 16 maps:

| They do not reason about … | Tools | Skills known | Luck alone |
|---|---|---|---|
| tools and materials | **14.2** | 128 | 1 in 100 |
| fields | 12.0 | 87 | no difference |
| other people | 12.4 | 89 | no difference |
| works such as the fence | 12.1 | 88 | no difference |

**What follows:**

- **Most of the harm sits in their reasoning about tools and materials.** The many words about the fence do no harm to their tools.

- The harm is real: luck alone gives such a difference less than once in 1,000 times.
- **Part of it** seems to be that they only try what already looks promising, and nothing odd. When chance has more say, a quarter to two thirds of the harm goes away. Each of the three ways alone could be luck (2, 4 and 20 in 100), so this is likely but not certain.
- It is **not** that thoughts take the place of skills in their heads. I thought so, and it was wrong: more room does not help, less room does not hurt.
- I ran nine variants besides the two that show the harm. With so many, one in 100 is a strong hint and no proof.

**What to look at next:** how people choose what to try and with what (`try_things` in `people/src/craft.rs`). Any repair has to be a better way to be curious, not a hint what to try. Test it on fresh maps, from 1501 on.

## Second look, the same evening

The same 16 practice maps, year 250. "Luck" is how often chance alone would make it that much better than "as it is".

| What was changed | Tools | Luck |
|---|---|---|
| as it is | 12.3 | |
| without looking for reasons | **15.2** | 1 in 10,000 |
| *Do thoughts crowd out skills?* | | |
| at most 40 thoughts in a head | 14.3 | 1 in 1,000 |
| thoughts take no room from skills at all | 11.5 | worse |
| *Do they learn badly?* | | |
| they also learn what usually happens (`BASE`) | 13.0 | 11 in 100 |
| thoughts that did not improve a guess are dropped (`CREDIT`) | 13.4 | 2 in 100 |
| an act is compared with the last time they did the same act (`LIKE`) | 12.9 | 24 in 100 |
| all three | 12.1 | no difference |
| they learn whether anything comes of an act, not whether it was new to them (`STEADY`) | 12.5 | no difference |
| `STEADY`, `BASE` and `LIKE` | 11.9 | no difference |
| `STEADY` and all three | 11.3 | worse (1 in 100) |
| *Where does a guess steer a try?* | | |
| not in which material they pick up (`NOLOOK`) | 12.8 | 26 in 100 |
| not in whether an act will work (`WACT=0`) | 14.2 | 2 in 100 |
| not in whether the result will be useful (`WUSE=0`) | 13.5 | 6 in 100 |
| in none of the three | 14.3 | 2 in 100 |
| `BASE` and `LIKE`, guesses only about whether an act will work | 13.7 | 3 in 100 |

**What I take from it:**

- **I corrected one thing I wrote above.** "42 of 1,000 tries are better than all they knew, without reasons only 26" does not show that they choose better. Whoever knows less finds something better more easily.
- **Crowded heads are not the cause.** Now properly tested: if thoughts take no room at all, it does not get better.
- **Their guesses are bad.** Whether an act will work, they guess with a fit of 3% in the year 250 (100% is perfect). They would be closer by always expecting the average.
- **Better guesses do not help them.** With `STEADY`, `BASE` and `LIKE` the fit rises to 21%, fewer tries fail, and the tools are no better.
- So the likely cause is what they use a guess **for**: they pick what will probably work. That is mostly close to what they know. Nothing in their minds draws them to what they **cannot** guess yet.

**Next to test: curiosity.** A try is attractive when they do not know what will come of it. That is a way to learn and says nothing about what to find. It is a guess of mine so far. These 16 maps have now seen more than twenty variants, so whatever wins here must be shown again on fresh maps, from 1501 on.

To repeat it: apply `measure.patch` to version c259a52 and run `heads MAP 250 1 32 12` with `ODD=2`, `PLAY=1`, `ROOM=206`, `NOREASON=1` or `OFF=1` (2 fields, 4 people, 8 works) in front, or one of the names in the second table (`CAP=40`, `FREE=1`).
