//! Day 3: Foggy Forest. <https://adventofcode.com/2026/day/3>
use std::{fmt, process::ExitCode};

/// A tree's column and row.
#[derive(Clone, Copy, Debug)]
struct Tree {
    x: usize,
    y: usize,
}

/// The map twice: a bit per position, for lookups, and every tree in reading order, for pairs.
/// Row `y` is the `words` u64s of `bits` from `y * words`, column `x` bit `x % 64` of word
/// `x / 64`.
#[derive(Debug)]
struct Map {
    bits: Vec<u64>,
    words: usize,
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the tests' brute force reads it")
    )]
    width: usize,
    height: usize,
    trees: Vec<Tree>,
}

impl Map {
    /// Whether a tree stands at column `x` of row `y`, both inside the map.
    fn has(&self, x: usize, y: usize) -> bool {
        self.bits[y * self.words + x / 64] >> (x % 64) & 1 == 1
    }
}

/// Why a map could not be read; rows and columns count from 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum BadMap {
    /// A byte that is neither `#` nor `.`, at its row and column.
    NotGround(usize, usize, u8),
    /// A row not as wide as the first.
    Ragged(usize),
}

impl fmt::Display for BadMap {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            BadMap::NotGround(y, x, c) => write!(
                f,
                "row {y}, column {x}: '{}' is neither '#' nor '.'",
                char::from(c)
            ),
            BadMap::Ragged(y) => write!(f, "row {y} is not as wide as the first"),
        }
    }
}

fn map(input: &str) -> Result<Map, BadMap> {
    let mut bits = Vec::new();
    let mut trees = Vec::new();
    let (mut width, mut words) = (0, 0);
    let mut height = 0;
    for line in input.lines() {
        if height == 0 {
            width = line.len();
            words = width.div_ceil(64);
        } else if line.len() != width {
            return Err(BadMap::Ragged(height));
        }
        let base = bits.len();
        bits.resize(base + words, 0);
        for (x, c) in line.bytes().enumerate() {
            match c {
                b'#' => {
                    bits[base + x / 64] |= 1 << (x % 64);
                    trees.push(Tree { x, y: height });
                }
                b'.' => {}
                c => return Err(BadMap::NotGround(height, x, c)),
            }
        }
        height += 1;
    }
    Ok(Map {
        bits,
        words,
        width,
        height,
        trees,
    })
}

/// Which squares count: those whose sides run along the grid, or those at any rotation.
#[derive(Clone, Copy)]
enum Turn {
    Aligned,
    Any,
}

/// Going around a square, one side's vector (dx, dy) has dx >= 1 and dy >= 0: from tree `a` to
/// tree `b`, the corners after them are (b.x - dy, b.y + dx) and (a.x - dy, a.y + dx). Counting
/// each such pair of trees whose other two corners hold trees counts every square once.
fn squares(m: &Map, turn: Turn) -> u64 {
    let height = m.height;
    let mut total = 0;
    for (i, a) in m.trees.iter().enumerate() {
        // How far below `a` the side may end: the last corner must not leave the map's left edge.
        let reach = match turn {
            Turn::Aligned => 0,
            Turn::Any => a.x,
        };
        for b in &m.trees[i + 1..] {
            let dy = b.y - a.y;
            // Trees come in reading order, so `dy` only grows from here; from the last row no
            // side has room to turn.
            if dy > reach || b.y + 1 >= height {
                break;
            }
            if b.x <= a.x {
                continue;
            }
            let dx = b.x - a.x;
            if b.y + dx < height && m.has(b.x - dy, b.y + dx) && m.has(a.x - dy, a.y + dx) {
                total += 1;
            }
        }
    }
    total
}

fn part1(m: &Map) -> u64 {
    squares(m, Turn::Aligned)
}

fn part2(m: &Map) -> u64 {
    squares(m, Turn::Any)
}

