//! Day 10: Icy Expanse. <https://adventofcode.com/2026/day/10>
use std::{collections::HashMap, fmt, process::ExitCode};

/// A region's map, row by row, ringed by a frame of crystal so that every open tile has four
/// neighbours: row `y`, column `x` is tile `(y + 1) * stride + x + 1`, `stride` the width plus 2.
#[derive(Debug)]
struct Region {
    tiles: Vec<u8>,
    stride: usize,
    robots: Vec<usize>,
    shelters: Vec<usize>,
}

/// Why the input is no map; regions, rows and columns count from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BadMap {
    /// A byte that is no tile, at its region, row and column.
    NotATile(usize, usize, usize, u8),
    /// A row of a region not as wide as the region's first.
    Ragged(usize, usize),
}

impl fmt::Display for BadMap {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            BadMap::NotATile(k, y, x, c) => {
                write!(
                    f,
                    "region {k}, row {y}, column {x}: '{}' is no tile",
                    char::from(c)
                )
            }
            BadMap::Ragged(k, y) => write!(f, "region {k}, row {y} is not as wide as the first"),
        }
    }
}

/// Region `k`, from its rows.
fn region(k: usize, text: &str) -> Result<Region, BadMap> {
    let mut tiles = Vec::with_capacity(text.len() * 2);
    let (mut robots, mut shelters) = (Vec::new(), Vec::new());
    let mut width = 0;
    for (y, line) in text.lines().enumerate() {
        let line = line.as_bytes();
        if y == 0 {
            width = line.len();
            tiles.resize(width + 2, b'#');
        } else if line.len() != width {
            return Err(BadMap::Ragged(k, y));
        }
        tiles.push(b'#');
        for (x, &c) in line.iter().enumerate() {
            match c {
                b'#' | b'.' => {}
                b'@' => robots.push(tiles.len()),
                b'S' => shelters.push(tiles.len()),
                _ => return Err(BadMap::NotATile(k, y, x, c)),
            }
            tiles.push(c);
        }
        tiles.push(b'#');
    }
    tiles.resize(tiles.len() + width + 2, b'#');
    Ok(Region {
        tiles,
        stride: width + 2,
        robots,
        shelters,
    })
}

/// Every region of the input, in order: blank lines part them.
fn regions(input: &str) -> Result<Vec<Region>, BadMap> {
    input
        .trim()
        .split("\n\n")
        .enumerate()
        .map(|(k, text)| region(k, text))
        .collect()
}

/// A distance no path has: the tile was not reached.
const UNSEEN: u32 = u32::MAX;

impl Region {
    /// The tiles beside tile `i`: north, east, south and west.
    fn around(&self, i: usize) -> [usize; 4] {
        [i - self.stride, i + 1, i + self.stride, i - 1]
    }

    /// Steps from tile `from` to every tile it reaches, `UNSEEN` for the others, into `dist`, by
    /// a breadth-first search that ends once every shelter is reached; `queue` is its scratch.
    fn steps(&self, from: usize, dist: &mut [u32], queue: &mut Vec<usize>) {
        dist.fill(UNSEEN);
        queue.clear();
        dist[from] = 0;
        queue.push(from);
        let (mut head, mut found) = (0, 0);
        while head < queue.len() && found < self.shelters.len() {
            let i = queue[head];
            head += 1;
            let d = dist[i] + 1;
            for j in self.around(i) {
                if self.tiles[j] == b'#' || dist[j] != UNSEEN {
                    continue;
                }
                dist[j] = d;
                queue.push(j);
                if self.tiles[j] == b'S' {
                    found += 1;
                }
            }
        }
    }

    /// The steps from each robot to each shelter, robot by robot: `UNREACHABLE` where none lead.
    fn costs(&self) -> Vec<i64> {
        let mut dist = vec![UNSEEN; self.tiles.len()];
        let mut queue = Vec::with_capacity(self.tiles.len());
        let mut out = Vec::with_capacity(self.robots.len() * self.shelters.len());
        for &r in &self.robots {
            self.steps(r, &mut dist, &mut queue);
            out.extend(self.shelters.iter().map(|&s| match dist[s] {
                UNSEEN => UNREACHABLE,
                d => i64::from(d),
            }));
        }
        out
    }
}

