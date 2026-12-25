#!/bin/bash
# Grows many worlds on a cluster that uses Slurm. Run this on the cluster's login node:
#
#   bash cluster/start.sh test     two tiny worlds, a few minutes: does everything work here?
#   bash cluster/start.sh          the real thing: many worlds, one processor core each
#   bash cluster/start.sh proof    four times the same question: what did one step make possible? (4 jobs of 20 cores)
#   bash cluster/start.sh pack     puts the results into one small file to take home
#
# Run it again after a time limit has stopped the worlds: each goes on from its last save, at most 25 years back.
# It can also be run twice in a row: the second job then waits for the first and carries on where it stopped.
# Without PARTITION it looks at the cluster's queues and says which ones allow enough time.
# Settings, for example:  WORLDS=20 YEARS=1000 PARTITION=shared-cpu bash cluster/start.sh
set -euo pipefail

WORLDS=${WORLDS:-40}          # how many worlds
FIRST=${FIRST:-1100}          # the number the first world grows from (its seed)
SIZE=${SIZE:-12}              # size of the land: 12 is about 2,000 km2, 24 about 8,000 km2
YEARS=${YEARS:-1500}          # how far each world grows
HOURS=${HOURS:-12}            # time limit for each world, in hours
MEMORY=${MEMORY:-4G}          # for each world
PARTITION=${PARTITION:-}      # the cluster's queue; empty: the cluster's own choice
# Where the worlds go: the cluster's room for large files if there is one, else the home folder.
if [ -z "${SCRATCH:-}" ] && [ -d "$HOME/scratch" ]; then SCRATCH=$HOME/scratch; fi
OUT=${OUT:-${SCRATCH:-$HOME}/round1}

# ---------- on a compute node: one world ----------
if [ "${1:-}" = "one" ]; then
    seed=$((FIRST + SLURM_ARRAY_TASK_ID))
    exec > "$OUT/log/s$seed.txt" 2>&1
    exec "$OUT/lab" many --seeds "$seed-$seed" --size "$SIZE" --years "$YEARS" --cores 1 --out "$OUT/s$seed"
fi

# ---------- on a compute node: one proof ----------
if [ "${1:-}" = "one-proof" ]; then
    seed=$((FIRST + SLURM_ARRAY_TASK_ID))
    exec > "$OUT/log/s$seed.txt" 2>&1
    "$OUT/lab" many --seeds "$seed-$seed" --size "$SIZE" --years 100 --keep 100 --cores 1 --out "$OUT/s$seed"
    exec "$OUT/lab" remove --load "$OUT/s$seed/s$seed-100.bin" --cut fact:BareGrows --other fact:Springs \
        --watch "farming,people>=5000,together>=1000,storeys>=12,state" \
        --futures "$FUTURES" --years "$YEARS" --cores "$SLURM_CPUS_PER_TASK" --out "$OUT/s$seed/proof.json"
fi

cd "$(dirname "$0")/.."
HERE=$(pwd)

# ---------- results into one file ----------
if [ "${1:-}" = "pack" ]; then
    all=$(basename "$OUT")
    cd "$(dirname "$OUT")"
    ls -d "$all"/s[0-9]* "$all-proof"/s[0-9]* > /dev/null 2>&1 || ls -d "$all"/s[0-9]* > /dev/null 2>&1 || ls -d "$all-proof"/s[0-9]* > /dev/null 2>&1 \
        || { echo "There are no worlds in $OUT yet."; exit 1; }
    # The histories and tables, not the saved worlds themselves: those are large and stay here.
    find $(ls -d "$all" "$all-proof" 2> /dev/null) \( -name test -o -name try \) -prune -o \( -name '*.seen' -o -name '*.json' -o -name '*.txt' \) -print \
        | tar -cJf "$all-results.tar.xz" -T -
    cat "$all"/s[0-9]*/summary.txt 2> /dev/null | grep -E '^ +s[0-9]+ ' | sort -k3,3nr | cut -c1-110 || true
    for f in "$all-proof"/log/s[0-9]*.txt; do
        [ -f "$f" ] && { echo; echo "Proof, world $(basename "$f" .txt):"; sed -n '/^A: /,$p' "$f" | grep . || echo "  not finished"; }
    done
    echo
    echo "$(ls -d "$all"/s[0-9]* 2> /dev/null | wc -l) worlds, all results in one file: $(pwd)/$all-results.tar.xz ($(du -h "$all-results.tar.xz" | cut -f1))"
    exit 0
fi

command -v sbatch > /dev/null || { echo "There is no Slurm here (no command called sbatch). Run this on the cluster's login node."; exit 1; }

