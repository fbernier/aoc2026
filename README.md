# Advent of Code 2026 in Weir
This is the LLM solved version

A Weir package: one file per day, `dayNN.weir`, beside `aoc.weir`, which every day `use`s.
`input(dir, day)` reads the file named by the first argument, else `input/dayNN.txt`, beneath
`dir`, under whichever `Fs` handler is installed; a day's `main` reads it
`with Blocking { input(&cwd()…, day) }`. `solve(day, input, parse, part1, part2)` parses it once
and prints `part 1: …` and `part 2: …`, or the error `parse` answers instead; a `parse` that
accepts any input answers `Result<T, Never>`. The last day has one puzzle and calls
`solve_one(day, input, parse, part1)`. The parts may report through `std::log`'s `Log`,
whose handler `main` installs: `with ToStderr(log_level()) { solve(…) }`, the level from
`AOC_LOG` (`debug`, `info`, …; warnings only when unset). `ints` pulls every integer out of the
text.

```sh
weir run day01.weir                  # interpret, on input/day01.txt
weir run day01.weir -- other.txt     # on another file
weir build -O day01.weir -o day01 && ./day01   # native, for the slow days
AOC_LOG=debug ./day10                # with what the parts report, on stderr
weir test --native                   # every day's #[test]s, as native binaries
weir fmt --write .
```

A new day starts as a copy of the last one. Changing a `pub` signature in `aoc.weir` needs
`weir interface --bless aoc.weir`, which the error names.

Weir has no TLS, so inputs come from `./fetch` (curl). Paste the `session` cookie of
adventofcode.com (DevTools → Application → Cookies) into `.session` once, then:

```sh
./fetch        # today's input, to input/dayNN.txt
./fetch 3      # day 3's
```

`input/` and `.session` are not committed.

## Rust

`rust/` is a Cargo package with the same days in std-only Rust (`src/bin/dayNN.rs`, sharing
`src/lib.rs` as the Weir days share `aoc.weir`), for comparison; COMPARISON.md has the numbers
and the differences, and `./compare.sh` measures them again.

```sh
cargo run --release --manifest-path rust/Cargo.toml --bin day07   # from the repository root
cargo test --release --manifest-path rust/Cargo.toml
./compare.sh                                                      # both languages, every day
./compare.sh 10                                                   # one day (or several)
```
