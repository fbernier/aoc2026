//! Day 12: Unfathomable Workshop. <https://adventofcode.com/2026/day/12>
use std::{cmp::Reverse, collections::BinaryHeap, fmt, mem, process::ExitCode};

/// The recursive expansions the workshop gets before every room in it is deployed in mundane
/// mode.
const EXPANSIONS: usize = 8;

/// A block's doors, one in the middle of each side, numbered clockwise from the top: door `d`
/// faces door `d ^ 2` of the block beside it.
const RIGHT: usize = 1;
const LEFT: usize = 3;

/// The steps of a way that does not exist.
const NONE: u64 = u64::MAX;

/// What a block is to the blocks around it, whether a tile, a room or a room deployed in
/// recursive mode: the fewest steps from each of its doors to each other, `steps[a][b]` from door
/// `a` to door `b`, `NONE` where no way inside it leads.
///
/// A block meets the blocks beside it only at the middles of its sides: a mundane room's outer
/// wall opens nowhere else, and in the input a block deployed in recursive mode has every door of
/// its outer rooms walled off from the rest of it, but for the one in the middle of each side.
/// The example's blocks do not all keep to that, yet the tests below find it crossed in as few
/// steps through the middles alone as through every tile.
#[derive(Clone, Copy)]
struct Doors {
    steps: [[u64; 4]; 4],
    /// Bit `d` for each door `d` that leads to another; a door that does not is no way in.
    open: u8,
}

impl Doors {
    const WALL: Doors = Doors {
        steps: [[NONE; 4]; 4],
        open: 0,
    };
    /// A floor tile, all of whose sides are one place.
    const FLOOR: Doors = Doors {
        steps: [[0; 4]; 4],
        open: 0b1111,
    };
}

/// A mundane diagram's squares, by what they deploy: the blocks of `TILES`.
const WALL: u8 = 0;
const FLOOR: u8 = 1;
const TILES: [Doors; 2] = [Doors::WALL, Doors::FLOOR];

/// The schematic: each room's two diagrams, `n` squares by `n`, the rooms numbered in the order
/// they are described.
#[derive(Debug)]
struct Schematic {
    n: usize,
    /// The rooms room `r` deploys in recursive mode, by number, row by row from
    /// `recursive[r * n * n]`.
    recursive: Vec<u8>,
    /// Room `r`'s mundane diagram, `WALL` or `FLOOR` for each tile, row by row from
    /// `mundane[r * n * n]`.
    mundane: Vec<u8>,
    /// Room T, the workshop.
    workshop: usize,
}

/// Why the input is no schematic; lines and columns count from 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum BadSchematic {
    /// A line that should name a room, as `Room "T":`, and does not.
    NotARoom(usize),
    /// A diagram's line not as wide as the first diagram's first line.
    Ragged(usize),
    /// A byte of a mundane diagram that is neither wall nor floor, at its line and column.
    NotATile(usize, usize, u8),
    /// A room whose mundane diagram opens its outer wall elsewhere than at the middle of a side.
    OffMiddle(u8),
    /// A room described twice.
    Twice(u8),
    /// A room deployed in a recursive diagram that the schematic does not describe.
    Unknown(u8),
    /// A room whose diagrams the input ends within.
    Unfinished(u8),
    /// No room T.
    NoWorkshop,
}

use BadSchematic::*;

impl fmt::Display for BadSchematic {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            NotARoom(y) => write!(f, "line {y} names no room"),
            Ragged(y) => write!(f, "line {y} is not as wide as the first diagram"),
            NotATile(y, x, c) => write!(f, "line {y}, column {x}: '{}' is no tile", c as char),
            OffMiddle(c) => write!(f, "room {} opens off the middle of a side", c as char),
            Twice(c) => write!(f, "room {} is described twice", c as char),
            Unknown(c) => write!(f, "room {} is deployed but never described", c as char),
            Unfinished(c) => write!(f, "the input ends within room {}", c as char),
            NoWorkshop => write!(f, "no room T"),
        }
    }
}

