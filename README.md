# advent-of-code-2026
My solutions to Advent of Code 2026!

## To-do
Order from most important to least important:
- Solve day 9 part 2!! Find a hamiltonian path, starting with most constrained vertices first, and pruning asap
- Optimize day 7. Right now, it takes 8s per part. Maybe write a custom sparse matrix reducer?
- Optimize day 10 part 2. Right now it takes around 272ms. Use u64 key instead of `Vec<Pos>`. Maybe use buckets instead of heap.
- Optimize and clean up day 11 part 2.
- Clean up day 6, extract out functions, remove nalgebra dependency, etc
- Rework repo to add a setup phase shared between both parts.
- End goal: total runtime under 1s (then under 100ms, 50ms, 25ms, 10ms??)

## Navigating this repo

### Setup
Run `./setup -h` and follow the given usage instructions. 

Add a `.env` in the repo root matching `example.env`.

### Solving each day
`src/days` contains a scaffolded Rust file for each day to be solved. 

To run a day and part, run `./solve.sh part <day> <part>`. The input will automatically be fetched from the Advent of Code (and cached in `inputs/` for future runs). Add a `-t` or `--test` flag to read input instead from `inputs/test.txt`.

The problem output and time taken will be printed to the console.

### Solving all days
Run `./solve.sh all` to run all (available) days and parts. The output and time taken for each will be printed, as well as the total time.


### Profiling
Add `-p` flag to any run (e.g., `./solve.sh all -p` or `./solve.sh part 1 1 -p`) to profile it. This profile each part using `samply` (must be installed on your system, see [here](https://github.com/mstange/samply)) for 2 seconds.