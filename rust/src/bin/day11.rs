//! Day 11: Sprawling Warehouse. <https://adventofcode.com/2026/day/11>
use std::{cmp::Ordering, fmt, mem, process::ExitCode};

/// The item number of the hard copy of pi.
const PI: i64 = 2026;

/// What an instruction makes of the accumulator.
#[derive(Clone, Copy, Debug)]
enum Op {
    /// `acc + k`
    Add(i64),
    /// `k - acc`
    SubFrom(i64),
}

/// Which accumulators an instruction changes.
#[derive(Clone, Copy, Debug)]
enum When {
    Always,
    Below(i64),
    Above(i64),
}

#[derive(Clone, Copy, Debug)]
struct Step {
    op: Op,
    when: When,
}

impl Step {
    fn apply(self, acc: i64) -> i64 {
        let runs = match self.when {
            When::Always => true,
            When::Below(y) => acc < y,
            When::Above(y) => y < acc,
        };
        if !runs {
            return acc;
        }
        match self.op {
            Op::Add(k) => acc + k,
            Op::SubFrom(k) => k - acc,
        }
    }
}

/// Why a line is no instruction; lines count from 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum BadProgram {
    NotAnInstruction(usize),
}

impl fmt::Display for BadProgram {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NotAnInstruction(line) => write!(f, "line {line} is no instruction"),
        }
    }
}

/// `acc = acc + K` or `acc = K - acc`, then ` if acc < Y` or ` if acc > Y` or nothing.
fn step(line: &str) -> Option<Step> {
    let body = line.strip_prefix("acc = ")?;
    let (op, when) = match body.split_once(" if acc ") {
        None => (body, When::Always),
        Some((op, cond)) => {
            let when = match cond.split_at_checked(2)? {
                ("< ", y) => When::Below(y.parse().ok()?),
                ("> ", y) => When::Above(y.parse().ok()?),
                _ => return None,
            };
            (op, when)
        }
    };
    let op = match op.strip_prefix("acc + ") {
        Some(k) => Op::Add(k.parse().ok()?),
        None => Op::SubFrom(op.strip_suffix(" - acc")?.parse().ok()?),
    };
    Some(Step { op, when })
}

fn program(input: &str) -> Result<Vec<Step>, BadProgram> {
    input
        .lines()
        .enumerate()
        .map(|(line, text)| step(text).ok_or(BadProgram::NotAnInstruction(line)))
        .collect()
}

fn run(p: &[Step], item: i64) -> i64 {
    p.iter().fold(item, |acc, s| s.apply(acc))
}

/// From `at` on, `d` more locations reach each value.
#[derive(Clone, Copy, Debug)]
struct Change {
    at: i64,
    d: i64,
}

/// How many locations reach each value: `base` below the first change, then each change's `d`
/// added from its `at` on. The changes ascend strictly by `at`, and none is 0.
struct Tally {
    base: i64,
    changes: Vec<Change>,
}

impl Tally {
    fn at(&self, y: i64) -> i64 {
        self.base
            + self
                .changes
                .iter()
                .take_while(|c| c.at <= y)
                .map(|c| c.d)
                .sum::<i64>()
    }
}

/// Splits the changes at `c` where the count just below `c` is not 0, so that each part counts 0
/// on the other's side: a change at `c` ends that count below, and the change at `c` above starts
/// it again. Answers how many changes count the values below `c`.
fn cut(ch: &mut Vec<Change>, base: i64, c: i64) -> usize {
    let j = ch.partition_point(|e| e.at < c);
    let v = base + ch[..j].iter().map(|e| e.d).sum::<i64>();
    if v == 0 {
        return j;
    }
    match ch.get_mut(j) {
        // A change at `c` already: of `-v`, it ends the count below as it is; else it starts the
        // count above with `v` more.
        Some(e) if e.at == c && e.d == -v => {}
        Some(e) if e.at == c => {
            e.d += v;
            ch.insert(j, Change { at: c, d: -v });
        }
        _ => {
            ch.splice(j..j, [Change { at: c, d: -v }, Change { at: c, d: v }]);
        }
    }
    j + 1
}

/// Moves the values `moved` counts by `op`, `base` the count below its first change; answers the
/// count below its first change after.
fn turn(op: Op, base: i64, moved: &mut [Change]) -> i64 {
    match op {
        Op::Add(k) => {
            moved.iter_mut().for_each(|c| c.at += k);
            base
        }
        // `k - x` turns the line over: a change at `x` lands at `k - x + 1` the other way, and
        // the count beyond the last change comes first.
        Op::SubFrom(k) => {
            let beyond = base + moved.iter().map(|c| c.d).sum::<i64>();
            moved.reverse();
            for c in moved {
                c.at = k - c.at + 1;
                c.d = -c.d;
            }
            beyond
        }
    }
}