/// The cost of a robot that cannot reach a shelter: more than all reachable ones together.
const UNREACHABLE: i64 = 1 << 40;

/// The least total cost of giving each of the `n` rows of `cost`, row-major with `m` columns, a
/// column of its own, `n <= m`: the Hungarian algorithm, with potentials, in O(n²m).
fn assign(cost: &[i64], n: usize, m: usize) -> i64 {
    // Rows and columns count from 1 here; column 0 holds the row being placed.
    let (mut u, mut v) = (vec![0; n + 1], vec![0; m + 1]);
    let (mut owner, mut way) = (vec![0; m + 1], vec![0; m + 1]);
    let mut slack = vec![0; m + 1];
    let mut used = vec![false; m + 1];
    for i in 1..=n {
        owner[0] = i;
        slack.fill(i64::MAX);
        used.fill(false);
        let mut j0 = 0;
        while owner[j0] != 0 {
            used[j0] = true;
            let i0 = owner[j0];
            let (mut delta, mut j1) = (i64::MAX, 0);
            for j in 1..=m {
                if used[j] {
                    continue;
                }
                let c = cost[(i0 - 1) * m + j - 1] - u[i0] - v[j];
                if c < slack[j] {
                    slack[j] = c;
                    way[j] = j0;
                }
                if slack[j] < delta {
                    delta = slack[j];
                    j1 = j;
                }
            }
            for j in 0..=m {
                if used[j] {
                    u[owner[j]] += delta;
                    v[j] -= delta;
                } else {
                    slack[j] -= delta;
                }
            }
            j0 = j1;
        }
        while j0 != 0 {
            let j1 = way[j0];
            owner[j0] = owner[j1];
            j0 = j1;
        }
    }
    -v[0]
}

/// The fewest instructions that bring every robot of `r` to a shelter of its own; `None` when
/// there is no such placing. Robots are alike, so whenever one stands in another's way the two
/// may trade shelters at no cost, and the fewest instructions are the shortest paths of the
/// best matching of robots to shelters.
fn fewest(r: &Region) -> Option<i64> {
    let (n, m) = (r.robots.len(), r.shelters.len());
    if m < n {
        return None;
    }
    let total = assign(&r.costs(), n, m);
    (total < UNREACHABLE).then_some(total)
}

fn part1(rs: &[Region]) -> i64 {
    rs.iter()
        .map(|r| fewest(r).expect("a region's robots cannot all reach a shelter"))
        .product()
}

/// One robot's compartment under broadcast instructions: its open tiles numbered from 0, the
/// robot's first, the tile each instruction takes each of them to and back, and each one's
/// steps to the nearest shelter. Where all the robots stand is one number, in which this
/// robot's tile is the digit of weight `radix`, in base the compartment's size.
struct Walk {
    /// `next[4 * c + k]`: where tile `c` goes under instruction `k`, itself when walled that way.
    next: Vec<u32>,
    /// `back[8 * c + 2 * k]` and the one after: the tiles instruction `k` takes to tile `c`, the
    /// one behind it and `c` itself when walled that way; `UNSEEN` for each that is not.
    back: Vec<u32>,
    /// `far[c]`: the fewest steps from tile `c` to a shelter.
    far: Vec<u32>,
    radix: u64,
}

impl Walk {
    /// This robot's tile in the robots' places `s`.
    fn at(&self, s: u64) -> usize {
        (s / self.radix % self.far.len() as u64) as usize
    }
}

