//! Day 8: Word Pass. <https://adventofcode.com/2026/day/8>
use std::{fmt, process::ExitCode};

/// What the new protocol adds to the password's start.
const LATER: u64 = 100_000_000_000_000;

/// The seed, and where the password lies in the string grown from it: `len` letters from letter
/// `start`, counting from 0.
#[derive(Debug)]
struct Pass {
    seed: Vec<u8>,
    start: u64,
    len: usize,
}

/// Why an input is no pass.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum BadPass {
    /// Not the lines `Seed: …`, `Password start: …` and `Password length: …`, the seed letters.
    Unreadable,
    /// A seed of fewer than two letters, which step 2 would copy past the end of.
    ShortSeed,
    /// A start of 0, where letters count from 1.
    NoLetterZero,
}

impl fmt::Display for BadPass {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Self::Unreadable => "no seed of letters, password start and length",
            Self::ShortSeed => "a seed needs two letters to grow from",
            Self::NoLetterZero => "letters count from 1",
        })
    }
}

/// The seed, start and length an input states.
fn fields(input: &str) -> Option<(&str, u64, usize)> {
    let mut lines = input.lines();
    let seed = lines.next()?.strip_prefix("Seed: ")?;
    let start = lines
        .next()?
        .strip_prefix("Password start: ")?
        .parse()
        .ok()?;
    let len = lines
        .next()?
        .strip_prefix("Password length: ")?
        .parse()
        .ok()?;
    lines.next().is_none().then_some((seed, start, len))
}

fn pass(input: &str) -> Result<Pass, BadPass> {
    let (seed, start, len) = fields(input).ok_or(BadPass::Unreadable)?;
    if !seed.bytes().all(|c| c.is_ascii_alphabetic()) {
        return Err(BadPass::Unreadable);
    }
    if seed.len() < 2 {
        return Err(BadPass::ShortSeed);
    }
    let start = start.checked_sub(1).ok_or(BadPass::NoLetterZero)?;
    Ok(Pass {
        seed: seed.into(),
        start,
        len,
    })
}

/// Writes letters `p..p + out.len()` of the string grown from `seed` to `out`, the last first
/// when `rev`. Step `n` appends the `n` letters from letter `n - 1` reversed, so its copy starts
/// `n(n - 1)/2` letters past the seed, and every letter past the seed repeats an earlier one: a
/// run of letters within one step's copy is an earlier run backwards.
fn fill(seed: &[u8], p: u64, out: &mut [u8], rev: bool) {
    let grown = seed.len() as u64;
    let mut done = 0;
    while done < out.len() {
        let at = p + done as u64;
        let left = out.len() - done;
        // Where the run of `m` letters from `at` goes.
        let dst = |m| if rev { left - m..left } else { done..done + m };
        if at < grown {
            let s = at as usize;
            let m = left.min(seed.len() - s);
            let dst = &mut out[dst(m)];
            dst.copy_from_slice(&seed[s..s + m]);
            if rev {
                dst.reverse();
            }
            done += m;
        } else {
            // Letter `at` is letter `k` of step `n`'s copy.
            let q = at - grown;
            let n = (8 * q + 1).isqrt().div_ceil(2);
            let k = q - n * (n - 1) / 2;
            let m = (n - k).min(left as u64) as usize;
            fill(seed, 2 * n - 1 - k - m as u64, &mut out[dst(m)], !rev);
            done += m;
        }
    }
}

/// The `t.len` letters from letter `start` of the string grown from `t`'s seed.
fn password(t: &Pass, start: u64) -> String {
    let mut out = vec![0; t.len];
    fill(&t.seed, start, &mut out, false);
    String::from_utf8(out).expect("a seed of letters grows letters")
}

fn part1(t: &Pass) -> String {
    password(t, t.start)
}

fn part2(t: &Pass) -> String {
    password(t, t.start + LATER)
}

fn main() -> ExitCode {
    aoc2026::solve(8, aoc2026::input(8), pass, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Seed: abcde\nPassword start: 60\nPassword length: 8\n";

    #[test]
    fn example() {
        let t = pass(EXAMPLE).expect("a pass");
        assert_eq!(part1(&t), "dceacbed");
        assert_eq!(part2(&t), "edebcaac");
    }

    /// Every window of the string grown step by step, across the steps' seams, read back by
    /// `fill`.
    #[test]
    fn matches_growing() {
        let mut s = b"xyz".to_vec();
        let mut n = 1;
        while s.len() < 120 {
            s.extend_from_within(n - 1..2 * n - 1);
            let end = s.len();
            s[end - n..].reverse();
            n += 1;
        }
        let t = Pass {
            seed: b"xyz".to_vec(),
            start: 0,
            len: 7,
        };
        for p in 0..s.len() - 7 {
            assert_eq!(password(&t, p as u64).as_bytes(), &s[p..p + 7]);
        }
    }

    #[test]
    fn rejects_bad_passes() {
        use BadPass::*;
        assert_eq!(
            pass("Seed: a\nPassword start: 3\nPassword length: 2\n").unwrap_err(),
            ShortSeed
        );
        assert_eq!(
            pass("Seed: ab\nPassword start: 0\nPassword length: 2").unwrap_err(),
            NoLetterZero
        );
        assert_eq!(
            pass("Seed: a1\nPassword start: 3\nPassword length: 2\n").unwrap_err(),
            Unreadable
        );
        assert_eq!(
            pass("Seed: ab\nPassword start: 3\n").unwrap_err(),
            Unreadable
        );
    }
}
