# Growing worlds on a cluster

For any cluster that uses Slurm. One file does everything: `cluster/start.sh`. Only worth it for a version whose rules have stood still for a whole round (see NEXT.md). Only processors are used, one core for each world.

On the login node, once:

```bash
git clone https://github.com/bungerz/test_agents
```

```bash
cd test_agents
```

First two tiny worlds, a few minutes, to see whether everything works there:

```bash
bash cluster/start.sh test
```

Then the real thing, 40 worlds of 2,000 years, each on one core for at most 12 hours:

```bash
bash cluster/start.sh
```

If the time limit stops them, the same command goes on from the last save. It can also be given twice at once: the second job then waits for the first. At the end, one small file with all histories:

```bash
bash cluster/start.sh pack
```

Settings go in front, for example `PARTITION=shared-cpu WORLDS=20 YEARS=1000 bash cluster/start.sh`. `PARTITION` is the cluster's queue, `SIZE` the land (12 is about 2,000 km2), `FIRST` the seed of the first world, `HOURS` the time limit, `OUT` the folder for the worlds.

The file installs Rust into the home folder if the cluster has none. It was tried with Slurm 23.11 on one machine: a job stopped halfway was carried on by the next one.
