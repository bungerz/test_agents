# Round 3

**Written before the start** (25 December 2026). The rules are those of the commit that brings in this page. One thing differs from round 2: whoever works with a thing for a season notices how good it really is. Why: [round 2](../round-02/README.md).

- Four worlds on fresh maps: 1431, 1432, 1433, 1434. As large as before: 24 x 24 squares of 10 x 10 km, 16 bands of about ten people, up to 1,000 years. All four are reported, also if they are dull or die out.
- The rules stand still while the round runs.
- What I want to know:
  1. Do tools keep getting better after the year 600? In round 1 they stood still.
  2. Does an hour of food work still bring less and less once the land is full?
  3. Do new kinds of things still come after the year 600? In round 1 there were none to two in each world.
  4. Do weaving frames, clay ovens and the like lead on to cloth, fired pots or metal?

I expect a yes to the first question. For the second I expect no big change: in two full worlds of round 1 the repair made tools 7 to 11% better within 25 years, but food work only 1 to 2%.

## How it ended

All four worlds reached the year 1,000 on 25 December 2026. None died out.

| World | People | kcal for an hour of food work: at its best, and at the end | Deaths of 1,000, at the end | Food from fields | Largest group |
|---|---|---|---|---|---|
| 1431 | 56,766 | 1,260 (year 290), 685 | 45 | 6% | 17,575 |
| 1432 | 56,283 | 1,835 (year 360), 675 | 46 | 7% | 44,554 |
| 1433 | 72,130 | 1,817 (year 360), 717 | 43 | 11% | 27,091 |
| 1434 | 68,856 | 1,193 (year 360), 682 | 44 | 10% | 50,275 |

The full reports: [1431](world-1431.md), [1432](world-1432.md), [1433](world-1433.md), [1434](world-1434.md). "At its best" is read from the table in the reports, which has a line about every 70 years.

**In short: these worlds stand still too.** Handles and bows came to stay, and life is hardly easier for it.

## The four questions

**1. Do tools keep getting better after the year 600? No, they get worse.** I expected a yes. Steps better than bare hands, added up over 14 kinds of work, from the reports:

| World | Year 500 or 600 | Year 800 or 900 | Year 1,000 |
|---|---|---|---|
| 1431 | 21.5 (500) | 18.6 (800) | 17.9 |
| 1432 | 21.0 (600) | 18.9 (900) | 18.5 |
| 1433 | 23.3 (500) | 20.9 (800) | 20.4 |
| 1434 | 21.4 (600) | 20.1 (800) | 19.2 |

Chopping, for example, falls from 5.3 to 6.6 times as good as by hand to 4.0 to 4.7 times. I do not know why yet. Homes that chop with a handled tool: 68 to 93% in the year 400, 46 to 65% in the year 1,000. Bows: 23 to 35%.

**2. Does food work still bring less once the land is full? Yes**, as I expected. At the end an hour brings 675 to 717 kcal. In round 1 it was 616 to 693 in the years 800 to 900.

**3. Do new kinds of things still come after the year 600? Hardly.** Counted as in round 1:

| World | Years 1 to 300 | 301 to 600 | 601 to 1,000 |
|---|---|---|---|
| 1431 | 16 | 14 | 0 |
| 1432 | 19 | 9 | 0 |
| 1433 | 22 | 8 | 2: some sow wild lentil, some keep wolves |
| 1434 | 15 | 11 | 3: some keep red deer or wildfowl, nets are used for carrying |

**4. Do frames and ovens lead on to cloth, fired pots or metal? No.** Hardly anybody spins or turns clay, and nobody has metal.

**Beliefs:** the repair of round 2 holds, but less well than in the year 400. Half of the things in daily use are judged right. One in ten is taken for at least 1.2 to 1.8 times as good as it is, depending on the world. In round 1 that was about twice.

## Faults found after the round

The user had the program looked over by another reviewer. I checked its main claims in the code. **These faults were in all three rounds**, so some results above mean less than they seem to:

- **Agreements count as kept when nothing happens.** Measured over three years from the end of each world:

| World | "give" counted as kept, but no food moved | "turn away" counted as kept, but nothing changed |
|---|---|---|
| 1431 | 36% | 94% |
| 1432 | 31% | 99% |
| 1433 | 21% | 36% |
| 1434 | 21% | 90% |

  The common heap can be empty as well and still "give". A "turn away" also ends the matter: whatever else was agreed for the same case is then left out. **So every "kept ...% of the time" in the reports is too high or says little, and whether large groups bring anything has to be tested again.**
- **Whoever is in a group cannot agree on anything with outsiders.** Groups can only merge through somebody who is in none.
- **Nature lets too much pass.** A house stands on a frame of string (the most common home in all four worlds). A bark bowl fixed to a small room of clay can stand in the fire (world 1431). A blade with two handles counts as a frame for weaving. A net of green branches digs like a spade (round 1).
- **Things that can never happen:** tanning hides, and work with water or wind power.
- **Smaller ones:** homes were meant to think about new tools once a year and do so every season. The test for forbidden words never finds `state_`. The check "everybody thinks each season" only recalculates what they have. A stick is swapped for some 60 to 80 hours of work, because nobody considers how quickly it is made.

**Checked and not so:** the comparison of twins is not broken. With 16 pairs it finds the planted cause with the same luck or with different luck (+5.4% and +5.6% toil, practice map 8). The same luck makes it sharper for the number of people. The theft check of the scenes comes out the same (13 of 20) if only answers are counted that did something.

**Repaired before round 4**, each with a test: agreements count only when something happens, groups can agree with others and join, no houses on string, no clay room in the fire because of a bark bowl, no weaving frame from a blade with two handles, tanning is possible. **Not repaired:** clothes, pots and houses are never swapped; nothing turns by water or wind; unbaked clay stands too much heat. What came of it: [DIARY.md](../../docs/DIARY.md).

**Why tools get worse after the year 600** is found too: the land is full of gatherers by then, food takes more and more hours, and little time is left for tools. Fields would have helped, but a quarter of them stood ripe and were never brought in, because the store was full. People then took it that fields bring nothing. That was a fault of mine, not a law of nature, and it is repaired.

## What knowledge outside of heads would be worth

Measured after the round: [outside-heads/](outside-heads/README.md). If everybody could look up the best that was ever in use, tools would be clearly better (16.6 steps instead of 12.3).

## While it ran

- In the year 400: 8,902 to 11,775 people in each world. 69 to 93% of homes chop with a handled tool, 4 to 33% have a bow. Nine in ten of the things they use every day are taken for at most 15% better than they are. In round 2 that was up to 32%.
- By the years 550 to 600: 38,392 to 48,924 people. An hour of food work brings 711 to 826 kcal. So it falls here too as the land fills up, about as in round 1.
- The machine restarted at about 15:50 UTC on 25 December 2026. The worlds went on from their last save (1431 and 1433 from the year 500, 1432 and 1434 from the year 600), with the same program.
- **For afterwards:** looking for reasons harms their tools. What is known about it: [reasons/](reasons/README.md).
