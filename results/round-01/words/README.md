# What is in their heads

Found on 25 December 2026, while making the page for the public ([docs/public/index.html](../../../docs/public/index.html)). The rules of nature and people were not changed. `trace.patch` holds the two small programs that only read and count (`words` for a saved world, `trace` to grow a world again and write down each new word). It fits version 1dbb0b4.

**By the year 600 most of their words are about one thing: where a long fence for game pays off.**

| World | Year | Words in one head | of these about large works (nearly all the fence) | about taking from others | about things and materials |
|---|---|---|---|---|---|
| 1301 | 600 | 59.5 | 58.4 | 0.8 | 0.3 |
| 1302 | 600 | 33.2 | 22.9 | 10.0 | 0.02 |
| 1303 | 600 | 45.7 | 44.2 | 0.5 | 1.0 |
| 1304 | 700 | 42.1 | 39.9 | 2.1 | 0.01 |

A head has room for 160 things. In world 1302 it went like this (words in one head):

| Year | Things | Plants and soil | Other people | Large works |
|---|---|---|---|---|
| 100 | 6.0 | 8.5 | 5.5 | 0.4 |
| 200 | 6.7 | 2.6 | 14.5 | 1.4 |
| 300 | 3.8 | 4.8 | 24.6 | 2.1 |
| 400 | 1.3 | 4.5 | 26.0 | 3.2 |
| 500 | 0.4 | 1.0 | 20.0 | 9.4 |
| 600 | 0.0 | 0.3 | 10.0 | 22.9 |

**Why (from reading the code, not tested):** once a year each home judges what an hour of such work brought. That judgement is made rough on purpose (0.6 to 1.4 times the true value, `learn_from` in `people/src/works.rs`). So it is often surprised by nothing but chance, looks for a reason, and makes a word of it.

**A second gap:** a big bark bowl and a big grass basket have exactly the same signs for them. The first carries 220 kg over water, the second nothing, because it leaks. What they cannot notice they cannot learn.

Both go on the list for after the round: a mind should ask whether a surprise is more than chance before it makes a word of it, and there should be a way to feel whether something holds water. Neither is changed while round 1 runs.

**Afterwards:** when round 1 had ended (world 1303 in year 800: 50.7 words in one head, still mostly the fence), both were changed. It helped with the second gap. The first is only partly repaired, see [../README.md](../README.md).