impl Region {
    /// The compartment of the robot on tile `from`; `None` when another robot shares it, as
    /// robots then get in each other's way, or when it holds no shelter. `local` maps the
    /// region's tiles to the compartment's, `UNSEEN` for the others, on the way in and, when
    /// the compartment is one, out.
    fn walk(&self, from: usize, radix: u64, local: &mut [u32]) -> Option<Walk> {
        let mut open = vec![from];
        local[from] = 0;
        let mut head = 0;
        while head < open.len() {
            let i = open[head];
            head += 1;
            for j in self.around(i) {
                if self.tiles[j] == b'#' || local[j] != UNSEEN {
                    continue;
                }
                if self.tiles[j] == b'@' {
                    return None;
                }
                local[j] =
                    u32::try_from(open.len()).expect("a compartment of fewer than 2³² tiles");
                open.push(j);
            }
        }
        let mut next = Vec::with_capacity(4 * open.len());
        let mut far = vec![UNSEEN; open.len()];
        let mut queue = Vec::new();
        for (c, &i) in open.iter().enumerate() {
            let here = local[i];
            next.extend(self.around(i).map(|j| {
                if self.tiles[j] == b'#' {
                    here
                } else {
                    local[j]
                }
            }));
            if self.tiles[i] == b'S' {
                far[c] = 0;
                queue.push(here);
            }
        }
        for &i in &open {
            local[i] = UNSEEN;
        }
        if queue.is_empty() {
            return None;
        }
        let mut back = Vec::with_capacity(8 * open.len());
        for (c, to) in next.as_chunks::<4>().0.iter().enumerate() {
            let here = c as u32;
            for k in 0..4 {
                let behind = to[k ^ 2];
                back.push(if behind == here { UNSEEN } else { behind });
                back.push(if to[k] == here { here } else { UNSEEN });
            }
        }
        let mut head = 0;
        while head < queue.len() {
            let c = queue[head] as usize;
            head += 1;
            for &d in &next[4 * c..4 * c + 4] {
                if far[d as usize] == UNSEEN {
                    far[d as usize] = far[c] + 1;
                    queue.push(d);
                }
            }
        }
        Some(Walk {
            next,
            back,
            far,
            radix,
        })
    }
}

/// Two robots' compartments together: `steps[a * width + b]` is the fewest instructions that
/// bring robot `first` from its tile `a` and robot `second` from its tile `b` to shelters at
/// once, `STUCK` where none do. All the robots need at least what any two of them need.
struct Pair {
    first: usize,
    second: usize,
    width: usize,
    steps: Vec<u16>,
}

/// The steps of two robots that never come home together.
const STUCK: u16 = u16::MAX;

/// Robots `first` and `second` of `walks` together: a breadth-first search back from every
/// pair of shelters.
fn pair(walks: &[Walk], first: usize, second: usize) -> Pair {
    let (a, b) = (&walks[first], &walks[second]);
    let width = b.far.len();
    let mut steps = vec![STUCK; a.far.len() * width];
    let mut queue = Vec::new();
    for x in (0..a.far.len()).filter(|&x| a.far[x] == 0) {
        for y in (0..width).filter(|&y| b.far[y] == 0) {
            steps[x * width + y] = 0;
            queue.push(x * width + y);
        }
    }
    let mut head = 0;
    while head < queue.len() {
        let p = queue[head];
        head += 1;
        let (x, y, d) = (p / width, p % width, steps[p] + 1);
        for k in 0..4 {
            for &u in &a.back[8 * x + 2 * k..8 * x + 2 * k + 2] {
                if u == UNSEEN {
                    continue;
                }
                for &v in &b.back[8 * y + 2 * k..8 * y + 2 * k + 2] {
                    let q = u as usize * width + v as usize;
                    if v != UNSEEN && steps[q] == STUCK {
                        steps[q] = d;
                        queue.push(q);
                    }
                }
            }
        }
    }
    Pair {
        first,
        second,
        width,
        steps,
    }
}

/// No count of instructions: what a bound answers for robots that never come home together.
const NEVER: u32 = u32::MAX;

/// The most places a search keeps a table over, for two robots: their search sees a good part
/// of them, where three robots' sees a few thousand.
const DENSE: u64 = 1 << 22;

/// The fewest instructions a search has found to each place, by the place's number.
trait Visited {
    /// Records `g` instructions to place `s` unless as few are known; whether it did.
    fn improve(&mut self, s: u64, g: u32) -> bool;
    /// Marks place `s` as one that never comes home, which no path improves on.
    fn close(&mut self, s: u64);
}

