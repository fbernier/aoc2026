#!/bin/sh
# Times every day in Weir and in Rust (rust/), and counts their lines, as COMPARISON.md reports.
# Each language runs a harness in which `main` parses the input and answers both parts `rounds`
# times, formatting the answers each time so nothing is optimised away; the time per round is
# hyperfine's mean over the rounds.
# Usage: ./compare.sh [-t seconds per run, default 0.3] [day ...], every day when none is named.
set -eu
cd "$(dirname "$0")"
budget=0.3
while getopts t: o; do
    case $o in
    t) budget=$OPTARG ;;
    *) exit 2 ;;
    esac
done
shift $((OPTIND - 1))
if [ $# -eq 0 ]; then
    set -- day[0-9][0-9].weir
else
    days=
    for day in "$@"; do
        case $day in '' | *[!0-9]*) echo "not a day: $day" >&2 && exit 2 ;; esac
        f=$(printf 'day%02d.weir' "$day")
        [ -f "$f" ] || { echo "no $f" >&2; exit 2; }
        days="$days $f"
    done
    set -- $days
fi
tmp=$(mktemp -d)
trap 'rm -rf "$tmp" bench[0-9][0-9].weir' EXIT

rustflags="--edition 2024 -C opt-level=3 -C overflow-checks=on -C codegen-units=1"

# Code lines (no blanks, no comments) up to the end of `main`, then the tests after it.
loc() {
    awk '/^[[:space:]]*(\/\/|$)/ { next }
         past { tests++; next }
         { code++ }
         /^fn main/ { inmain = 1 }
         inmain && /^}/ { past = 1 }
         END { printf "%d %d", code, tests }' "$1"
}

echo "| day | Weir µs/solve | Rust µs/solve | Rust/Weir | Weir LOC (+tests) | Rust LOC (+tests) |"
echo "|---|---:|---:|---:|---:|---:|"
for f in "$@"; do
    d=${f%.weir}
    n=${d#day}
    day=$(echo "$n" | sed 's/^0//')
    rs=rust/src/bin/$d.rs
    in=input/$d.txt
    [ -f "$rs" ] && [ -f "$in" ] || continue

    # solve(N, b, parse, part1, part2) in Weir; aoc2026::solve(N, aoc2026::input(N), parse, part1, part2) in Rust.
    # A day of one puzzle calls solve_one(N, b, parse, part1).
    set -- $(grep -o 'solve\(_one\)\?([0-9]*, b, [a-z_0-9]*, [a-z_0-9]*\(, [a-z_0-9]*\)\?)' "$f" | tr '(),' '   ')
    p=$4 a=$5 b=${6:-}
    wfmt="{$a(&t)}" rcall="format!(\"{}\", $a(&t))"
    [ -z "$b" ] || wfmt="$wfmt{$b(&t)}" rcall="format!(\"{}{}\", $a(&t), $b(&t))"
    {
        sed '/^fn main/,$d' "$f"
        cat <<EOF
fn main() -> ExitCode with Sys, Env, Alloc, Panic, Stdout {
    let b = with Blocking { input(&cwd().expect("cwd"), $day) }.expect("input");
    let rounds = std::env::arg(1).expect("rounds").as_bytes().parse_int().expect("a number");
    let acc: usize = 0;
    with std::log::Discard {
        for _ in 0..rounds {
            let t = $p(&b).ok().expect("parse");
            acc +%= std::string::String::from_fmt(f"$wfmt").byte_len()
        }
    };
    std::string::println(f"{acc}");
    ExitCode::SUCCESS
}
EOF
    } >"bench$n.weir"
    weir build -O "bench$n.weir" -o "$tmp/$d-weir" >/dev/null 2>&1 || {
        weir build -O "bench$n.weir" -o "$tmp/$d-weir"
        exit 1
    }

    {
        sed '/^fn main/,/^}/d' "$rs"
        cat <<EOF
fn main() {
    let mut args = std::env::args().skip(1);
    let input = std::fs::read_to_string(args.next().expect("input")).expect("readable");
    let rounds: usize = args.next().expect("rounds").parse().expect("a number");
    let mut acc = 0usize;
    for _ in 0..rounds {
        let t = $p(std::hint::black_box(&input)).ok().expect("parse");
        acc = acc.wrapping_add($rcall.len());
    }
    println!("{acc}");
}
EOF
    } >"$tmp/$d.rs"
    rustc $rustflags -A unused "$tmp/$d.rs" -o "$tmp/$d-rust"

    # Rounds for about `budget` seconds of Weir, from one timed run of 100.
    t0=$(date +%s%N)
    "$tmp/$d-weir" "$in" 100 >/dev/null
    t1=$(date +%s%N)
    rounds=$(awk -v ns=$((t1 - t0)) -v b="$budget" 'BEGIN { r = int(b * 1e9 / ns * 100); print (r < 100 ? 100 : r) }')

    hyperfine -N -w 2 -r 10 --export-csv "$tmp/$d.csv" \
        "$tmp/$d-weir $in $rounds" "$tmp/$d-rust $in $rounds" >/dev/null 2>&1
    set -- $(awk -F, -v r="$rounds" 'NR == 1 { for (i = NF; 0 < i; i--) if ($i == "time_wall_clock_mean" || $i == "mean") c = i; next }
        { printf "%.2f ", $c * 1e6 / r }' "$tmp/$d.csv")
    w=$1 r=$2
    echo "| $day | $w | $r | $(awk -v w="$w" -v r="$r" 'BEGIN { printf "%.2f×", r / w }') |" \
        "$(loc "$f" | awk '{ printf "%d (+%d)", $1, $2 }') |" \
        "$(loc "$rs" | awk '{ printf "%d (+%d)", $1, $2 }') |"
done
