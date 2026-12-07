//! Day 7: Lava Flows. <https://adventofcode.com/2026/day/7>
use std::{collections::HashMap, fmt, process::ExitCode};

/// A place, or the step from one place to another.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Point {
    x: i64,
    y: i64,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

impl Point {
    const ZERO: Point = Point { x: 0, y: 0 };

    fn times(self, s: i64) -> Point {
        Point {
            x: self.x * s,
            y: self.y * s,
        }
    }

    fn minus(self, o: Point) -> Point {
        Point {
            x: self.x - o.x,
            y: self.y - o.y,
        }
    }

    /// This point divided by `d`, or `None` when that leaves a fraction.
    fn over(self, d: i64) -> Option<Point> {
        (self.x % d == 0 && self.y % d == 0).then(|| Point {
            x: self.x / d,
            y: self.y / d,
        })
    }
}

/// `coef` times the place of location `loc`.
#[derive(Clone, Copy, Debug)]
struct Term {
    loc: usize,
    coef: i64,
}

/// The equation `Σ coef·loc + k = 0`, its terms ascending by location, none with coefficient 0.
/// Each instruction is one, and so is any sum of multiples of them.
#[derive(Clone, Debug)]
struct Form {
    terms: Vec<Term>,
    k: Point,
}

impl Form {
    /// An instruction relates at most three locations.
    fn new(k: Point) -> Form {
        Form {
            terms: Vec::with_capacity(3),
            k,
        }
    }

    /// This equation with `coef·loc` added on the left.
    fn with(mut self, loc: usize, coef: i64) -> Form {
        match self.terms.binary_search_by_key(&loc, |t| t.loc) {
            Err(i) => self.terms.insert(i, Term { loc, coef }),
            Ok(i) if self.terms[i].coef == -coef => {
                self.terms.remove(i);
            }
            Ok(i) => self.terms[i].coef += coef,
        }
        self
    }

    /// `c·self - a·r`, divided by the greatest common divisor of its numbers to keep them small.
    fn minus(&self, c: i64, r: &Form, a: i64) -> Form {
        let loc = |f: &Form, i: usize| f.terms.get(i).map_or(usize::MAX, |t| t.loc);
        let mut terms = Vec::with_capacity(self.terms.len() + r.terms.len());
        let (mut i, mut j) = (0, 0);
        while i < self.terms.len() || j < r.terms.len() {
            let (p, q) = (loc(self, i), loc(r, j));
            let loc = p.min(q);
            let mut coef = 0;
            if p == loc {
                coef += c * self.terms[i].coef;
                i += 1;
            }
            if q == loc {
                coef -= a * r.terms[j].coef;
                j += 1;
            }
            if coef != 0 {
                terms.push(Term { loc, coef });
            }
        }
        let mut f = Form {
            terms,
            k: self.k.times(c).minus(r.k.times(a)),
        };
        let g = f.divisor();
        if 1 < g {
            f.terms.iter_mut().for_each(|t| t.coef /= g);
            f.k = Point {
                x: f.k.x / g,
                y: f.k.y / g,
            };
        }
        f
    }

    /// The greatest common divisor of this form's numbers. Most forms keep a coefficient of ±1,
    /// so the search stops there before dividing the larger `k`.
    fn divisor(&self) -> i64 {
        let mut g = 0;
        for t in &self.terms {
            g = gcd(g, t.coef);
            if g == 1 {
                return 1;
            }
        }
        gcd(gcd(g, self.k.x), self.k.y)
    }
}

fn gcd(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// `f` with every location from its term `from` on that has a row eliminated by that row,
/// ascending: a row's other locations all come after its own, so none comes back.
fn reduce(mut f: Form, rows: &[Option<Form>], from: usize) -> Form {
    let mut i = from;
    while let Some(&t) = f.terms.get(i) {
        match &rows[t.loc] {
            Some(r) => f = f.minus(r.terms[0].coef, r, t.coef),
            None => i += 1,
        }
    }
    f
}

/// The instructions as equations over the locations they name, in echelon form: `rows[x]`, when
/// some, has `x` as its first location, and no other row has that first location.
#[derive(Debug)]
struct Map {
    ids: HashMap<u64, usize>,
    rows: Vec<Option<Form>>,
}

impl Map {
    /// The ID of location `name`, the next free one if it is new.
    fn id(&mut self, name: &str) -> Option<usize> {
        let next = self.ids.len();
        let x = *self.ids.entry(key(name)?).or_insert(next);
        if x == self.rows.len() {
            self.rows.push(None);
        }
        Some(x)
    }

    /// Where the instructions put location `name`: `None` when they leave it free to move, or
    /// pin it between whole coordinates.
    fn find(&self, name: &str) -> Option<Point> {
        let x = *self.ids.get(&key(name)?)?;
        let row = self.rows[x].as_ref()?;
        let f = reduce(row.clone(), &self.rows, 1);
        let [t] = f.terms[..] else { return None };
        Point::ZERO.minus(f.k).over(t.coef)
    }
}

/// Why instructions place nothing; lines count from 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum BadInstructions {
    NotAnInstruction(usize),
    /// A line that cannot hold beside the lines before it.
    Contradicts(usize),
}

