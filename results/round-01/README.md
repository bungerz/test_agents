# Round 1, unfinished

The twenty counted worlds (seeds 1000 to 1019), as far as they had come on 25 December 2026, 09:50 UTC. `summary.txt` is the table, `histories.tar.xz` holds the record of every world begun so far. **Do not use the columns "layers" and "as one" or the name "state":** they count hours nobody worked (found by the reviewer on 25 December). The saved worlds themselves are too large for this place. Each can be grown again from its seed:

`cargo run --release -p lab -- many --seeds 1000-1019 --size 12 --years 600 --keep 100 --out r1`
