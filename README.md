# advent-of-code-2026
My solutions to Advent of Code 2026!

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