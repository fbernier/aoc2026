//! Day 4: Perilous Pier. <https://adventofcode.com/2026/day/4>
use std::{fmt, process::ExitCode};

/// Every barcode's bytes back to back, each a colour (`roygbv`) or `?` for one that can't be
/// read; barcode `k` ends at `ends[k]`. Joined, they are the one long barcode of part 2.
#[derive(Debug)]
struct Barcodes {
    colours: Vec<u8>,
    ends: Vec<usize>,
}

/// A byte that is neither a colour nor `?`, at its line and column, both from 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct NotAColour {
    line: usize,
    column: usize,
    byte: u8,
}

impl fmt::Display for NotAColour {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "line {}, column {}: '{}' is neither a colour nor '?'",
            self.line,
            self.column,
            char::from(self.byte)
        )
    }
}

fn barcodes(input: &str) -> Result<Barcodes, NotAColour> {
    let mut colours = Vec::with_capacity(input.len());
    let mut ends = Vec::new();
    for code in input.lines() {
        if let Some(column) = code.bytes().position(|c| !b"roygbv?".contains(&c)) {
            let byte = code.as_bytes()[column];
            return Err(NotAColour {
                line: ends.len(),
                column,
                byte,
            });
        }
        colours.extend_from_slice(code.as_bytes());
        ends.push(colours.len());
    }
    Ok(Barcodes { colours, ends })
}

/// Whether instructions `p` long can print `code`: in each class of positions equal mod `p`,
/// every known colour is the class's first one.
fn fits(code: &[u8], p: usize) -> bool {
    (0..p).all(|r| {
        let mut seen = None;
        code[r..]
            .iter()
            .step_by(p)
            .filter(|&&c| c != b'?')
            .all(|&c| *seen.get_or_insert(c) == c)
    })
}

/// The fewest instructions that print `code`: its shortest period, a `?` matching any colour.
/// Its own length always fits.
fn shortest(code: &[u8]) -> usize {
    (1..code.len())
        .find(|&p| fits(code, p))
        .unwrap_or(code.len())
}

fn part1(b: &Barcodes) -> usize {
    let starts = std::iter::once(0).chain(b.ends.iter().copied());
    starts
        .zip(&b.ends)
        .map(|(start, &end)| shortest(&b.colours[start..end]))
        .sum()
}

/// The barcodes joined, newlines dropped, are one barcode.
fn part2(b: &Barcodes) -> usize {
    shortest(&b.colours)
}

fn main() -> ExitCode {
    aoc2026::solve(4, aoc2026::input(4), barcodes, part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_barcodes() {
        assert_eq!(shortest(b"rgbrgbrgbr"), 3);
        assert_eq!(shortest(b"?rv"), 2);
        assert_eq!(shortest(b"o??v???y"), 5);
        assert_eq!(shortest(b"??bg?v??"), 4);
        assert_eq!(shortest(b"??b?????"), 1);
        assert_eq!(shortest(b"???"), 1);
    }

    #[test]
    fn example_total() {
        let b = barcodes("rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n").expect("barcodes");
        assert_eq!(part1(&b), 16);
    }

    #[test]
    fn example_joined() {
        let doc = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n";
        assert_eq!(part2(&barcodes(doc).expect("barcodes")), 16);
    }

    #[test]
    fn rejects_other_bytes() {
        assert_eq!(
            barcodes("r?g\nrx\n").unwrap_err(),
            NotAColour {
                line: 1,
                column: 1,
                byte: b'x'
            }
        );
    }

    /// `fits` by its definition: every two known colours whose positions are equal mod `p` agree.
    fn fits_by_pairs(code: &[u8], p: usize) -> bool {
        (0..code.len()).all(|i| {
            (i + 1..code.len()).all(|j| {
                (j - i) % p != 0 || code[i] == b'?' || code[j] == b'?' || code[i] == code[j]
            })
        })
    }

    /// Every barcode of up to eight bytes over `r`, `g` and `?`: two colours are enough to
    /// conflict, and runs of `?` between them are what a check of neighbours alone would miss.
    #[test]
    fn fits_matches_pairs() {
        let letters = b"rg?";
        let mut code = Vec::new();
        let mut count = 1;
        for len in 1..9 {
            count *= 3;
            for n in 0..count {
                code.clear();
                let mut k = n;
                for _ in 0..len {
                    code.push(letters[k % 3]);
                    k /= 3;
                }
                for p in 1..=len {
                    assert_eq!(fits(&code, p), fits_by_pairs(&code, p), "fits disagrees");
                }
            }
        }
    }
}