/// A table over every place, `NEVER` where none is found yet.
impl Visited for Vec<u32> {
    fn improve(&mut self, s: u64, g: u32) -> bool {
        let b = &mut self[s as usize];
        let better = g < *b;
        if better {
            *b = g;
        }
        better
    }
    fn close(&mut self, s: u64) {
        self[s as usize] = 0;
    }
}

/// A hash map of the places reached.
impl Visited for HashMap<u64, u32> {
    fn improve(&mut self, s: u64, g: u32) -> bool {
        let b = self.entry(s).or_insert(NEVER);
        let better = g < *b;
        if better {
            *b = g;
        }
        better
    }
    fn close(&mut self, s: u64) {
        self.insert(s, 0);
    }
}

/// The fewest instructions that robots on the tiles `at` may yet need: never more than they do.
trait Bound {
    fn bound(&self, at: &[usize]) -> u32;
}

/// What the robot that needs most needs alone.
struct Alone<'a>(&'a [Walk]);

impl Bound for Alone<'_> {
    fn bound(&self, at: &[usize]) -> u32 {
        self.0
            .iter()
            .zip(at)
            .map(|(w, &c)| w.far[c])
            .max()
            .unwrap_or(0)
    }
}

/// What the two robots that need most together need, no less than either alone; `NEVER` when
/// two of them never come home together.
struct Pairs<'a>(&'a [Pair]);

impl Bound for Pairs<'_> {
    fn bound(&self, at: &[usize]) -> u32 {
        let mut h = 0;
        for p in self.0 {
            match p.steps[at[p.first] * p.width + at[p.second]] {
                STUCK => return NEVER,
                d => h = h.max(u32::from(d)),
            }
        }
        h
    }
}

/// The fewest broadcast instructions that bring the robots of `walks`, from their first tiles,
/// to shelters at once; `None` when none do. An A* search over where all the robots stand, with
/// a bucket for each bound on the instructions in all.
fn search(walks: &[Walk], best: &mut impl Visited, bound: impl Bound) -> Option<u32> {
    let (mut here, mut at) = (vec![0; walks.len()], vec![0; walks.len()]);
    let h = bound.bound(&at);
    if h == NEVER {
        return None;
    }
    // `buckets[f]`: the places reached in `g` instructions, with `g`, that need `f` in all.
    let mut buckets: Vec<Vec<(u64, u32)>> = vec![Vec::new(); h as usize + 1];
    buckets[h as usize].push((0, 0));
    best.improve(0, 0);
    let mut f = h as usize;
    while f < buckets.len() {
        // A place whose path has since been bettered comes out again, and leads nowhere new.
        let Some((s, g)) = buckets[f].pop() else {
            f += 1;
            continue;
        };
        if g as usize == f {
            return Some(g);
        }
        for (c, w) in here.iter_mut().zip(walks) {
            *c = w.at(s);
        }
        for k in 0..4 {
            let mut t = 0;
            for ((a, &c), w) in at.iter_mut().zip(&here).zip(walks) {
                let n = w.next[4 * c + k];
                *a = n as usize;
                t += u64::from(n) * w.radix;
            }
            if t == s || !best.improve(t, g + 1) {
                continue;
            }
            let h = bound.bound(&at);
            if h == NEVER {
                best.close(t);
                continue;
            }
            let ft = (g + 1 + h) as usize;
            if buckets.len() <= ft {
                buckets.resize_with(ft + 1, Vec::new);
            }
            buckets[ft].push((t, g + 1));
        }
    }
    None
}