fn main() -> ExitCode {
    aoc2026::solve(3, aoc2026::input(3), map, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(b: &str) -> Map {
        map(b).expect("a map")
    }

    #[test]
    fn aligned_examples() {
        assert_eq!(part1(&parsed("#...#\n.....\n.....\n.....\n#...#\n")), 1);
        assert_eq!(part1(&parsed(".#..#\n.....\n.....\n.#..#\n.....\n")), 1);
        assert_eq!(part1(&parsed(".....\n.....\n.##..\n.##..\n.....\n")), 1);
        assert_eq!(part1(&parsed("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n")), 1);
        assert_eq!(part1(&parsed("#..#\n.##.\n.##.\n#..#\n")), 2);
        assert_eq!(part1(&parsed("#...#\n.....\n..#.#\n.....\n#.#.#\n")), 2);
        assert_eq!(
            part1(&parsed(
                "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n"
            )),
            2
        );
        assert_eq!(part1(&parsed(".##..\n.##.#\n.....\n#.##.\n..##.\n")), 2);
        assert_eq!(part1(&parsed("#.#.#\n.....\n#.#.#\n.....\n#.#.#\n")), 5);
        assert_eq!(part1(&parsed("#####\n#####\n#####\n#####\n#####\n")), 30);
    }

    #[test]
    fn rotated_examples() {
        assert_eq!(part2(&parsed("#...#\n.....\n.....\n.....\n#...#\n")), 1);
        assert_eq!(part2(&parsed(".#...\n....#\n.....\n#....\n...#.\n")), 1);
        assert_eq!(part2(&parsed("..#..\n.....\n#...#\n.....\n..#..\n")), 1);
        assert_eq!(
            part2(&parsed(
                "....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n"
            )),
            1
        );
        assert_eq!(
            part2(&parsed(
                "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n"
            )),
            6
        );
        assert_eq!(
            part2(&parsed(
                "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n"
            )),
            6
        );
        assert_eq!(part2(&parsed("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n")), 5);
        assert_eq!(
            part2(&parsed(
                "#######\n#######\n#######\n#######\n#######\n#######\n#######\n"
            )),
            196
        );
    }

    #[test]
    fn rejects_bad_maps() {
        assert_eq!(map("#.\n#x\n").unwrap_err(), BadMap::NotGround(1, 1, b'x'));
        assert_eq!(map("#.\n#\n").unwrap_err(), BadMap::Ragged(1));
    }

    /// Every corner, every side vector short enough to fit the map's height: what `squares`
    /// counts, by the definition.
    fn squares_by_corners(m: &Map, turn: Turn) -> u64 {
        let rise = match turn {
            Turn::Aligned => 1,
            Turn::Any => m.height,
        };
        let mut n = 0;
        for y in 0..m.height {
            for x in 0..m.width {
                for dx in 1..m.height {
                    for dy in 0..rise {
                        let ok = x + dx < m.width && dy <= x && y + dy + dx < m.height;
                        if ok
                            && m.has(x, y)
                            && m.has(x + dx, y + dy)
                            && m.has(x + dx - dy, y + dy + dx)
                            && m.has(x - dy, y + dx)
                        {
                            n += 1;
                        }
                    }
                }
            }
        }
        n
    }

    /// SplitMix64: std has no seeded generator.
    fn next(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    /// Maps wider than a word, so lookups cross word boundaries, and tall enough for tilted
    /// squares whose side vectors reach dx + dy of 69.
    #[test]
    fn squares_matches_corners() {
        let mut g = 3;
        for (width, height) in [(66, 5), (130, 40), (200, 70)] {
            let mut text = String::new();
            for _ in 0..height {
                for _ in 0..width {
                    text.push(if next(&mut g) % 100 < 35 { '#' } else { '.' });
                }
                text.push('\n');
            }
            let m = parsed(&text);
            assert_eq!(
                squares(&m, Turn::Aligned),
                squares_by_corners(&m, Turn::Aligned)
            );
            assert_eq!(squares(&m, Turn::Any), squares_by_corners(&m, Turn::Any));
        }
    }
}
