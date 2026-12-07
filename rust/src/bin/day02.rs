//! Day 2: Fulminating Farmland. <https://adventofcode.com/2026/day/2>
use std::{fmt, process::ExitCode};

/// The waypoint colours in the order they repeat.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Colour {
    R,
    O,
    Y,
    G,
    B,
    V,
}

use Colour::*;

impl Colour {
    /// The colour the waypoint byte `c` names, `None` for any other byte.
    fn parse(c: u8) -> Option<Colour> {
        match c {
            b'r' => Some(R),
            b'o' => Some(O),
            b'y' => Some(Y),
            b'g' => Some(G),
            b'b' => Some(B),
            b'v' => Some(V),
            _ => None,
        }
    }

    /// Its place in the repeating pattern, `r` at 0.
    fn index(self) -> u8 {
        self as u8
    }

    /// How far the next waypoint of colour `to` lies past one of this colour: never 0, since the
    /// robot must leave the waypoint it stands on.
    fn steps_to(self, to: Colour) -> u8 {
        let (a, t) = (self.index(), to.index());
        if a < t { t - a } else { t + 6 - a }
    }
}

/// What both parts need of the program, gathered in one pass over its bytes.
#[derive(Debug)]
struct Walk {
    /// How far the program as written takes the robot.
    distance: u64,
    len: u64,
    /// Bit `i` set for each colour of index `i` the program names.
    seen: u8,
}

/// A byte of the program that names no colour, and its place among the instructions.
#[derive(Debug)]
struct NotAColour {
    at: usize,
    byte: u8,
}

impl fmt::Display for NotAColour {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "not a waypoint colour: '{}' at {}",
            char::from(self.byte),
            self.at
        )
    }
}

fn walk(input: &str) -> Result<Walk, NotAColour> {
    let b = input.trim_ascii().as_bytes();
    let mut at = R;
    let mut distance = 0;
    let mut seen = 0;
    for (i, &byte) in b.iter().enumerate() {
        let c = Colour::parse(byte).ok_or(NotAColour { at: i, byte })?;
        distance += u64::from(at.steps_to(c));
        seen |= 1 << c.index();
        at = c;
    }
    Ok(Walk {
        distance,
        len: b.len() as u64,
        seen,
    })
}

/// The distance the robot travels from the first red waypoint.
fn part1(w: &Walk) -> u64 {
    w.distance
}

/// Greedy takes every waypoint of the colour it stands on (6 each), then the nearest colour
/// behind it, so it visits r, v, b, g, y, o in that order, skipping absent ones. Each arrival at
/// a new colour falls short of 6 by its gap, and the gaps add up to how far behind r the last
/// colour is: the lowest non-red one present.
fn part2(w: &Walk) -> u64 {
    let rest = w.seen & 0b111110;
    let short = if rest == 0 {
        0
    } else {
        6 - u64::from(rest.trailing_zeros())
    };
    w.len * 6 - short
}

fn main() -> ExitCode {
    aoc2026::solve(2, aoc2026::input(2), walk, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every colour, in the order the waypoints repeat.
    const COLOURS: [Colour; 6] = [R, O, Y, G, B, V];

    fn program(b: &str) -> Walk {
        walk(b).expect("a program")
    }

    #[test]
    fn part1_examples() {
        assert_eq!(part1(&program("obbvb")), 16);
        assert_eq!(part1(&program("roygbv")), 11);
        assert_eq!(part1(&program("vbgyor")), 30);
        assert_eq!(part1(&program("vvvvvv\n")), 35);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(part2(&program("rybryb")), 32);
        assert_eq!(part2(&program("vrvbvg")), 33);
        assert_eq!(part2(&program("groovyyoyo")), 55);
        assert_eq!(part2(&program("roygbvroygbvroygbv")), 103);
    }

    #[test]
    fn rejects_whitespace_inside() {
        let e = walk("ro g\n").unwrap_err();
        assert_eq!(e.at, 2);
        assert_eq!(e.byte, b' ');
    }

    /// The rule as the puzzle states it: before each move, the instruction left that goes
    /// furthest.
    fn greedy(p: &[u8]) -> u64 {
        let mut left = [0usize; 6];
        for &c in p {
            left[usize::from(Colour::parse(c).expect("a colour").index())] += 1;
        }
        let mut at = R;
        let mut total = 0;
        for _ in p {
            let (best, far) = COLOURS
                .iter()
                .filter(|to| left[usize::from(to.index())] > 0)
                .map(|&to| (to, at.steps_to(to)))
                .fold((R, 0), |b, c| if b.1 < c.1 { c } else { b });
            left[usize::from(best.index())] -= 1;
            total += u64::from(far);
            at = best;
        }
        total
    }

    /// Every program of up to five instructions, so the closed form is checked against the rule
    /// itself, not against the argument that only the colours present and the length matter.
    #[test]
    fn part2_matches_greedy() {
        let letters = b"roygbv";
        let mut p = Vec::new();
        let mut count = 1;
        for len in 1..6 {
            count *= 6;
            for n in 0..count {
                p.clear();
                let mut k = n;
                for _ in 0..len {
                    p.push(letters[k % 6]);
                    k /= 6;
                }
                let text = std::str::from_utf8(&p).unwrap();
                assert_eq!(part2(&program(text)), greedy(&p));
            }
        }
    }
}
