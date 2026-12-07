//! Day 6: Obscured Airfield. <https://adventofcode.com/2026/day/6>
use std::{
    fmt,
    ops::{Add, Sub},
    process::ExitCode,
};

/// A light as the manual wires it: the IDs of its neighbours are `to[..n]`, at most the four a
/// grid gives it, and `placed` says whether the unfolding has laid it down.
#[derive(Clone, Copy)]
struct Light {
    to: [u16; 4],
    n: u8,
    placed: bool,
}

impl Light {
    /// What stands at an ID the manual never names.
    const NONE: Light = Light {
        to: [0; 4],
        n: 0,
        placed: false,
    };

    /// Wires this light to light `id`, unless it has four wires already.
    fn wire(&mut self, id: u16) -> Option<()> {
        *self.to.get_mut(usize::from(self.n))? = id;
        self.n += 1;
        Some(())
    }

    /// Whether a wire runs from this light to light `id`.
    fn wired(&self, id: u16) -> bool {
        self.to[..usize::from(self.n)].contains(&id)
    }
}

/// A column and a row, or the step from one such place to another.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Point {
    x: i64,
    y: i64,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

impl Add for Point {
    type Output = Point;

    fn add(self, o: Point) -> Point {
        Point {
            x: self.x + o.x,
            y: self.y + o.y,
        }
    }
}

impl Sub for Point {
    type Output = Point;

    fn sub(self, o: Point) -> Point {
        Point {
            x: self.x - o.x,
            y: self.y - o.y,
        }
    }
}

/// The lights unfolded: column `x` of row `y` holds light `ids[y * side + x]`. Every light is
/// there once, wired to the lights beside, above and below it and to no other, and `side` is
/// odd, so the grid has a middle.
#[derive(Debug)]
struct Grid {
    side: usize,
    ids: Vec<u16>,
}

impl Grid {
    /// The column and row of light `id`.
    fn find(&self, id: u16) -> Option<Point> {
        let i = self.ids.iter().position(|&v| v == id)?;
        Some(Point {
            x: i64::try_from(i % self.side).ok()?,
            y: i64::try_from(i / self.side).ok()?,
        })
    }
}

/// Why a manual unfolds into no grid; lines count from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BadManual {
    /// A line that is not a light's ID, a dash and the IDs of the lights it is wired to.
    NotWires(usize),
    /// Wires that form no square grid with a middle.
    NotASquare,
}

impl fmt::Display for BadManual {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NotWires(line) => {
                write!(
                    f,
                    "line {line} is not a light, a dash and the lights wired to it"
                )
            }
            Self::NotASquare => f.write_str("the wires form no square grid with a middle"),
        }
    }
}

/// Wires lights `a` and `b` to each other in the table of lights by ID, grown to hold both.
fn connect(lights: &mut Vec<Light>, a: u16, b: u16) -> Option<()> {
    let top = usize::from(a.max(b));
    if lights.len() <= top {
        lights.resize(top + 1, Light::NONE);
    }
    lights[usize::from(a)].wire(b)?;
    lights[usize::from(b)].wire(a)
}

/// The light wired to light `from` that is not placed yet and has at most `most` wires.
fn onward(lights: &[Light], from: usize, most: u8) -> Option<usize> {
    let l = &lights[from];
    l.to[..usize::from(l.n)]
        .iter()
        .map(|&v| usize::from(v))
        .find(|&v| !lights[v].placed && lights[v].n <= most)
}

/// Lays the lights down row by row from a corner, a light with two wires, or answers `None`
/// when the wires are not those of a square grid with a middle.
fn unfold(mut lights: Vec<Light>) -> Option<Grid> {
    let ends: usize = lights.iter().map(|l| usize::from(l.n)).sum();
    let mut ids = Vec::new();
    // The top row runs along the rim, whose lights have fewer than four wires, to the next
    // corner.
    let mut v = lights.iter().position(|l| l.n == 2)?;
    loop {
        lights[v].placed = true;
        ids.push(u16::try_from(v).ok()?);
        if ids.len() > 1 && lights[v].n == 2 {
            break;
        }
        v = onward(&lights, v, 3)?;
    }
    let side = ids.len();
    // The `side` rows and `side` columns of a grid hold `side - 1` wires each, of two ends. With
    // that many ends in all, each light below found along a wire and tested for one to the light
    // on its left, no wire lies elsewhere.
    if side % 2 == 0 || ends != 4 * side * (side - 1) {
        return None;
    }
    ids.reserve(side * side - side);
    // Below a light is the one light wired to it that is not placed: those above it and beside
    // it are.
    for i in side..side * side {
        let v = onward(&lights, usize::from(ids[i - side]), 4)?;
        if i % side != 0 && !lights[v].wired(ids[i - 1]) {
            return None;
        }
        lights[v].placed = true;
        ids.push(u16::try_from(v).ok()?);
    }
    Some(Grid { side, ids })
}

/// The ID written at `line[at..]`, and the index past its digits.
fn id(line: &[u8], at: usize) -> Option<(u16, usize)> {
    let mut n = 0u16;
    let mut end = at;
    while let Some(d) = line.get(end).filter(|c| c.is_ascii_digit()) {
        n = n.checked_mul(10)?.checked_add(u16::from(d - b'0'))?;
        end += 1;
    }
    (at < end).then_some((n, end))
}

fn grid(input: &str) -> Result<Grid, BadManual> {
    let mut lights = Vec::new();
    for (number, line) in input.lines().enumerate() {
        let line = line.as_bytes();
        let bad = BadManual::NotWires(number);
        let (a, mut at) = id(line, 0).ok_or(bad)?;
        if line.get(at) != Some(&b'-') {
            return Err(bad);
        }
        loop {
            let (b, end) = id(line, at + 1).ok_or(bad)?;
            connect(&mut lights, a, b).ok_or(BadManual::NotASquare)?;
            match line.get(end) {
                None => break,
                Some(b',') => at = end,
                Some(_) => return Err(bad),
            }
        }
    }
    unfold(lights).ok_or(BadManual::NotASquare)
}