# ---------- a queue that allows enough time ----------
CPUS=1 FUTURES=${FUTURES:-20} RUN=one
if [ "${1:-}" = "proof" ]; then
    OUT=$OUT-proof WORLDS=4 FIRST=1000 SIZE=12 YEARS=${PROOF_YEARS:-250} CPUS=${CORES:-20} MEMORY=${PROOF_MEMORY:-40G} RUN=one-proof
fi
need=$((HOURS * 60)); [ "${1:-}" != "test" ] || need=10
long_enough() { # reads "queue limit"; a limit looks like 15:00, 12:00:00, 4-00:00:00 or infinite
    awk -v need="$need" '{ n = split($2, a, /[-:]/); d = index($2, "-") > 0
        if ($2 == "infinite") m = 1e9
        else if (d) m = a[1] * 1440 + a[2] * 60 + a[3]
        else if (n == 3) m = a[1] * 60 + a[2]
        else m = a[1]
        if (m >= need) print $1, $2 }'
}
if [ -z "$PARTITION" ] && [ -z "$(sinfo -h -o '%P %l' | grep '^[^ ]*[*] ' | long_enough)" ]; then
    echo "The queue this cluster uses by itself does not allow $need minutes. These do (queue, longest time):"
    sinfo -h -o '%P %l' | sort -u | long_enough | sed 's/^/    /'
    echo "Choose one with ordinary processors that you may use, and put it in front:"
    echo "    PARTITION=name-of-the-queue bash cluster/start.sh${1:+ $1}"
    exit 1
fi

# ---------- Rust, if it is not there ----------
new_enough() { command -v cargo > /dev/null && [ "$(cargo --version | sed 's/^cargo 1\.\([0-9]*\).*/\1/')" -ge 80 ]; }
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
if ! new_enough; then
    echo "Installing Rust into your home folder ($HOME/.cargo). This needs no special rights."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
    . "$HOME/.cargo/env"
fi
if ! command -v cc > /dev/null; then
    { command -v module > /dev/null && module load GCC; } 2> /dev/null || true
    command -v cc > /dev/null || { echo "No C compiler found. Load one (often: module load GCC) and run this again."; exit 1; }
fi

mkdir -p "$OUT/log"
if [ "${1:-}" = "test" ]; then
    OUT=$OUT/test WORLDS=2 FIRST=1 YEARS=100 HOURS=0 MINUTES=10
    mkdir -p "$OUT/log"
elif [ -n "${1:-}" ] && [ "$1" != "proof" ]; then
    echo "I don't know \"$1\". Say test, proof, pack or nothing at all."
    exit 1
fi

echo "Building the program ..."
CARGO_TARGET_DIR="$HERE/target" nice cargo build --release -p lab --jobs 4
# Worlds that are still growing keep the program they began with.
if [ -x "$OUT/lab" ] && ! cmp -s target/release/lab "$OUT/lab" && ls -d "$OUT"/s[0-9]* > /dev/null 2>&1; then
    echo "The worlds in $OUT were begun with another version of the program, and go on with that one."
    echo "For new worlds with this version, choose another folder: OUT=$OUT-2 bash cluster/start.sh${1:+ $1}"
else
    cp target/release/lab "$OUT/lab.new" && mv "$OUT/lab.new" "$OUT/lab"
fi
cp cluster/start.sh "$OUT/start.sh"

export OUT SIZE YEARS FIRST FUTURES
# Many clusters allow no job numbers above 1000, so the jobs are counted from 0.
# Two jobs must never grow the same worlds at once: a new one waits until the one before has ended.
name=worlds-$(basename "$OUT")
before=$(squeue -h -u "$(id -un)" -n "$name" -o %F | sort -u | paste -sd: -)
id=$(sbatch --parsable ${PARTITION:+--partition="$PARTITION"} \
    ${before:+--dependency="afterany:$before"} --job-name="$name" --array="0-$((WORLDS - 1))" \
    --ntasks=1 --cpus-per-task="$CPUS" --mem="$MEMORY" --time="$HOURS:${MINUTES:-00}:00" \
    --output="$OUT/log/job-%a.txt" --export=ALL "$OUT/start.sh" "$RUN")
echo
echo "Handed in $WORLDS worlds as job $id. At most $(( (WORLDS * CPUS * (HOURS * 60 + ${MINUTES:-0}) + 59) / 60 )) processor hours."
[ -z "$before" ] || echo "They go on when job ${before//:/, } has ended."
echo "How is it going?     squeue -u $(id -un)"
if [ "$RUN" = one-proof ]; then echo "What came out:       tail -n 40 $OUT/log/s*.txt"; else echo "What came out:       tail -n 3 $OUT/log/s*.txt"; fi
echo "Stop everything:     scancel $id"
if [ "${1:-}" = "test" ]; then
    echo "All is well if both worlds have reached year 100 after a few minutes."
else
    echo "Results in one file: bash cluster/start.sh pack"
fi
