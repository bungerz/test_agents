# How beliefs were measured

`measure.patch` adds five small programs that only read and count. It fits version 1dbb0b4 (round 1) and 0409ebb (round 2).

- `belief WORLD.bin ...`: how good people take a thing for, divided by how good it is. For all they know, for what they think best, and for what they use every day.
- `ex WORLD.bin STEP`: single examples of a home that knows of something better and does not have it. STEP 12 looks at every twelfth square.
- `stuck WORLD.bin`: for each use, how good the things are that homes have, know, could make, and that somebody in the same square or anywhere in the world knows.
- `why WORLD.bin STEP`: what stands in the way of the better thing: no material here, does not pay, or misjudged. **Careful:** it goes by what people believe. That is how the wrong beliefs came to light.
- `cont WORLD.bin YEARS`: lets a saved world go on and prints how good the tools are.
