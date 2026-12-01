# Advent of Code 2026 in Weir

One file per day, `dayNN.weir`, beside `aoc.weir`, which every day `use`s: `solve` reads the
input and prints `part 1: …` and `part 2: …`, `ints` pulls every integer out of the text.

```sh
echo "$SESSION_COOKIE" > .session   # once; or export AOC_SESSION
just new 2        # day02.weir from the template, with the puzzle's title and first example
just test 2       # its #[test]s: the examples
just run 2        # native -O build of day02.weir, run on input/day02.txt
just run 2 x.txt  # on another file
just interp 2     # under the interpreter instead
just submit 2 1   # submit part 1's answer as `just run 2` prints it
just ci           # check, test and fmt-check every day
```

Inputs live in `input/` and are not committed. `WEIR=/path/to/weir` picks another compiler.
