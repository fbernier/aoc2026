weir := env("WEIR", "weir")

# Each day is dayNN.weir; its input is input/dayNN.txt unless a file is given.
_default:
    @just --list --unsorted

# Scaffold dayNN.weir from the puzzle page (title, first example) and fetch the input
new day:
    python3 scripts/aoc.py new {{day}}

# Download input/dayNN.txt (needs AOC_SESSION or a .session file)
fetch day:
    python3 scripts/aoc.py fetch {{day}}

# Build natively with -O, then run on the input or on `file`
run day *file: (build day)
    ./target/$(printf 'day%02d' {{day}}) {{file}}

# Interpret instead of building: slower, prints the outcome and trace
interp day *file:
    {{weir}} run $(printf 'day%02d' {{day}}).weir -- {{file}}

# Run the #[test]s of a day (the puzzle's examples)
test day:
    {{weir}} test $(printf 'day%02d' {{day}}).weir

# Build target/dayNN unless it is newer than its sources
build day:
    #!/usr/bin/env bash
    set -euo pipefail
    d=$(printf 'day%02d' {{day}})
    mkdir -p target
    if [[ ! target/$d -nt $d.weir || ! target/$d -nt aoc.weir ]]; then
        {{weir}} build -O $d.weir -o target/$d
    fi

# Submit an answer; without one, the answer the native build prints for that part
submit day part *answer:
    python3 scripts/aoc.py submit {{day}} {{part}} {{answer}}

# Check, test and format-check every day
ci:
    #!/usr/bin/env bash
    set -euo pipefail
    for f in day[0-9][0-9].weir; do {{weir}} check "$f"; {{weir}} test "$f"; done
    {{weir}} fmt --check aoc.weir day[0-9][0-9].weir

# Format every Weir file in place
fmt:
    {{weir}} fmt --write aoc.weir day[0-9][0-9].weir
