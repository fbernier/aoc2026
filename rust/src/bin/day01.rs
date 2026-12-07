//! Day 1: Dusty Shed. <https://adventofcode.com/2026/day/1>
use std::{convert::Infallible, process::ExitCode};

#[derive(Clone, Copy)]
struct Pick {
    count: u32,
    id: usize,
}

/// The three most and three least common IDs, each list in order from its extreme.
struct Extremes {
    most: [Pick; 3],
    least: [Pick; 3],
}

/// Takes `p` into `top` if it is more common than the third, keeping `top` in order.
fn offer_most(top: &mut [Pick; 3], p: Pick) {
    if p.count <= top[2].count {
        return;
    }
    top[2] = p;
    if top[1].count < top[2].count {
        top[2] = top[1];
        top[1] = p;
        if top[0].count < top[1].count {
            top[1] = top[0];
            top[0] = p;
        }
    }
}

/// Takes `p` into `low` if it is less common than the third, keeping `low` in order.
fn offer_least(low: &mut [Pick; 3], p: Pick) {
    if low[2].count <= p.count {
        return;
    }
    low[2] = p;
    if p.count < low[1].count {
        low[2] = low[1];
        low[1] = p;
        if p.count < low[0].count {
            low[1] = low[0];
            low[0] = p;
        }
    }
}

/// Counts each ID in a table indexed by the ID itself, which grows to the largest one seen, then
/// picks the extremes in one pass over it: no hashing, no list of IDs, no sort.
fn extremes(input: &str) -> Result<Extremes, Infallible> {
    let mut counts: Vec<u32> = Vec::new();
    let mut tally = |id: usize| {
        if counts.len() <= id {
            counts.resize(id + 1, 0);
        }
        counts[id] += 1;
    };
    let mut id = None;
    for c in input.bytes() {
        if c.is_ascii_digit() {
            id = Some(id.unwrap_or(0) * 10 + usize::from(c - b'0'));
        } else if let Some(n) = id.take() {
            tally(n);
        }
    }
    if let Some(n) = id {
        tally(n);
    }
    let none = Pick { count: 0, id: 0 };
    let all = Pick {
        count: u32::MAX,
        id: 0,
    };
    let mut e = Extremes {
        most: [none; 3],
        least: [all; 3],
    };
    for (id, &count) in counts.iter().enumerate().filter(|(_, c)| **c != 0) {
        let p = Pick { count, id };
        offer_most(&mut e.most, p);
        offer_least(&mut e.least, p);
    }
    Ok(e)
}

fn product(ps: &[Pick; 3]) -> usize {
    ps.iter().map(|p| p.id).product()
}

/// The product of the three IDs that appear most often.
fn part1(e: &Extremes) -> usize {
    product(&e.most)
}

/// The product of the three IDs that appear least often.
fn part2(e: &Extremes) -> usize {
    product(&e.least)
}

fn main() -> ExitCode {
    aoc2026::solve(1, aoc2026::input(1), extremes, part1, part2)
}