/// Whether the outer wall of the mundane diagram `tiles`, `n` by `n`, opens elsewhere than at
/// the middle of a side.
fn off_middle(tiles: &[u8], n: usize) -> bool {
    let last = n - 1;
    (0..n).filter(|&i| i != n / 2).any(|i| {
        [i, i * n, i * n + last, last * n + i]
            .iter()
            .any(|&t| tiles[t] == FLOOR)
    })
}

fn schematic(input: &str) -> Result<Schematic, BadSchematic> {
    let (mut names, mut recursive, mut mundane) = (vec![], vec![], vec![]);
    // The width of every diagram, and the lines of the room being read so far: its name's first,
    // then `n` of each diagram.
    let (mut n, mut read) = (0, 0);
    for (at, line) in input.lines().enumerate() {
        let line = line.as_bytes();
        if line.is_empty() {
            continue;
        }
        if read == 0 {
            let Some(&[name, b'"', b':']) = line.strip_prefix(b"Room \"") else {
                return Err(NotARoom(at));
            };
            names.push(name);
            read = 1;
            continue;
        }
        if n == 0 {
            n = line.len();
        } else if line.len() != n {
            return Err(Ragged(at));
        }
        if read <= n {
            recursive.extend_from_slice(line);
        } else {
            for (x, &c) in line.iter().enumerate() {
                mundane.push(match c {
                    b'#' => WALL,
                    b'.' => FLOOR,
                    c => return Err(NotATile(at, x, c)),
                });
            }
        }
        read += 1;
        if read == 2 * n + 1 {
            read = 0;
        }
    }
    let Some(&last) = names.last() else {
        return Err(NoWorkshop);
    };
    if read != 0 {
        return Err(Unfinished(last));
    }
    let area = n * n;
    let mut number: [Option<u8>; 256] = [None; 256];
    for (r, &name) in names.iter().enumerate() {
        if number[name as usize].is_some() {
            return Err(Twice(name));
        }
        if off_middle(&mundane[r * area..(r + 1) * area], n) {
            return Err(OffMiddle(name));
        }
        number[name as usize] = Some(r as u8);
    }
    for c in &mut recursive {
        *c = number[*c as usize].ok_or(Unknown(*c))?;
    }
    let workshop = number[b'T' as usize].ok_or(NoWorkshop)? as usize;
    Ok(Schematic {
        n,
        recursive,
        mundane,
        workshop,
    })
}

/// The doors a search from each door must reach, bit `b` for door `b`: every pair once, ...
const EVERY: [u8; 4] = [0b1110, 0b1100, 0b1000, 0];
/// ... or left to right only, as the workshop is crossed.
const ACROSS: [u8; 4] = [0, 0, 0, 0b0010];

/// Whether door `p`, as `Search` numbers doors, of the parts `diagram` names leads anywhere.
fn opens(diagram: &[u8], parts: &[Doors], p: usize) -> bool {
    parts[diagram[p / 4] as usize].open >> (p % 4) & 1 == 1
}

/// A search between the doors of a block built of `n` blocks by `n`, which keeps its buffers
/// from block to block. Door `d` of part `p`, the blocks counted row by row, is `4 * p + d`.
struct Search {
    /// Door `d` of the block: door `d` of the part in the middle of that side.
    middles: [usize; 4],
    /// The door each door opens onto, of the part beside it; itself on the block's edge, where a
    /// step through it betters nothing.
    facing: Vec<usize>,
    /// The fewest steps to each door found so far, `NONE` where none is.
    dist: Vec<u64>,
    /// The doors reached, each as its steps then its number, `steps << bits | door`: fewest
    /// first.
    queue: BinaryHeap<Reverse<u64>>,
    bits: u32,
}

