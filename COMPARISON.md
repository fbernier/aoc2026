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
over 10 runs divided by the rounds. The CPU is hybrid (Core Ultra X7 358H: performance,
efficiency and low-power cores), and a run the scheduler puts on an efficiency core is up to
1.8× slower, so the table is `taskset -c 2 ./compare.sh`, pinned to a performance core, with the
power profile at `performance`; two such runs agree within 5%. LOC counts code lines (no blanks
or comments) up to the end of `main`, then the tests after it in parentheses. Both are formatted
by their tools: `weir fmt` and `rustfmt` with its defaults.

| day | Weir µs/solve | Rust µs/solve | Rust/Weir | Weir LOC (+tests) | Rust LOC (+tests) |
|---|---:|---:|---:|---:|---:|
| 1 | 4.80 | 10.65 | 2.22× | 80 (+0) | 85 (+0) |
| 2 | 0.88 | 0.99 | 1.12× | 86 (+62) | 84 (+66) |
| 3 | 1086.68 | 1144.38 | 1.05× | 108 (+87) | 112 (+112) |
| 4 | 236.45 | 235.15 | 0.99× | 73 (+53) | 68 (+61) |
| 5 | 413.48 | 670.42 | 1.62× | 156 (+26) | 159 (+30) |
| 6 | 27.76 | 37.34 | 1.35× | 185 (+51) | 229 (+59) |
| 7 | 124.18 | 154.45 | 1.24× | 206 (+35) | 221 (+46) |
| 8 | 0.37 | 0.38 | 1.03× | 87 (+28) | 93 (+50) |
| 9 | 682.10 | 580.43 | 0.85× | 216 (+26) | 222 (+31) |
| 10 | 10401.29 | 9292.93 | 0.89× | 410 (+78) | 437 (+79) |
| 11 | 17.53 | 16.02 | 0.91× | 193 (+33) | 195 (+59) |
| 12 | 12772.28 | 9916.33 | 0.78× | 236 (+122) | 254 (+136) |
| **all** | | | | **2036 (+601)** | **2159 (+729)** |

`./compare.sh 10` measures one day, `-t 1` gives each run a second instead of 0.3. Whole
programs: a Weir binary is 142–188 KB, a stripped Rust one 347–394 KB. Day 7 runs end to end,
startup and file read included, in 556 µs against Rust's 609 µs.

## Where the time goes, day by day

`perf record` on each harness says which side wins where.

- **Day 1** (count IDs in a table, keep the top and bottom three): one inlined byte loop on both
  sides. Rust keeps the number being read as an `Option<usize>`; Weir keeps a flag beside it.
  Not traced further.
- **Day 2** (one pass over colour bytes): the same loop, about a microsecond either way; at this
  size the 13% gap is the harness's formatting as much as the loop. Not traced further.
- **Day 3** (squares among trees, bit-grid lookups): identical work and identical time. No
  parsing or allocation in the hot loop, so the two backends meet.
- **Day 4** (shortest period of barcodes with wildcards): Rust's `fits` is an iterator chain
  (`step_by`, `filter`, `Option::get_or_insert`), Weir's a `while` loop; within 3%.
