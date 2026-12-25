# Growing worlds on a cluster

For any cluster that uses Slurm. One file does everything: `cluster/start.sh`. Only processors are used, one core for each world. Only worth it for a version whose rules stand still for a whole round (see NEXT.md). That is so since 25 December 2026.

## Once

On the login node:

```bash
git clone -b claude/wizardly-noether-fd36bo https://github.com/bungerz/test_agents
```

```bash
cd test_agents
```

## First a test

Two tiny worlds, a few minutes. This also builds the program, and installs Rust into your home folder if the cluster has none.

```bash
bash cluster/start.sh test
```

If the cluster's usual queue is too short, the file says so and lists those that are long enough. Then the queue goes in front, here and in the next command: `PARTITION=name-of-the-queue bash cluster/start.sh test`.

## The real thing

For round 1: 40 fresh worlds (seeds 1100 to 1139) of 1,500 years, each on one core for at most 12 hours. That is at most 480 processor hours. Please leave seeds, size and years as they are, or the worlds can't be counted.

```bash
bash cluster/start.sh
```

If the time limit stops them, the same command goes on from the last save. It can also be given twice at once: the second job then waits for the first.

The proof of round 1 (PLAN.md, phase 1, point 3): 4 jobs with 20 cores and 40 GB each, for at most 12 hours. That is at most 960 processor hours, and probably far fewer. It can run at the same time.

```bash
bash cluster/start.sh proof
```

At the end, one small file with all histories, and the tables on the screen:

```bash
bash cluster/start.sh pack
```

## Good to know

- Settings go in front, for example `PARTITION=shared-cpu WORLDS=20 bash cluster/start.sh`. `PARTITION` is the cluster's queue, `SIZE` the land (12 is about 2,000 km2), `FIRST` the seed of the first world, `HOURS` the time limit, `MEMORY` the memory for each world, `OUT` the folder for the worlds.
- The saved worlds stay on the cluster. They can take about 1 GB for each world.
- Tried with Slurm 23.11 on one machine: a queue that is too short, the test, the start, a job stopped halfway and carried on by the next one, and packing.
