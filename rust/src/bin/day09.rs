//! Day 9: Peaceful Parlor. <https://adventofcode.com/2026/day/9>
use std::{fmt, process::ExitCode};

/// The sides a trace may connect to: side `k` is bit `1 << k`, north, east, south and west.
const N: u8 = 1;
const E: u8 = 2;
const S: u8 = 4;
const W: u8 = 8;

/// The microseconds a trace takes to print before its position counts, by the sides it
/// connects: `|` 2, `-` 3, `F` 5, `7` 7, `L` 11, `J` 13, and nothing for fewer than two.
const TIME: [u64; 16] = [0, 0, 0, 11, 0, 2, 5, 0, 0, 13, 3, 0, 7, 0, 0, 0];

/// A tile known to connect to the sides in `on` and to none other.
const fn fixed(on: u8) -> u8 {
    on | (15 ^ on) << 4
}

/// What a tile knows of its connections, seen from the tile across each side: every side bit,
/// in both nibbles, moved to the opposite side.
const fn flip(l: u8) -> u8 {
    l << 2 & 0xCC | l >> 2 & 0x33
}

/// Both nibbles' bits for side `k`.
const fn side(k: u8) -> u8 {
    0x11 << k
}

/// What the rule of two settles of a tile whose links are `l`: when two connections are known
/// the open sides connect nowhere, when two sides without one are known the open sides connect.
/// `None` when the tile has more than two of either.
fn forced(l: u8) -> Option<u8> {
    let (on, off) = (l & 15, l >> 4);
    if on & off != 0 || on.count_ones() > 2 || off.count_ones() > 2 {
        return None;
    }
    let open = 15 ^ (on | off);
    Some(match (on.count_ones(), off.count_ones()) {
        (2, _) => open << 4,
        (_, 2) => open,
        _ => 0,
    })
}

/// An obstruction: a tile that connects nowhere.
const WALL: u8 = fixed(0);

/// What is known of each tile's connections, row by row: bit `d` of the low nibble when it
/// connects to side `d`, of the high nibble when it does not. A frame of obstructions rings the
/// `width` by `height` tiles of the board, so each of those has four neighbours: row `y`,
/// column `x` is tile `(y + 1) * (width + 2) + x + 1`.
#[derive(Clone, Debug)]
struct Board {
    width: usize,
    height: usize,
    links: Vec<u8>,
}

impl Board {
    /// The tile beside tile `i` of the board on side `k`.
    fn beside(&self, i: usize, k: u8) -> usize {
        let stride = self.width + 2;
        match k {
            0 => i - stride,
            1 => i + 1,
            2 => i + stride,
            _ => i - 1,
        }
    }

    /// The row and column of tile `i` of the board.
    fn place(&self, i: usize) -> (usize, usize) {
        let stride = self.width + 2;
        (i / stride - 1, i % stride - 1)
    }

    /// Tile `i` learns each connection the tile beside it already settles.
    fn learn(&mut self, i: usize) {
        for k in 0..4 {
            self.links[i] |= flip(self.links[self.beside(i, k)]) & side(k);
        }
    }

    /// Settles side `k` of tile `i` and of the tile across it, `on` or not; that tile.
    fn set(&mut self, i: usize, k: u8, on: bool) -> usize {
        let j = self.beside(i, k);
        let bits = side(k) & if on { 0x0F } else { 0xF0 };
        self.links[i] |= bits;
        self.links[j] |= flip(bits);
        j
    }
}

/// Why a board could not be read or repaired; rows and columns count from 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum BadBoard {
    /// A byte that is no tile, at its row and column.
    NotATile(usize, usize, u8),
    /// A row not as wide as the first.
    Ragged(usize),
    /// A tile at its row and column that cannot connect to exactly two sides.
    Impossible(usize, usize),
}

impl fmt::Display for BadBoard {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            Self::NotATile(y, x, c) => write!(f, "row {y}, column {x}: '{}' is no tile", c as char),
            Self::Ragged(y) => write!(f, "row {y} is not as wide as the first"),
            Self::Impossible(y, x) => write!(f, "row {y}, column {x}: no trace fits"),
        }
    }
}

/// The board, with every damaged trace whose shape the others force repaired.
fn board(input: &str) -> Result<Board, BadBoard> {
    let mut links = Vec::with_capacity(input.len() * 2);
    let mut tiles = Vec::new();
    let mut width = 0;
    let mut height = 0;
    for line in input.lines() {
        if height == 0 {
            width = line.len();
            links.resize(width + 2, WALL);
        } else if line.len() != width {
            return Err(BadBoard::Ragged(height));
        }
        links.push(WALL);
        for (x, c) in line.bytes().enumerate() {
            let l = match c {
                b'#' => WALL,
                b'.' => 0,
                b'|' => fixed(N | S),
                b'-' => fixed(E | W),
                b'F' => fixed(S | E),
                b'7' => fixed(S | W),
                b'L' => fixed(N | E),
                b'J' => fixed(N | W),
                c => return Err(BadBoard::NotATile(height, x, c)),
            };
            if l != WALL {
                tiles.push(links.len());
            }
            links.push(l);
        }
        links.push(WALL);
        height += 1;
    }
    links.resize(links.len() + width + 2, WALL);
    let mut b = Board {
        width,
        height,
        links,
    };
    for &i in &tiles {
        b.learn(i);
    }
    let mut todo = tiles;
    while let Some(i) = todo.pop() {
        let set = forced(b.links[i]).ok_or_else(|| {
            let (y, x) = b.place(i);
            BadBoard::Impossible(y, x)
        })?;
        for k in (0..4).filter(|&k| set & side(k) != 0) {
            todo.push(b.set(i, k, set & 15 != 0));
        }
    }
    Ok(b)
}

