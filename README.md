# Advent of Code 2026

Each day is a binary in `src/bin/dayNN.rs`. Put puzzle input in `inputs/dayNN.txt` (gitignored).

```sh
cargo run --release --bin day01
cargo test --bin day01
```

New day: `./new_day.sh 2` creates `src/bin/day02.rs` (from `template/day.rs`) and downloads `inputs/day02.txt`.

Submit: `./submit.sh 2 1` runs day 2 and submits the part 1 answer.

Both use [aoc-cli](https://github.com/scarvalhojr/aoc-cli) (`cargo install aoc-cli`) and your session cookie in `~/.adventofcode.session`.