impl Search {
    fn new(n: usize) -> Search {
        let m = n / 2;
        let middles = [
            4 * m,
            4 * (m * n + n - 1) + 1,
            4 * ((n - 1) * n + m) + 2,
            4 * m * n + 3,
        ];
        let mut facing = Vec::with_capacity(4 * n * n);
        for row in 0..n {
            for col in 0..n {
                let p = 4 * (row * n + col);
                facing.push(if 0 < row { p - 4 * n + 2 } else { p });
                facing.push(if col + 1 < n { p + 4 + 3 } else { p + 1 });
                facing.push(if row + 1 < n { p + 4 * n } else { p + 2 });
                facing.push(if 0 < col { p - 4 + 1 } else { p + 3 });
            }
        }
        let bits = (facing.len() - 1).ilog2() + 1;
        Search {
            middles,
            dist: vec![NONE; facing.len()],
            facing,
            queue: BinaryHeap::new(),
            bits,
        }
    }

    /// The block of `n` by `n` parts that `diagram` names, each one of `parts`: the steps between
    /// its doors, from each door `a` to those of `wanted[a]` (bit `b` for door `b`) and back.
    fn doors(&mut self, diagram: &[u8], parts: &[Doors], wanted: &[u8; 4]) -> Doors {
        let mut out = Doors::WALL;
        for a in 0..4 {
            out.steps[a][a] = 0;
        }
        // A door that leads nowhere in its part is reached from nowhere.
        let open = (0..4)
            .filter(|&a| opens(diagram, parts, self.middles[a]))
            .fold(0u8, |o, a| o | 1 << a);
        let mask = (1 << self.bits) - 1;
        for (a, want) in wanted.iter().enumerate() {
            let targets = want & open;
            if open >> a & 1 == 0 || targets == 0 {
                continue;
            }
            let mut left = targets.count_ones();
            self.dist.fill(NONE);
            self.queue.clear();
            let from = self.middles[a];
            self.dist[from] = 0;
            self.queue.push(Reverse(from as u64));
            while let Some(Reverse(key)) = self.queue.pop() {
                let (p, d) = ((key & mask) as usize, key >> self.bits);
                // A door since reached in fewer steps was visited then.
                if d != self.dist[p] {
                    continue;
                }
                let (part, door) = (p / 4, p % 4);
                if targets >> door & 1 == 1 && p == self.middles[door] {
                    left -= 1;
                    if left == 0 {
                        break;
                    }
                }
                let steps = &parts[diagram[part] as usize].steps[door];
                for (e, &across) in steps.iter().enumerate() {
                    // Out through this door, one step to the door it faces, unless that leads
                    // nowhere; else across the part.
                    let (q, w) = if e == door {
                        let q = self.facing[p];
                        (q, if opens(diagram, parts, q) { 1 } else { NONE })
                    } else {
                        (4 * part + e, across)
                    };
                    if w != NONE && d + w < self.dist[q] {
                        self.dist[q] = d + w;
                        // `*` where `<<` would drop the high bits: a door too far for its key
                        // traps.
                        self.queue
                            .push(Reverse(((d + w) * (1 << self.bits)) | q as u64));
                    }
                }
            }
            for b in (0..4).filter(|&b| targets >> b & 1 == 1) {
                let d = self.dist[self.middles[b]];
                out.steps[a][b] = d;
                out.steps[b][a] = d;
                if d != NONE {
                    out.open |= 1 << a | 1 << b;
                }
            }
        }
        out
    }
}

/// The fewest steps across the workshop, from its left column to its right, after `expansions`
/// recursive expansions; `None` when no way leads across. Each room is a block of tiles, then of
/// rooms, a level more each expansion, and each level's doors are found from the level below.
fn fewest_steps(s: &Schematic, expansions: usize) -> Option<u64> {
    let area = s.n * s.n;
    let mut search = Search::new(s.n);
    let mut level: Vec<Doors> = s
        .mundane
        .chunks_exact(area)
        .map(|tiles| search.doors(tiles, &TILES, &EVERY))
        .collect();
    let mut next = Vec::with_capacity(level.len());
    for _ in 0..expansions {
        next.clear();
        for diagram in s.recursive.chunks_exact(area) {
            next.push(search.doors(diagram, &level, &EVERY));
        }
        mem::swap(&mut level, &mut next);
    }
    let w = s.workshop;
    let across = search.doors(&s.recursive[w * area..(w + 1) * area], &level, &ACROSS);
    Some(across.steps[LEFT][RIGHT]).filter(|&d| d != NONE)
}

