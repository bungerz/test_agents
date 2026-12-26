# What a head is full of

26 December 2026. Everything here was measured in a copy. The world of round 5 is unchanged.

"Usual home": how much better than bare hands a usual home does all kinds of work (the logarithms added up). "Kinds": different things in use for different purposes.

## The question

The new abilities of `results/summits/` made people climb faster and then stand still at the same height. So what is the ceiling? In the three large worlds looked at, every home had its head full: 160 of 160 things, a number I had chosen. One grown person today knows some 10,000 to 17,000 basic words (Goulden, Nation and Read 1990; Milton and Treffers-Daller 2013). A word is not a skill, but 160 for a whole family is far too few.

## An old world that stands still (map 1842, four lands, year 1,000)

It lives on for 60 years. One world only.

| Year 1,060 | Usual home | Best anywhere | Kinds | People |
|---|---|---|---|---|
| As it is | 20.9 | 47 | 130 | 10,611 |
| Everything known anywhere can be looked up | 22.0 | 58 | 134 | 11,571 |
| Room for 600 | 28.1 | 58 | 240 | 15,007 |
| Room for 600, 40 guesses at most, copying what others are doing | 30.5 | 67 | 268 | 15,702 |

With a full head even a library of everything helps little.

## From the beginning: eight practice maps (161 to 168), year 350

| | Usual home | t | Kinds | kcal an hour | People |
|---|---|---|---|---|---|
| As it is | 17.5 | | 256 | 1,297 | 3,630 |
| Copying what others are doing | 20.1 | 2.5 | 307 | 1,308 | 4,047 |
| The same, 40 guesses at most | 20.2 | 2.1 | 323 | 1,646 | 4,121 |
| **The same, room for 600** | **21.3** | 3.1 | **345** | **1,716** | 4,402 |
| Forgetting by disuse instead of a full head | 10.1 | -7.6 | 131 | 1,087 | 2,011 |
| The same, copying what others do, 40 guesses, seeing reminds, what is useful stays longer | 15.9 | -2.0 | 183 | 1,142 | 2,817 |

- **More room alone does harm in a young world.** On map 161, year 500: 3,331 people with room for 600, 9,640 without.
- **Why:** people took over anything the other had in mind, at random. The more somebody knew, the more seldom something useful was passed on. The small head worked as a sieve. My own comment in the program said "what they see in use catches the eye", but the program did not do it.
- **Guesses crowd out skills.** With more room, or with forgetting by disuse, a head fills with some 300 to 450 half-baked guesses. This may be why people who look for reasons had worse tools since round 3. Not proven.
- **Forgetting by disuse did not work,** also after two repairs, although memory works like that on Earth (Bahrick 1984: what was hardly learned is gone within 6 years, what was learned well stays for more than 25). It is dropped. With four times slower fading it was as good as the best at year 350; I did not follow that up, to stop turning knobs.
- **What stands in the larger head after 250 years** (map 163): of about 550 things 237 are "I made this once, it is good for nothing". That is not human, and it makes the program up to 3.6 times slower.
- 600 is again a number of mine. It moves the ceiling, it does not take it away. What would take it away is knowledge outside of heads. Marks exist in this world; whether they come to carry skills when heads have more to say is one of the things to look at.

## The test on fresh maps, written down before the start

26 December 2026, 03:55 UTC. **Copying what others are doing + at most 40 guesses + room for 600**, all three together, against the world of round 5. **Maps 1911 to 1918**, 32 squares wide, 16 bands, 600 years, each map with and without. If the computer ends a life for want of memory, it is lived again from the beginning.

- **It goes in** if in the year 600 the usual home or the kcal an hour are higher with t above 2.4, and people are not fewer with t below -2.4.
- **Otherwise it does not.**
- Expected: usual home up by 4 or more. If the lead at year 600 is smaller than at year 300, I say so, also when it passes.

To repeat it: apply `measure.patch` to version 58d7c69 or later and set `SEE=1 IDEAS=40 ROOM=600`.

### Result, 26 December, 11:20 UTC: passed

Maps 1911 to 1918, all eight, each with and without. t compares the two lives on each map.

| | Year 300: as it is | larger heads | Year 600: as it is | larger heads |
|---|---|---|---|---|
| People | 1,498 | 2,303 (t 7.0) | 21,329 | **45,394 (t 4.6)** |
| Usual home | 15.3 | 19.1 (t 5.4) | 26.1 | **29.8 (t 3.1)** |
| Best of each place | 20.9 | 26.3 (t 4.4) | 40.6 | 48.9 (t 5.6) |
| Best of all | 43.5 | 47.3 (t 2.3) | 65.5 | 73.3 (t 4.0) |
| Kinds in use | 160 | 192 (t 2.2) | 493 | **1,143 (t 6.5)** |
| kcal an hour | 1,189 | 1,481 (t 4.4) | 1,154 | 1,260 (t 1.6) |
| Things known | 96 | 547 | 104 | 546 |
| Time to compute | 17 s | 69 s | 772 s | 2,701 s |

**By the rule it goes in**, when round 5 has ended. Two things did not come as expected: the usual home gained 3.7 and not 4 or more, and the lead does not grow (3.9 in year 300, 3.7 in year 600). What does grow is the number of kinds and of people. The heads are full again at 600 things: a larger room, not an open one.

How the last lives were lived: 1912 was killed twice near year 550 for want of memory. The reason was a fault, not the size of the world (`docs/STEP_BACK.md`, "for the third time"). Its last 50 years were lived from the save of year 550 with that fault repaired, which changes no history. Until year 550 the three lives of it are the same to the last digit. Life 1918 crashed twice on another program error (families that leave after a crossing) and was lived again with only that repaired; that repair can change histories, also where nothing crashed.