- **Day 5** (search over a microwave's display values): the widest gap traced. 44% of Rust's
  time is `Digits::of`, a hand-written digit split that divides by 10 for every digit, because
  Rust's std has no public "decimal digits into a buffer" (the `itoa` crate fills that gap).
  Weir's std has one, `std::bytes::decimal_tail`, and the Weir code uses it. Rust's `HashSet`
  also hashes with SipHash where Weir's uses rapidhash, though that costs less here than the
  digits.
- **Day 6** (unfold a wired grid): 25% of Rust's time is `memchr`, one call per short line from
  `str::lines`. Weir's `lines()` cursor keeps each 64-byte block's newline mask from line to
  line, so a block of short lines is scanned once.
- **Day 7** (exact linear elimination over location equations): Rust's `str::split_once(&str)`
  sets up a substring searcher on every call (`StrSearcher::new` plus `memchr`, 25% of its
  profile), where Weir's `split_once_str` runs its vectorised byte scan (7.5%). Interning names
  costs both about the same, SipHash against rapidhash. The elimination itself is within a few
  percent.
- **Day 8** (read a window of a string that grows by reversed copies of itself, at letter
  10¹⁴): no string is grown. A run of letters inside step `n`'s copy is an earlier run
  backwards, so `fill` maps the 16-letter window down to the seed in about six levels, `n` from
  an integer square root each time. Parsing is 0.035 µs on both sides; `fill` is 77% of Weir's
  profile and 80% of Rust's, and a third of Weir's `fill` is std's `isqrt`, a bit-by-bit loop of
  up to 32 rounds, where Rust's `u64::isqrt` starts from a table and takes a few divisions. The
  passwords alone take 0.351 µs in Weir against 0.334 µs in Rust; Rust's `format!` of the two
  answers costs 0.03 µs, Weir's `f"…"` next to nothing, which turns the total round. On an
  efficiency core the loop weighs more: the passwords took 0.65 µs against 0.55 µs there.
- **Day 9** (deduce damaged traces on a grid where each trace connects two sides; part 2 the one
  loop through them all): no search. The rule of two, and in part 2 a rule that no connection
  may close a loop early, checked on the ends of each path as it grows, settle every tile of
  the input and of the examples. Reading the board with part 1's deduction takes 302 µs in Weir
  and 300 µs in Rust; part 2 takes 345 µs against 234 µs, and that is the whole gap. In Weir's
  profile `Circuit::join`, random reads of the path-end table, is 23% (Rust's 21%), and
  `Board::beside` 6.6% as a call of its own, where Rust inlines it. Ringing the board with
  obstructions, so that a neighbour is an offset instead of a division of the tile index and
  four edge tests, took 38 µs off Weir and 119 µs off Rust.
- **Day 10** (bring robots in mazes to shelters; part 1 one robot per instruction, part 2 every
  robot at once, each moving unless walled): part 1 is the best matching of robots to shelters
  by maze distance, the Hungarian algorithm over one breadth-first search per robot. Part 2 is a
  search over where all the robots stand; a breadth-first one took 66 s, most of it the 170
  million places of the twelve-robot region. A* with a bucket per bound, bounded by the most any
  two robots need together (a table per pair, searched back from the shelters), expands 1,739
  places across the four regions of three robots or more (`AOC_LOG=debug ./day10` prints each
  region's count). The region of two robots in 1,100-tile mazes has no use for its pair table,
  which is the whole space; bounded by each robot alone, its search expands 143,858 places of
  1.27 million, kept in a flat table where a hash map took 45% longer. Which table and which
  bound is chosen once per region: in Weir by installing handlers of two effects, `Visited` and
  `Bound`, around one `search`, in Rust by calling one `search` generic over two traits. Both
  compile one instance per choice, and against the first version, which matched on an enum of
  the two tables for every place reached, that took Weir from 10.9 ms to 10.4 and Rust from 10.0
  to 9.3 (both measured back to back, `-t 1`). The two-robot region is about 70% of either. The
  gap that remains is mostly one std routine: 9.4% of Weir's profile is `Buf::resize` filling
  the 5 MB table, which clones and pushes each element, where Rust's `vec![NEVER; n]` is a
  vectorised fill.
- **Day 11** (an accumulator program of `acc + K` and `K - acc` steps, some only when
  `acc < Y` or `acc > Y`; part 2 counts every integer the program takes to 2026, about
  1.76·10¹⁴ of them): no search. How many locations reach each value is a step function, kept
  as its jumps, and a step moves the jumps of the values it changes, shifted, or turned over and
  reversed by `K - acc`. A step therefore adds at most two jumps, at the edge of its condition;
  the input never holds more than about 100, and the 171 steps take 17 µs. The first version
  merged the moved and the kept jumps at every step (38 µs against Rust's 31). Then the 80
  unconditional steps moved everything in place, and a conditional step merged only when the two
  parts overlap, which 50 of the 91 do. That made 21 µs against 20. Next, each part
  was kept strictly ascending with no zero jump, so a merge adds up only across the two parts
  and copies the tails whole: Weir 17 µs, Rust 20.6. The last change was Rust's alone: its
  `turn` added each jump into `beyond` in the loop that rewrote it, and LLVM kept `beyond` on
  the stack, a store-to-load chain that was 16.6% of its profile. Summing first
  (`iter().map(…).sum()`) and rewriting after took Rust to 16 µs. The same split made Weir 1.5%
  slower, so Weir keeps one loop. Per solve, parsing with part 1 takes 28k cycles in Weir
  against Rust's 23.6k, and the tally about 48k against 44k.
- **Day 12** (cross a workshop of rooms that recursively deploy rooms, eight expansions deep, then
  become 19×19 mazes: 19¹⁰ tiles a side; the second star is given for the other 23): no tile is
  visited. A block, whether a tile, a room or a room deployed recursively, is the 4×4 table of
  steps between the doors in the middles of its sides, and each level's tables come from the level
  below by a Dijkstra search over the 19×19 parts' 1,444 doors: three searches per block (from the
  top, right and bottom doors; the tables are symmetric), 325 blocks in all, the last only left to
  right. Mundane rooms are the same computation one level down, over two blocks, a wall and a
  floor. Only the middle doors matter because in the input every other door on a block's outer
  rooms leads nowhere inside them, at every level; the example's blocks are not sealed so, yet a
  search of every tile agrees with the tables (the tests do it after zero and one expansion; a
  search of the whole room graph agreed through four on the example and two on the input). A table
  of the door each door faces, with a door on the block's edge facing itself so that stepping
  through it betters nothing, took Weir from 16.0 ms to 14.9; not entering a door that leads
  nowhere in its part, from 14.9 to 13.0; the two together took Rust from 11.7 to 9.9. Both use
  their std's binary heap over keys packing steps over door, `steps << bits | door`, built with a
  trapping `*` so a key too far to pack traps. The searches are branch-bound: 1.3 million branch
  misses per solve in Weir, 1.0 million in Rust, at 49M cycles against 38M and 98M instructions
  against 66M. Weir's `BinaryHeap` sifts by swaps where Rust's moves a hole, but a hand-written
  hole heap in Weir ran in the same time, and a radix heap (buckets by the highest bit in which a
  key's steps differ from the last taken) took 16.5 ms, so the std heap stays: the gap is spread
  over the loop, its `Buf` bounds checks among it.

The pattern: wherever the time is a tight loop over plain data (days 2–4), the two are within
15%; wherever it is std's text and hashing (days 5–7), Weir's std is tuned for this kind of
input and Rust's defaults are not. Rust closes most of that gap with crates (`ahash` or
`rustc-hash`, `itoa`, `memchr::memmem`), which these std-only versions do not use. Day 8's one
std call that matters is arithmetic, and there Rust's std is the tuned one, by 5%. Day 9 is
plain data, yet Rust is 15% ahead, all of it in part 2's path joining; day 10's 11% is mostly
Weir's `Buf::resize`. Day 11 is plain data too, within 9%, after each side took the loop form
its compiler does best with. Day 12 is plain data and a heap, and Rust is 22% ahead, spread
over a search loop that mispredicts a third more branches in Weir.

## What reads differently

### Where Weir is better

- **Rows say what a function does.** `fn part2(m: &Map) -> Point with Alloc, Panic` states that it
  allocates and may panic; a Rust signature says neither. `main` picks the handlers
  (`with Blocking { input(…) }`), so a parser never names a file system.
- **Failure is an effect.** Days 6 and 9 throw where a step cannot go on: `wire`, `connect`,
  `join` and `settle` have `Throw<BadManual>` or `Throw<NoLoop>` in their rows and answer
  nothing, so each call reads as a statement (`c.join(i, j, &mut todo)`), and the one caller
  that wants a value turns it back with `catch` (day 6's `grid`, day 9's `part2`). The Rust
  counterpart is `Result<(), NoLoop>`, with a `?` on every call and an `Ok(())` at every exit.
- **Logging is std's, and the caller picks the sink.** A part may report through `std::log`'s
  `Log` (day 10's search logs what each region took); `main` installs `ToStderr` at the level
  `AOC_LOG` names, the benchmark harness and the tests `Discard`. Rust's std has no logging
  facade (that is the `log` crate), so the Rust versions report nothing. Day 10's choice of
  table and bound is a pair of effects in Weir and a pair of traits in Rust, and the two read
  alike: both are compiled once per choice, and Weir's `search` calls `improve(t, g)` where
  Rust's takes `best` and `bound` as parameters.
- **Indexes are proved, not checked.** `for i in 0..b.len()` makes `b[i]` free of a bounds test,
  and a helper's `ensures` carries a range to its callers (day 2's
  `steps_to … ensures 1 <= result, result <= 6`). Rust checks at run time and leaves LLVM to
  remove what it can.
- **Overflow traps in every build.** Rust needs `overflow-checks = true` in the release profile
  to do the same.
- **Bytes are first class.** Input is `&[u8]`, and its helpers (`lines`, `split_once_str`,
  `strip_prefix`, `parse_int`, `trim`) are vectorised. The Rust versions work on `&str` and
  reach for `as_bytes()` where a byte loop is wanted.
- **Constants fit every target.** Day 8's `const LATER: usize = 100000000000000` is
  `R-Comptime` on every host: a compile-time `usize` must fit 32 bits, so positions are `u64`
  from the start. Rust's `overflowing_literals` rejects the same constant only when building for
  a 32-bit target, so a 64-bit build never learns of it.
- **Shift widths are proved.** Day 9's `side(k)` is `0x11 << k` under `requires k < 4`, which
  each caller's `for k in 0..4u8` proves, so the shift carries no check; Rust's
  `overflow-checks` tests it at run time.
- **Seeded randomness in std.** Day 3's randomised test uses `std::rand::Xoshiro`; the Rust test
  carries its own SplitMix64, since std has no seeded generator.
- **Conversions name what they do.** Day 10's Weir widens with `usize::from(c)` of a `u32` and
  narrows with `wrap::<…>()` five times, each where the value is known to fit; its Rust writes
  `as` 19 times, which reads the same whether it widens or cuts.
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
- **Lines are kept, ranges are named.** Both copy day 8's seed run with `copy_from_slice` and
  turn it with `reverse()`; Rust picks which `&mut` range to write by a closure, where Weir
  computes the range's start in each branch. Rust's `lines()` is an `Iterator`, so day 8's
  parser pulls three lines with `next()?` and keeps each; Weir's lending cursor ends a line at
  the next pull, so its parser cuts the input with two `split_once(b'\n')` instead.
- **Owned values come apart freely.** Day 9's Rust hands back `c.board` from an owned
  `Circuit`; Weir refuses a move out of a field (`W-Move`) and takes the struct apart with
  `let Circuit { board, made, tiles, .. } = c;`. Rust also loops over a small array
  (`for k in [1, 2]`), where Weir counts sides with a range, `1..3u8` or `0..4u8`, whose bound
  proves `side(k)`'s `requires k < 4` (an array's elements carry no such fact), and walks the
  board's rows with `chunks_exact(…).enumerate()` where Weir computes each index.
  Day 10's Rust iterates `self.around(i)` by value; Weir iterates an array only by reference,
  `self.around(i).iter().copied()`. Its Rust views each tile's four moves as an array with
  `as_chunks::<4>()`, and walks robots, tiles and moves together with `zip` in the search's
  inner loop, where Weir indexes three buffers by `i`. A multi-line test map is a `&str` in
  Rust; Weir's byte strings are one line, so the example is a `Str` read through `as_bytes()`.
- **Swapping and merging.** Day 11 swaps two buffers each step: `mem::swap(&mut ch, &mut out)`
  in Rust, three moves through a spare local in Weir, which has no `swap` of two places. Its
  Rust merges two runs with `while let (Some(&x), Some(&y)) = (a.get(i), b.get(j))` and a
  `match` on `x.at.cmp(&y.at)`, and cuts the tally with `splice` and a guarded `get_mut`. A Weir
  slice's `get` answers an `Option<&T>` too, but that loop measured 4–12% slower on the day, so Weir
  keeps an index loop with `if`/`else if`, and two `insert`s.
- **Patterns that bind.** Day 12's Rust reads a room's name with one pattern,
  `let Some(&[name, b'"', b':']) = line.strip_prefix(b"Room \"")`; Weir strips the prefix with
  `?? return …`, then matches `[name, b'"', b':']` on what is left. A heap entry is
  `Reverse(key)` in a Rust pattern and `Reverse { _0: key }` in Weir's. Rust cuts the diagrams
  into rooms with `chunks_exact(area)`; Weir's `for … in v.chunks_exact(n)` takes only a literal
  length, so it slices `[r * area..(r + 1) * area]`.
  `#[derive(Debug)]` covers a `[[u64; 4]; 4]` field, where `DeriveDebug` has no canonical
  `Debug` for an array of 16 (`R-Reflect`), so day 12's table type has none. A struct cannot be
  named `Queue`, a built-in type name.
- **Borrowing through a callback.** The shared runner gained `solve_one`, and both runners now
  share a helper that parses or prints why not. Rust's helper names the input's lifetime,
  `parse: impl Fn(&'s str) -> Result<T, E>`; Weir's first draft took the owned input and
  answered the parsed `T`, which `R-Escape` refused, as a `T` may borrow the input unless
  declared `owned`, so the helper takes the bytes as `&[u8]` and the caller keeps them.
- **Maturity.** Error messages, IDE support and crates are Rust's to lose; Weir's checker
  diagnostics are good (each names its rule and a fix), but the language changes under the
  code, as day 2 shows, and day 9 began by re-blessing `aoc.iface` after a compiler rebuild.
  Day 10's handlers met two rules with no Rust counterpart, each named by its error: an
  operation whose handler may allocate is declared `fallible`, and a handler field written by
  index is declared `mut` while one written through a method call is not.

### Lines of code

The totals are within 6% (2036 against 2159). Most of Rust's extra lines are `rustfmt` laying a
struct literal over several lines once it passes its small default width (`Point { x, y }`
literals in days 6 and 7, `BadMap::NotGround` in day 3); Weir's formatter keeps them on one.
Weir spends lines on what Rust derives (`impl Clone for Point = CopyClone;`,
`impl Eq for … = DeriveEq;`, one line each against one `#[derive(…)]`). The algorithms are the
same length in both.