fn part1(s: &Schematic) -> u64 {
    fewest_steps(s, EXPANSIONS).expect("no way leads across the workshop")
}

fn main() -> ExitCode {
    aoc2026::solve_one(12, aoc2026::input(12), schematic, part1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";

    #[test]
    fn example() {
        let s = schematic(EXAMPLE).expect("a schematic");
        assert_eq!(fewest_steps(&s, 0), Some(40));
        assert_eq!(part1(&s), 19472200);
    }

    /// The fewest steps across the workshop after `expansions`, by a breadth-first search over
    /// every tile of it.
    fn walk(s: &Schematic, expansions: usize) -> Option<u64> {
        let n = s.n;
        let rooms = n.pow(expansions as u32 + 1);
        let side = rooms * n;
        let mut open = Vec::with_capacity(side * side);
        for y in 0..side {
            for x in 0..side {
                let (mut r, mut span) = (s.workshop, rooms);
                for _ in 0..=expansions {
                    span /= n;
                    r = s.recursive[r * n * n + (y / n / span % n) * n + x / n / span % n] as usize;
                }
                open.push(s.mundane[r * n * n + y % n * n + x % n] == FLOOR);
            }
        }
        let mut dist = vec![NONE; side * side];
        let mut queue: Vec<usize> = (0..side).map(|y| y * side).filter(|&i| open[i]).collect();
        for &i in &queue {
            dist[i] = 0;
        }
        let mut head = 0;
        while let Some(&i) = queue.get(head) {
            head += 1;
            let (y, x) = (i / side, i % side);
            if x == side - 1 {
                return Some(dist[i]);
            }
            let around = [
                (0 < y).then(|| i - side),
                (x + 1 < side).then(|| i + 1),
                (y + 1 < side).then(|| i + side),
                (0 < x).then(|| i - 1),
            ];
            for j in around.into_iter().flatten() {
                if open[j] && dist[j] == NONE {
                    dist[j] = dist[i] + 1;
                    queue.push(j);
                }
            }
        }
        None
    }

    #[test]
    fn middles_cross_as_every_tile_does() {
        let s = schematic(EXAMPLE).expect("a schematic");
        for e in 0..2 {
            assert_eq!(fewest_steps(&s, e), walk(&s, e));
        }
    }

    #[test]
    fn rejects_bad_schematics() {
        assert_eq!(schematic("Room T:\n").unwrap_err(), NotARoom(0));
        assert_eq!(
            schematic("Room \"T\":\n\nT\n\n.#\n").unwrap_err(),
            Ragged(4)
        );
        assert_eq!(
            schematic("Room \"T\":\n\nTT\nTT\n\n.x\n").unwrap_err(),
            NotATile(5, 1, b'x')
        );
        assert_eq!(
            schematic("Room \"T\":\n\nT\n\n.\n\nRoom \"T\":\n\nT\n\n.\n").unwrap_err(),
            Twice(b'T')
        );
        assert_eq!(
            schematic("Room \"T\":\n\nTTT\nTTT\nTTU\n\n#.#\n...\n..#\n").unwrap_err(),
            OffMiddle(b'T')
        );
        assert_eq!(
            schematic("Room \"T\":\n\nTTT\nTTT\nTTU\n\n#.#\n...\n#.#\n").unwrap_err(),
            Unknown(b'U')
        );
        assert_eq!(
            schematic("Room \"T\":\n\nTTT\nTTT\nTTT\n\n#.#\n").unwrap_err(),
            Unfinished(b'T')
        );
        assert_eq!(
            schematic("Room \"U\":\n\nU\n\n.\n").unwrap_err(),
            NoWorkshop
        );
    }
}