/// The fewest broadcast instructions that bring every robot of `r` to a shelter at once; `None`
/// when no sequence does, when robots share a compartment, or when there are more than 2⁶⁴
/// places. Three robots or more are bounded by what each pair of them needs; for two robots
/// that pair's table is the whole space, of which the search sees a good part, kept in a table.
fn broadcast(r: &Region) -> Option<i64> {
    let mut local = vec![UNSEEN; r.tiles.len()];
    let mut walks = Vec::with_capacity(r.robots.len());
    let mut places: u64 = 1;
    for &i in &r.robots {
        let w = r.walk(i, places, &mut local)?;
        places = places.checked_mul(w.far.len() as u64)?;
        walks.push(w);
    }
    let g = if walks.len() > 2 {
        let mut pairs = Vec::new();
        for i in 0..walks.len() {
            for j in i + 1..walks.len() {
                pairs.push(pair(&walks, i, j));
            }
        }
        search(&walks, &mut HashMap::new(), Pairs(&pairs))
    } else if places <= DENSE {
        search(&walks, &mut vec![NEVER; places as usize], Alone(&walks))
    } else {
        search(&walks, &mut HashMap::new(), Alone(&walks))
    };
    Some(i64::from(g?))
}

fn part2(rs: &[Region]) -> i64 {
    rs.iter()
        .map(|r| broadcast(r).expect("a region's robots share a compartment or never come home"))
        .product()
}

fn main() -> ExitCode {
    aoc2026::solve(
        10,
        aoc2026::input(10),
        regions,
        |rs| part1(rs),
        |rs| part2(rs),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn example() {
        let rs = regions(EXAMPLE).expect("a map");
        assert_eq!(fewest(&rs[0]), Some(28));
        assert_eq!(fewest(&rs[1]), Some(36));
        assert_eq!(fewest(&rs[2]), Some(48));
        assert_eq!(part1(&rs), 48384);
        assert_eq!(broadcast(&rs[0]), Some(21));
        assert_eq!(broadcast(&rs[1]), Some(16));
        assert_eq!(broadcast(&rs[2]), Some(34));
        assert_eq!(part2(&rs), 11424);
    }

    /// The first region of the example with its third robot walled off.
    const TWO: &str = "#############\n#@#...#@....#\n#.#.#.#.###.#\n#...#.#.#.#.#\n#.#####.#.#.#\n#....S#...#S#\n#############\n";

    /// Two robots' search finds what their pair's table says, whichever store and bound it runs
    /// under.
    #[test]
    fn every_store_and_bound_agree() {
        let rs = regions(TWO).expect("a map");
        let r = &rs[0];
        let mut local = vec![UNSEEN; r.tiles.len()];
        let a = r.walk(r.robots[0], 1, &mut local).expect("a compartment");
        let b = r
            .walk(r.robots[1], a.far.len() as u64, &mut local)
            .expect("a compartment");
        let places = a.far.len() * b.far.len();
        let walks = [a, b];
        let pairs = [pair(&walks, 0, 1)];
        let exact = Some(u32::from(pairs[0].steps[0]));
        assert_eq!(
            search(&walks, &mut vec![NEVER; places], Alone(&walks)),
            exact
        );
        assert_eq!(search(&walks, &mut HashMap::new(), Alone(&walks)), exact);
        assert_eq!(search(&walks, &mut HashMap::new(), Pairs(&pairs)), exact);
        assert_eq!(broadcast(r), exact.map(i64::from));
    }

    #[test]
    fn robots_in_one_corridor() {
        // Moved one at a time, the robot in front goes to the far shelter first; broadcast,
        // robots that share a compartment are refused, as they would get in each other's way.
        let rs = regions("######\n#@@SS#\n######\n").expect("a map");
        assert_eq!(fewest(&rs[0]), Some(4));
        assert_eq!(broadcast(&rs[0]), None);
        let walled = regions("#####\n#@#S#\n#####\n").expect("a map");
        assert_eq!(fewest(&walled[0]), None);
        assert_eq!(broadcast(&walled[0]), None);
    }

    #[test]
    fn rejects_bad_maps() {
        assert_eq!(
            regions("#@S#\n\n#x#\n").unwrap_err(),
            BadMap::NotATile(1, 0, 1, b'x')
        );
        assert_eq!(regions("#@S#\n#.#\n").unwrap_err(), BadMap::Ragged(0, 1));
    }
}