/// Why the rules leave no single loop through every trace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NoLoop {
    /// A tile that cannot connect to exactly two sides.
    Contradiction,
    /// A connection that closes a loop leaving traces out.
    ShortLoop,
    /// Sides that neither rule settles.
    Unsettled,
}

/// The board on its way to one loop through every trace: each run of connected traces is a
/// path, and `end` names, for each tile at an end of one, the tile at its other end.
struct Circuit {
    board: Board,
    end: Vec<usize>,
    /// Connections made, and tiles to make them through.
    made: usize,
    tiles: usize,
}

impl Circuit {
    /// `board` repaired to one loop through every trace, when the rule of two and the rule
    /// against closing a loop early settle every side; why not when they do not, or when the
    /// board breaks either.
    fn repair(board: &Board) -> Result<Board, NoLoop> {
        let mut c = Circuit {
            board: board.clone(),
            end: (0..board.links.len()).collect(),
            made: 0,
            tiles: board.links.iter().filter(|&&l| l != WALL).count(),
        };
        let mut todo = Vec::new();
        for i in 0..c.board.links.len() {
            for k in [1, 2] {
                if c.board.links[i] & side(k) & 15 != 0 {
                    let j = c.board.beside(i, k);
                    c.join(i, j, &mut todo)?;
                }
            }
        }
        c.settle(todo)?;
        if c.made != c.tiles {
            return Err(NoLoop::Unsettled);
        }
        Ok(c.board)
    }

    /// Records the connection of tiles `a` and `b`, ends of two paths; when that leaves the
    /// joined path's ends side by side, they may not connect, unless that closes the loop.
    /// `ShortLoop` when the connection closes a loop that leaves traces out.
    fn join(&mut self, a: usize, b: usize, todo: &mut Vec<usize>) -> Result<(), NoLoop> {
        self.made += 1;
        let (ea, eb) = (self.end[a], self.end[b]);
        if ea == b {
            if self.made != self.tiles {
                return Err(NoLoop::ShortLoop);
            }
            return Ok(());
        }
        self.end[ea] = eb;
        self.end[eb] = ea;
        if self.made + 1 == self.tiles {
            return Ok(());
        }
        let l = self.board.links[ea];
        for k in 0..4 {
            if l & side(k) == 0 && self.board.beside(ea, k) == eb {
                self.board.set(ea, k, false);
                todo.extend([ea, eb]);
            }
        }
        Ok(())
    }

    /// Settles what the rule of two and the paths' ends force, from the tiles in `todo` on.
    fn settle(&mut self, mut todo: Vec<usize>) -> Result<(), NoLoop> {
        while let Some(i) = todo.pop() {
            let set = forced(self.board.links[i]).ok_or(NoLoop::Contradiction)?;
            for k in (0..4).filter(|&k| set & side(k) != 0) {
                let j = self.board.set(i, k, set & 15 != 0);
                todo.push(j);
                if set & 15 != 0 {
                    self.join(i, j, &mut todo)?;
                }
            }
        }
        Ok(())
    }
}

/// How long the known traces take to print: each its time by its position, 1 plus its row plus
/// 1000 for each column.
fn print_time(b: &Board) -> u64 {
    let rows = b.links.chunks_exact(b.width + 2).skip(1).take(b.height);
    let mut total = 0;
    for (y, row) in rows.enumerate() {
        for (x, &l) in row[1..=b.width].iter().enumerate() {
            total += TIME[usize::from(l & 15)] * (1 + y + 1000 * x) as u64;
        }
    }
    total
}

fn part1(b: &Board) -> u64 {
    print_time(b)
}

fn part2(b: &Board) -> u64 {
    let repaired = Circuit::repair(b).expect("the rules leave no single loop through every trace");
    print_time(&repaired)
}

fn main() -> ExitCode {
    aoc2026::solve(9, aoc2026::input(9), board, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &str = "...#..\n......\nF...F.\nL..7..\n......\n...#..\n";
    const LARGE: &str = "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n..........\n";

    #[test]
    fn examples() {
        let first = board(FIRST).expect("a board");
        assert_eq!(part1(&first), 290521);
        assert_eq!(part2(&first), 662985);
        assert_eq!(part1(&board("F-7\n|#|\nL-J\n").expect("a board")), 50104);
        let large = board(LARGE).expect("a board");
        assert_eq!(part1(&large), 1853455);
        assert_eq!(part2(&large), 2663193);
    }

    #[test]
    fn rejects_bad_boards() {
        use BadBoard::*;
        assert_eq!(board("..\n.x\n").unwrap_err(), NotATile(1, 1, b'x'));
        assert_eq!(board("...\n..\n").unwrap_err(), Ragged(1));
        assert_eq!(board("-\n").unwrap_err(), Impossible(0, 0));
        assert_eq!(board(".#\n##\n").unwrap_err(), Impossible(0, 0));
    }

    #[test]
    fn says_why_no_loop() {
        let two_loops = board("F7F7\nLJLJ\n").expect("a board");
        assert_eq!(Circuit::repair(&two_loops).err(), Some(NoLoop::ShortLoop));
        let open = board("....\n....\n....\n....\n").expect("a board");
        assert_eq!(Circuit::repair(&open).err(), Some(NoLoop::Unsettled));
    }
}
