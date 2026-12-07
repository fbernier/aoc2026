//! Day 5: Rhythmic Factory. <https://adventofcode.com/2026/day/5>
use std::{collections::HashSet, fmt, process::ExitCode};

/// A button of the fancy microwave.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Button {
    /// Appends the number's digits; on a display of 0, shows the number instead.
    Append(u64),
    Times(u64),
    /// Divides, rounding down; never by 0.
    Over(u64),
    /// Replaces every occurrence of the first number's digits with the second's, left to right.
    Replace(u64, u64),
    /// Shows the digits of the octal representation, read as decimal.
    Oct,
    /// Drops the last digit.
    Backspace,
}

use Button::*;

impl Button {
    /// What the display shows after this button is pressed on `v`, or `None` when that would
    /// not fit a `u64`.
    fn press(self, v: u64) -> Option<u64> {
        match self {
            Append(a) => {
                if v == 0 {
                    Some(a)
                } else {
                    extend(v, Digits::of(a).as_slice())
                }
            }
            Times(a) => v.checked_mul(a),
            Over(a) => v.checked_div(a),
            Replace(a, b) => replace(v, a, b),
            Oct => oct(v),
            Backspace => Some(v / 10),
        }
    }
}

/// The decimal digits of a `u64`, on the stack: `d[k..]`.
struct Digits {
    d: [u8; 20],
    k: usize,
}

impl Digits {
    fn of(mut v: u64) -> Digits {
        let mut d = [0; 20];
        let mut k = d.len();
        loop {
            k -= 1;
            d[k] = (v % 10) as u8;
            v /= 10;
            if v == 0 {
                return Digits { d, k };
            }
        }
    }

    fn as_slice(&self) -> &[u8] {
        &self.d[self.k..]
    }
}

/// `r`'s digits followed by `digits`.
fn extend(r: u64, digits: &[u8]) -> Option<u64> {
    digits
        .iter()
        .try_fold(r, |r, &d| r.checked_mul(10)?.checked_add(u64::from(d)))
}

/// `v`'s digits with every occurrence of `a`'s replaced by `b`'s, scanning left to right.
fn replace(v: u64, a: u64, b: u64) -> Option<u64> {
    let (dv, da, db) = (Digits::of(v), Digits::of(a), Digits::of(b));
    let (mut rest, from, to) = (dv.as_slice(), da.as_slice(), db.as_slice());
    let mut r = 0;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix(from) {
            r = extend(r, to)?;
            rest = after;
        } else {
            r = extend(r, &rest[..1])?;
            rest = &rest[1..];
        }
    }
    Some(r)
}

/// `v`'s octal digits, read as a decimal number.
fn oct(v: u64) -> Option<u64> {
    let (mut r, mut place, mut rest) = (0u64, 1u64, v);
    while rest > 0 {
        r = r.checked_add((rest % 8).checked_mul(place)?)?;
        rest /= 8;
        if rest > 0 {
            place = place.checked_mul(10)?;
        }
    }
    Some(r)
}

/// A word of the input that names no button, numbered from 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct BadButton {
    at: usize,
}

impl fmt::Display for BadButton {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "button {} is not one the microwave has", self.at)
    }
}

/// The button a bracketed word such as `[*7]`, `[1->9]` or `[oct]` names.
fn button(word: &str) -> Option<Button> {
    let inner = word.strip_prefix('[')?.strip_suffix(']')?;
    Some(match inner {
        "oct" => Oct,
        "bksp" => Backspace,
        _ => {
            if let Some(a) = inner.strip_prefix('*') {
                Times(a.parse().ok()?)
            } else if let Some(a) = inner.strip_prefix('/') {
                Over(a.parse().ok().filter(|&d| d != 0)?)
            } else if let Some((a, b)) = inner.split_once("->") {
                Replace(a.parse().ok()?, b.parse().ok()?)
            } else {
                Append(inner.parse().ok()?)
            }
        }
    })
}

fn buttons(input: &str) -> Result<Vec<Button>, BadButton> {
    input
        .trim_ascii()
        .split(' ')
        .enumerate()
        .map(|(at, word)| button(word).ok_or(BadButton { at }))
        .collect()
}

/// Every value the display shows after at most `presses` presses from 0. A value first seen
/// after `n` presses is pressed on from there, which reaches everything a later sighting would.
fn reachable(buttons: &[Button], presses: usize) -> HashSet<u64> {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    for _ in 0..presses {
        let mut next = Vec::new();
        for &v in &frontier {
            for b in buttons {
                let w = b.press(v).expect("a value outgrew u64");
                if seen.insert(w) {
                    next.push(w);
                }
            }
        }
        frontier = next;
    }
    seen
}

#[expect(clippy::ptr_arg, reason = "`solve` hands each part `&T`")]
fn part1(buttons: &Vec<Button>) -> u64 {
    reachable(buttons, 3).iter().sum()
}

/// The most the four-digit display can show.
const MAX_SHOWN: u64 = 9999;

/// Every value reachable by any number of presses, where a press that would need a fifth digit
/// does nothing: a search over the display's 10,000 states, each pressed on once.
fn part2(buttons: &Vec<Button>) -> u64 {
    let mut seen = [false; MAX_SHOWN as usize + 1];
    seen[0] = true;
    let mut todo = vec![0];
    let mut total = 0;
    while let Some(v) = todo.pop() {
        total += v;
        for b in buttons {
            let Some(w) = b.press(v).filter(|&w| w <= MAX_SHOWN) else {
                continue;
            };
            if !std::mem::replace(&mut seen[w as usize], true) {
                todo.push(w);
            }
        }
    }
    total
}

fn main() -> ExitCode {
    aoc2026::solve(5, aoc2026::input(5), buttons, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]\n";

    #[test]
    fn example_buttons_press() {
        assert_eq!(Append(3).press(0), Some(3));
        assert_eq!(Append(3).press(3), Some(33));
        assert_eq!(Times(11).press(123), Some(1353));
        assert_eq!(Over(7).press(118), Some(16));
        assert_eq!(Replace(1, 8).press(101), Some(808));
        assert_eq!(Replace(0, 8).press(0), Some(8));
        assert_eq!(Oct.press(123), Some(173));
        assert_eq!(Oct.press(173), Some(255));
        assert_eq!(Backspace.press(26), Some(2));
        assert_eq!(Backspace.press(2), Some(0));
        assert_eq!(Backspace.press(0), Some(0));
    }

    #[test]
    fn example_sums() {
        let b = buttons(EXAMPLE).expect("buttons");
        assert_eq!(part1(&b), 4268);
        assert_eq!(part2(&b), 35332647);
    }

    #[test]
    fn rejects_unknown_buttons() {
        assert_eq!(buttons("[9] [sqrt]").unwrap_err(), BadButton { at: 1 });
        assert_eq!(buttons("[9] [/0]").unwrap_err(), BadButton { at: 1 });
    }
}
