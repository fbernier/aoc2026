//! What every day shares, as `aoc.weir`: reading the puzzle input and printing both answers.
//! A day's `main` is `solve(day, input(day), parse, part1, part2)`; a `parse` that accepts any
//! input answers `Result<T, Infallible>`.
use std::{env, fmt::Display, fs, io, process::ExitCode};

/// The input of `day`: the file the first argument names, else `input/dayNN.txt`.
pub fn input(day: u32) -> io::Result<String> {
    match env::args().nth(1) {
        Some(p) => fs::read_to_string(p),
        None => fs::read_to_string(format!("input/day{day:02}.txt")),
    }
}

/// Parses `day`'s `input` once, runs both parts on what `parse` made and prints their answers,
/// one per line; or prints why the input could not be read or parsed.
pub fn solve<T, E: Display, A: Display, B: Display>(
    day: u32,
    input: io::Result<String>,
    parse: impl Fn(&str) -> Result<T, E>,
    part1: impl Fn(&T) -> A,
    part2: impl Fn(&T) -> B,
) -> ExitCode {
    let Some(input) = read(day, input) else {
        return ExitCode::FAILURE;
    };
    let Some(t) = parsed(day, &input, parse) else {
        return ExitCode::FAILURE;
    };
    println!("part 1: {}", part1(&t));
    println!("part 2: {}", part2(&t));
    ExitCode::SUCCESS
}

/// `solve` for a day of one puzzle, as the last day is: its second star is given for the others.
pub fn solve_one<T, E: Display, A: Display>(
    day: u32,
    input: io::Result<String>,
    parse: impl Fn(&str) -> Result<T, E>,
    part1: impl Fn(&T) -> A,
) -> ExitCode {
    let Some(input) = read(day, input) else {
        return ExitCode::FAILURE;
    };
    let Some(t) = parsed(day, &input, parse) else {
        return ExitCode::FAILURE;
    };
    println!("part 1: {}", part1(&t));
    ExitCode::SUCCESS
}

/// The text of `day`'s `input`; `None` once why it could not be read is printed.
fn read(day: u32, input: io::Result<String>) -> Option<String> {
    input
        .inspect_err(|e| eprintln!("day {day}: cannot read the input: {e}"))
        .ok()
}

/// What `parse` makes of `day`'s input `s`; `None` once why it could not be parsed is printed.
fn parsed<'s, T, E: Display>(
    day: u32,
    s: &'s str,
    parse: impl Fn(&'s str) -> Result<T, E>,
) -> Option<T> {
    parse(s).inspect_err(|e| eprintln!("day {day}: {e}")).ok()
}
