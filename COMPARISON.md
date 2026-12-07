# Weir vs Rust

Every day is solved twice: `dayNN.weir`, and `rust/src/bin/dayNN.rs`, the same algorithm in
idiomatic std-only Rust. The Rust versions share the same small runner (`rust/src/lib.rs`, the
counterpart of `aoc.weir`) and the same tests, and print the same answers. `./compare.sh`
rebuilds both, times them and counts their lines; the table below is one run of it.

## Numbers

`weir build -O` against `cargo --release` with `overflow-checks = true` and
`codegen-units = 1`: Weir's `+`, `-` and `*` trap on overflow, so Rust is made to check as
well. Each harness parses the input and answers both parts in a loop inside one process,
formatting the answers every round so nothing is optimised away; µs/solve is hyperfine's mean
over 10 runs divided by the rounds. LOC counts code lines (no blanks or comments) up to the end
of `main`, then the tests after it in parentheses. Both are formatted by their tools: `weir fmt`
and `rustfmt` with its defaults.

| day | Weir µs/solve | Rust µs/solve | Rust/Weir | Weir LOC (+tests) | Rust LOC (+tests) |
|---|---:|---:|---:|---:|---:|
| 1 | 6.86 | 9.94 | 1.45× | 80 (+0) | 85 (+0) |
| 2 | 1.25 | 1.37 | 1.10× | 85 (+62) | 84 (+66) |
| 3 | 1321.18 | 1335.59 | 1.01× | 107 (+87) | 112 (+112) |
| 4 | 226.03 | 244.90 | 1.08× | 73 (+56) | 68 (+61) |
| 5 | 537.84 | 937.62 | 1.74× | 155 (+26) | 159 (+30) |
| 6 | 45.33 | 63.23 | 1.39× | 181 (+51) | 229 (+59) |
| 7 | 147.25 | 190.60 | 1.29× | 206 (+35) | 221 (+46) |
| **all** | | | | **887 (+317)** | **958 (+374)** |

Whole programs: a Weir binary is 141–150 KB, a stripped Rust one 330–356 KB. Day 7 runs end to
end, startup and file read included, in 686 µs against Rust's 796 µs.

## Where the time goes, day by day

`perf record` on each harness says which side wins where.

- **Day 1** (count IDs in a table, keep the top and bottom three): one inlined byte loop on both
  sides. Rust keeps the number being read as an `Option<usize>`; Weir keeps a flag beside it.
  Not traced further.
- **Day 2** (one pass over colour bytes): the same loop, about a microsecond either way; at this
  size the 10% gap is the harness's formatting as much as the loop. Not traced further.
- **Day 3** (squares among trees, bit-grid lookups): identical work and identical time. No
  parsing or allocation in the hot loop, so the two backends meet.
- **Day 4** (shortest period of barcodes with wildcards): Rust's `fits` is an iterator chain
  (`step_by`, `filter`, `Option::get_or_insert`), Weir's a `while` loop; 8% apart.
- **Day 5** (search over a microwave's display values): the widest gap. 44% of Rust's time is
  `Digits::of`, a hand-written digit split that divides by 10 for every digit, because Rust's std
  has no public "decimal digits into a buffer" (the `itoa` crate fills that gap). Weir's std has
  one, `std::bytes::decimal_tail`, and the Weir code uses it. Rust's `HashSet` also hashes with
  SipHash where Weir's uses rapidhash, though that costs less here than the digits.
- **Day 6** (unfold a wired grid): 25% of Rust's time is `memchr`, one call per short line from
  `str::lines`. Weir's `lines()` cursor keeps each 64-byte block's newline mask from line to
  line, so a block of short lines is scanned once.
- **Day 7** (exact linear elimination over location equations): Rust's `str::split_once(&str)`
  sets up a substring searcher on every call (`StrSearcher::new` plus `memchr`, 25% of its
  profile), where Weir's `split_once_str` runs its vectorised byte scan (7.5%). Interning names
  costs both about the same, SipHash against rapidhash. The elimination itself is within a few
  percent.

The pattern: wherever the time is a tight loop over plain data (days 2–4), the two are within
10%; wherever it is std's text and hashing (days 5–7), Weir's std is tuned for this kind of
input and Rust's defaults are not. Rust closes most of that gap with crates (`ahash` or
`rustc-hash`, `itoa`, `memchr::memmem`), which these std-only versions do not use.

## What reads differently

### Where Weir is better

- **Rows say what a function does.** `fn part2(m: &Map) -> Point with Alloc, Panic` states that it
  allocates and may panic; a Rust signature says neither. `main` picks the handlers
  (`with Blocking { input(…) }`), so a parser never names a file system.
- **Indexes are proved, not checked.** `for i in 0..b.len()` makes `b[i]` free of a bounds test,
  and a helper's `ensures` carries a range to its callers (day 2's
  `steps_to … ensures 1 <= result, result <= 6`). Rust checks at run time and leaves LLVM to
  remove what it can.
- **Overflow traps in every build.** Rust needs `overflow-checks = true` in the release profile
  to do the same.
- **Bytes are first class.** Input is `&[u8]`, and its helpers (`lines`, `split_once_str`,
  `strip_prefix`, `parse_int`, `trim`) are vectorised. The Rust versions work on `&str` and
  reach for `as_bytes()` where a byte loop is wanted.
- **Seeded randomness in std.** Day 3's randomised test uses `std::rand::Xoshiro`; the Rust test
  carries its own SplitMix64, since std has no seeded generator.
- **Smaller binaries**, a third to half the size of a stripped Rust one.

### Where Rust is better

- **Iterator adapters everywhere.** Weir's `lines()` is a lending cursor, not an `Iterator`, so
  there is no `.enumerate()`: days 3, 6 and 7 count lines by hand. Rust writes day 4's `fits`, day
  1's `product` and day 5's `buttons` (`.map(…).collect::<Result<_, _>>()`) as one chain each.
- **Patterns.** Rust matches string literals in `match` arms (`"oct" => Oct`); Weir has slice
  patterns but no byte-string prefix pattern, so day 7 dispatches with `strip_prefix` chains, as
  both languages do for the rest of day 5.
- **Less ceremony for tests.** A Weir error type needs `impl Debug for T = DeriveDebug;` before a
  test can `expect` it; day 2 had stopped compiling for lack of one when std's `expect` began
  showing the error, and gets it in this change. `#[derive(Debug)]` in Rust is one line on the
  type. Exhaustive tests also outrun the interpreter's fuel limit (day 2's
  `part2_matches_greedy`), so the full suite is `weir test --native`; `cargo test` has no such
  split.
- **Small conveniences**: `self as u8` for an enum's index where Weir writes a `match`;
  `binary_search_by_key` for day 7's sorted insert where Weir walks the terms; a `[t] = …`
  slice pattern binding the one remaining term.
- **Maturity.** Error messages, IDE support and crates are Rust's to lose; Weir's checker
  diagnostics are good (each names its rule and a fix), but the language changes under the
  code, as day 2 shows.

### Lines of code

The totals are within 8% (887 against 958). Most of Rust's extra lines are `rustfmt` laying a
struct literal over several lines once it passes its small default width (`Point { x, y }`
literals in days 6 and 7, `BadMap::NotGround` in day 3); Weir's formatter keeps them on one.
Weir spends lines on what Rust derives (`impl Clone for Point = CopyClone;`,
`impl Eq for … = DeriveEq;`, one line each against one `#[derive(…)]`). The algorithms are the
same length in both.
