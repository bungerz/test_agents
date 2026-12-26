# Faster, with the same history

26 December 2026, during round 5. The user asked whether work that is not needed could be left out.

Only the sums changed, not the rules. Every saved byte of every home and every group is the same after living on with the old and with the new program: a world of 11,000 people for two years, and one of 70,000 people for half a year. All 40 tests pass, unchanged.

| World | Before, one season | Now |
|---|---|---|
| Map 1841, year 600, 70,000 people | 6.0 s | 3.3 s |
| Map 1842, four lands, year 1,000, 11,000 people | 1.5 s | 1.1 s |

One core of this machine, averages.

What was not needed:

- For each thing they might swap, people went through everything they know, and for each piece of clothing once more. This was a third of all time in the large world.
- Every group was looked up again and again, also those that had agreed on nothing about what happened.
- How much a memory matters was worked out anew each time.
- After the news from each place, all groups of the world were tidied, not only those that had changed.
- Memory is given out faster (`mimalloc`).

**Seen on the way, for the next version:** in the small world every home breaks about 45 agreements in a season. When one is broken, all are called to make up for it. Most have no time, or do not think it worth it, and that counts as broken again. This goes on over three rounds. It is a fault of the design, not of people. It is not touched while round 5 runs.