impl fmt::Display for BadInstructions {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::NotAnInstruction(line) => write!(f, "line {line} is no location instruction"),
            Self::Contradicts(line) => write!(f, "line {line} contradicts the lines before it"),
        }
    }
}

/// A name of one to twelve capital letters as a number, five bits a letter.
fn key(name: &str) -> Option<u64> {
    if name.is_empty() || 12 < name.len() {
        return None;
    }
    name.bytes().try_fold(0, |k, c| {
        c.is_ascii_uppercase().then(|| k << 5 | u64::from(c - b'@'))
    })
}

/// `x,y`, each with an optional sign.
fn point(s: &str) -> Option<Point> {
    let (x, y) = s.split_once(',')?;
    Some(Point {
        x: x.parse().ok()?,
        y: y.parse().ok()?,
    })
}

/// The equation a line states.
fn equation(m: &mut Map, line: &str) -> Option<Form> {
    let (name, how) = line.split_once(" is ")?;
    let n = m.id(name)?;
    if let Some(p) = how.strip_prefix("at ") {
        return Some(Form::new(Point::ZERO.minus(point(p)?)).with(n, 1));
    }
    if let Some(ab) = how.strip_prefix("between ") {
        let (a, b) = ab.split_once(" and ")?;
        return Some(
            Form::new(Point::ZERO)
                .with(n, 2)
                .with(m.id(a)?, -1)
                .with(m.id(b)?, -1),
        );
    }
    let (d, from) = how.split_once(" from ")?;
    Some(
        Form::new(Point::ZERO.minus(point(d)?))
            .with(n, 1)
            .with(m.id(from)?, -1),
    )
}

fn map(input: &str) -> Result<Map, BadInstructions> {
    let mut m = Map {
        ids: HashMap::new(),
        rows: Vec::new(),
    };
    for (line, text) in input.lines().enumerate() {
        let f = equation(&mut m, text).ok_or(BadInstructions::NotAnInstruction(line))?;
        let f = reduce(f, &m.rows, 0);
        match f.terms.first() {
            Some(t) => {
                let x = t.loc;
                m.rows[x] = Some(f);
            }
            None if f.k != Point::ZERO => return Err(BadInstructions::Contradicts(line)),
            None => {}
        }
    }
    Ok(m)
}

fn part1(m: &Map) -> Point {
    m.find("SHOVEL").expect("the instructions place no SHOVEL")
}

fn part2(m: &Map) -> Point {
    m.find("X").expect("the instructions place no X")
}

fn main() -> ExitCode {
    aoc2026::solve(7, aoc2026::input(7), map, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\nSHOVEL is between F and C\nF is at 9960,13817\nD is between E and B\n";

    #[test]
    fn example_shovel() {
        let m = map(EXAMPLE).expect("a map");
        assert_eq!(part1(&m), Point { x: 10185, y: 13797 });
        assert_eq!(m.find("D"), Some(Point { x: 10501, y: 13717 }));
        assert_eq!(m.find("G"), None);
    }

    #[test]
    fn places_by_two_spans() {
        let m = map("W is between C and X\nT is -3,+4 from P\nW is between C and T\nP is at 5,5\n")
            .expect("a map");
        assert_eq!(part2(&m), Point { x: 2, y: 9 });
        assert_eq!(m.find("W"), None);
    }

    #[test]
    fn places_backwards() {
        let m = map("M is between Q and X\nM is at 4,-2\nQ is 3,-5 from P\nQ is at 10,1\n")
            .expect("a map");
        assert_eq!(part2(&m), Point { x: -2, y: -5 });
        assert_eq!(m.find("P"), Some(Point { x: 7, y: 6 }));
    }

    #[test]
    fn halfway_between_whole_coordinates() {
        let doc = "A is at 0,0\nB is at 1,1\nC is between A and B\nF is +1,+1 from C\nD is between C and F\n";
        let m = map(doc).expect("a map");
        assert_eq!(m.find("C"), None);
        assert_eq!(m.find("D"), Some(Point { x: 1, y: 1 }));
    }

    #[test]
    fn rejects_bad_instructions() {
        use BadInstructions::*;
        assert_eq!(
            map("A is at 1,2\nB is near A\n").unwrap_err(),
            NotAnInstruction(1)
        );
        assert_eq!(map("a is at 1,2\n").unwrap_err(), NotAnInstruction(0));
        assert_eq!(
            map("A is at 1,2\nB is +1,+0 from A\nB is at 1,2\n").unwrap_err(),
            Contradicts(2)
        );
    }
}