/// The sum of `a` and `b` into `out`: two changes at one place add up, and go when they cancel.
fn merge(a: &[Change], b: &[Change], out: &mut Vec<Change>) {
    out.clear();
    let (mut i, mut j) = (0, 0);
    while let (Some(&x), Some(&y)) = (a.get(i), b.get(j)) {
        match x.at.cmp(&y.at) {
            Ordering::Less => {
                out.push(x);
                i += 1;
            }
            Ordering::Greater => {
                out.push(y);
                j += 1;
            }
            Ordering::Equal => {
                if x.d != -y.d {
                    out.push(Change {
                        at: x.at,
                        d: x.d + y.d,
                    });
                }
                i += 1;
                j += 1;
            }
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
}

/// How many locations the program takes to each value. Before the first step each value is one
/// location's; a step moves the counts of the values it changes onto the values it makes, so a
/// tally changes only at the edges of the instructions' conditions and where those edges move.
fn tally(p: &[Step]) -> Tally {
    let mut base = 1;
    let (mut ch, mut out) = (Vec::new(), Vec::new());
    for &s in p {
        // The changes below `j` count from `base`, the rest from 0; the step moves one part.
        let j = match s.when {
            When::Always => {
                base = turn(s.op, base, &mut ch);
                continue;
            }
            When::Below(y) => {
                let j = cut(&mut ch, base, y);
                base = turn(s.op, base, &mut ch[..j]);
                j
            }
            When::Above(y) => {
                let j = cut(&mut ch, base, y + 1);
                base += turn(s.op, 0, &mut ch[j..]);
                j
            }
        };
        // Each part is in order, so they need merging only when they overlap.
        if 0 < j && j < ch.len() && ch[j].at <= ch[j - 1].at {
            merge(&ch[..j], &ch[j..], &mut out);
            mem::swap(&mut ch, &mut out);
        }
    }
    Tally { base, changes: ch }
}

#[expect(clippy::ptr_arg, reason = "`solve` hands each part `&T`")]
fn part1(p: &Vec<Step>) -> i64 {
    run(p, PI)
}

#[expect(clippy::ptr_arg, reason = "`solve` hands each part `&T`")]
fn part2(p: &Vec<Step>) -> i64 {
    tally(p).at(PI)
}

fn main() -> ExitCode {
    aoc2026::solve(11, aoc2026::input(11), program, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn example() {
        let p = program(EXAMPLE).expect("a program");
        assert_eq!(part1(&p), 3545);
        assert_eq!(part2(&p), 40);
    }

    /// The tally of every value in `lo..hi` against running every location within `reach` of 0,
    /// which must hold each location that ends in `lo..hi`.
    fn agrees(doc: &str, lo: i64, hi: i64, reach: i64) {
        let p = program(doc).expect("a program");
        let mut seen = vec![0; (hi - lo) as usize];
        for x in -reach..reach {
            let y = run(&p, x);
            if (lo..hi).contains(&y) {
                seen[(y - lo) as usize] += 1;
            }
        }
        let t = tally(&p);
        for (y, &n) in (lo..hi).zip(&seen) {
            assert_eq!(t.at(y), n, "at {y}");
        }
    }

    #[test]
    fn tally_counts_every_location() {
        // The example's conditions lie within 2385 and its constants add up to less than 23000,
        // so a location past 31000 either way stays past every condition and ends past 5000.
        agrees(EXAMPLE, 0, 5000, 31000);
        // The last two steps cut where a change already is: the first where it ends the count
        // below, the second where it does not.
        let doc = "acc = acc + 10 if acc > 0
acc = acc + 3 if acc < 1
acc = 20 - acc if acc > 10
acc = acc + -2 if acc < 4
";
        agrees(doc, -50, 50, 100);
    }

    #[test]
    fn rejects_bad_lines() {
        use BadProgram::*;
        assert_eq!(
            program("acc = acc + 1\nacc = acc * 2\n").unwrap_err(),
            NotAnInstruction(1)
        );
        assert_eq!(
            program("acc = 3 - acc if acc = 2\n").unwrap_err(),
            NotAnInstruction(0)
        );
    }
}
