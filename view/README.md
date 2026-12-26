# The engine in a web page

`src/lib.rs` is the whole engine, built for the browser, with a small set of questions a page may ask: what does the world look like, let time pass, what does a stranger do. `pack.sh` builds it and puts it into `docs/public/world/engine.js`. It needs `rustup target add wasm32-unknown-unknown` once.

The page is `docs/public/world`: `index.html` (words and looks), `engine-worker.js` (one world), `world.js` (map, visit, with and without you).

**A game grows from it by adding deeds**, never by adding rules for the people. A deed is one function here that does what somebody in the world could do too, like `carry`, and one button there.

Large computers round a few numbers differently, so the same seed gives another history here than with `run`. In browsers it is the same everywhere, because the engine brings its own arithmetic.
