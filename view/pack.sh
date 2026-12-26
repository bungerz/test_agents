#!/bin/bash
# Builds the engine for the browser and packs it into docs/public/world/engine.js.
set -e
cd "$(dirname "$0")"
cargo build --release --target wasm32-unknown-unknown
python3 - "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/view.wasm" <<'P'
import base64, gzip, sys
z = gzip.compress(open(sys.argv[1], 'rb').read(), 9, mtime=0)
open('../docs/public/world/engine.js', 'w').write('// view/src/lib.rs, built for the browser and packed by view/pack.sh\nself.ENGINE = "' + base64.b64encode(z).decode() + '";\n')
print(len(z), 'bytes packed')
P