/// The light in the middle of the grid.
fn part1(g: &Grid) -> u16 {
    g.ids[g.ids.len() / 2]
}

/// A way to lay the grid down: where a step along a row and a step down a column lead.
#[derive(Clone, Copy)]
struct Turn {
    across: Point,
    down: Point,
}

impl Turn {
    /// Where the step `d` of the grid leads.
    fn of(self, d: Point) -> Point {
        Point {
            x: d.x * self.across.x + d.y * self.down.x,
            y: d.x * self.across.y + d.y * self.down.y,
        }
    }
}

/// The four quarter turns, then the four of the grid flipped.
const TURNS: [Turn; 8] = [
    Turn {
        across: Point { x: 1, y: 0 },
        down: Point { x: 0, y: 1 },
    },
    Turn {
        across: Point { x: 0, y: 1 },
        down: Point { x: -1, y: 0 },
    },
    Turn {
        across: Point { x: -1, y: 0 },
        down: Point { x: 0, y: -1 },
    },
    Turn {
        across: Point { x: 0, y: -1 },
        down: Point { x: 1, y: 0 },
    },
    Turn {
        across: Point { x: -1, y: 0 },
        down: Point { x: 0, y: 1 },
    },
    Turn {
        across: Point { x: 0, y: 1 },
        down: Point { x: 1, y: 0 },
    },
    Turn {
        across: Point { x: 1, y: 0 },
        down: Point { x: 0, y: -1 },
    },
    Turn {
        across: Point { x: 0, y: -1 },
        down: Point { x: -1, y: 0 },
    },
];

/// Where light `id` lies once lights 1, 2 and 3 lie at `pins`: nowhere when the grid lacks one
/// of the four, or when no turn or flip of it puts the three there.
fn locate(g: &Grid, pins: &[Point; 3], id: u16) -> Option<Point> {
    let from = g.find(1)?;
    let to2 = g.find(2)? - from;
    let to3 = g.find(3)? - from;
    let to = g.find(id)? - from;
    TURNS
        .iter()
        .find(|t| t.of(to2) == pins[1] - pins[0] && t.of(to3) == pins[2] - pins[0])
        .map(|t| pins[0] + t.of(to))
}

/// Where the lighting system's method puts lights 1, 2 and 3.
const PINS: [Point; 3] = [
    Point { x: 47, y: 30 },
    Point { x: 29, y: 59 },
    Point { x: 56, y: 35 },
];

/// Where light 2026 lies in the grid correctly oriented.
fn part2(g: &Grid) -> Point {
    locate(g, &PINS, 2026).expect("lights 1, 2, 3 and 2026 fit their coordinates under no turn")
}

fn main() -> ExitCode {
    aoc2026::solve(6, aoc2026::input(6), grid, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";

    #[test]
    fn example_middle() {
        assert_eq!(part1(&grid(EXAMPLE).unwrap()), 6);
    }

    #[test]
    fn example_oriented() {
        let g = grid(EXAMPLE).unwrap();
        let pins = [
            Point { x: 11, y: 20 },
            Point { x: 10, y: 22 },
            Point { x: 12, y: 20 },
        ];
        assert_eq!(locate(&g, &pins, 7), Some(Point { x: 12, y: 22 }));
    }

    /// The example as the puzzle draws it.
    const DRAWN: [[u16; 3]; 3] = [[4, 9, 2], [1, 6, 5], [3, 8, 7]];

    /// The drawing laid down every way there is, a way being two unit steps at a right angle,
    /// for its rows and its columns: pinned by where lights 1, 2 and 3 fall, every light is
    /// found where that way puts it.
    #[test]
    fn finds_every_orientation() {
        let g = grid(EXAMPLE).unwrap();
        let units = [(1, 0), (0, 1), (-1, 0), (0, -1)].map(|(x, y)| Point { x, y });
        let mut ways = 0;
        for across in units {
            for down in units {
                if across.x * down.x + across.y * down.y != 0 {
                    continue;
                }
                ways += 1;
                let mut at = [Point { x: 0, y: 0 }; 10];
                for (r, row) in (0..).zip(DRAWN) {
                    for (c, id) in (0..).zip(row) {
                        at[usize::from(id)] = Point {
                            x: 40 + c * across.x + r * down.x,
                            y: 70 + c * across.y + r * down.y,
                        };
                    }
                }
                let pins = [at[1], at[2], at[3]];
                for id in 1..10 {
                    assert_eq!(locate(&g, &pins, id), Some(at[usize::from(id)]));
                }
            }
        }
        assert_eq!(ways, 8);
    }

    #[test]
    fn rejects_bad_manuals() {
        assert_eq!(grid("7-8\n6_9\n").unwrap_err(), BadManual::NotWires(1));
        assert_eq!(grid("7-8\n6-9,x\n").unwrap_err(), BadManual::NotWires(1));
        // Two by two: a square with no middle.
        assert_eq!(grid("1-2,3\n4-2,3\n").unwrap_err(), BadManual::NotASquare);
        assert_eq!(grid("1-2,3,4,5,6\n").unwrap_err(), BadManual::NotASquare);
        // The example, the wire between lights 6 and 8 cut, then moved to lights 4 and 8.
        let cut = "7-8\n6-9\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";
        assert_eq!(grid(cut).unwrap_err(), BadManual::NotASquare);
        let moved = "7-8\n6-9\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3,4\n";
        assert_eq!(grid(moved).unwrap_err(), BadManual::NotASquare);
    }
}
