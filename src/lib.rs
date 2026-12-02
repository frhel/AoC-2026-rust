//! Pretty console output and timing for Advent of Code days. Stdlib only.
//!
//! A day file (`src/bin/dayNN.rs`) looks like:
//!
//!     use aoc::run;
//!
//!     fn parse(text: &str) -> Vec<String> { ... }
//!     fn part1(data: &mut Vec<String>) -> i64 { ... }
//!     fn part2(data: &mut Vec<String>) -> u64 { ... }
//!
//!     const EX1: Option<&str> = None;
//!     const EX2: Option<&str> = None;
//!
//!     fn main() {
//!         run(env!("CARGO_BIN_NAME"), parse, part1, part2, EX1, EX2);
//!     }
//!
//! `run` prints the day plate, checks the example answers (skipped while
//! EX1/EX2 are None), then runs both parts on inputs/dayNN/in.txt and times
//! each one. Parsing gets its own line, so part 1 and part 2 are solve time
//! only. Both parts get `&mut` to the same parsed data, so part 2 can reuse
//! anything part 1 left behind. Pass `-e` (or `--example`) to print both
//! parts' answers on inputs/dayNN/ex.txt instead, which is how EX1/EX2 get
//! filled in:
//!
//!     ./run 2 -e

use std::fmt::Display;
use std::io::{IsTerminal, stdout};
use std::path::{Path, PathBuf};
use std::process::exit;
use std::time::Instant;

const WIDTH: usize = 50;

fn color_code(name: &str) -> &'static str {
    match name {
        "blue" => "34",
        "white" => "37",
        "yellow" => "33",
        "green" => "32",
        _ => "31", // red
    }
}

fn paint(text: &str, color: &str) -> String {
    if stdout().is_terminal() {
        format!("\x1b[1m\x1b[{}m{text}\x1b[0m", color_code(color))
    } else {
        text.to_string()
    }
}

/// Print a painted row padded with dashes to a fixed visual width.
fn row(plain: &str, painted: &str) {
    let pad = WIDTH as i64 - plain.chars().count() as i64 - 1;
    let mut line = painted.to_string();
    if pad > 0 {
        line.push_str(&paint(&format!(" {}", "-".repeat(pad as usize)), "white"));
    }
    println!("{line}");
}

/// Pick a readable unit for a duration given in seconds.
fn unit(seconds: f64) -> (f64, &'static str) {
    if seconds < 1e-3 {
        (seconds * 1e6, "µs")
    } else if seconds < 1.0 {
        (seconds * 1e3, "ms")
    } else if seconds < 60.0 {
        (seconds, "s")
    } else if seconds < 3600.0 {
        (seconds / 60.0, "m")
    } else {
        (seconds / 3600.0, "h")
    }
}

/// Return the plain and painted `[- t unit -]` segment.
fn duration(seconds: f64) -> (String, String) {
    let (t, u) = unit(seconds);
    let plain = format!("[- {t:.4} {u} -]");
    let painted = [
        paint("[- ", "white"),
        paint(&format!("{t:.4}"), "green"),
        " ".to_string(),
        paint(u, "red"),
        paint(" -]", "white"),
    ]
    .concat();
    (plain, painted)
}

/// Print the `-= DAY 07 =-` banner.
fn plate(day: &str) {
    let title = format!("-= DAY {day} =-");
    let left = (WIDTH - title.len() - 2) / 2;
    let right = WIDTH - title.len() - 2 - left;
    println!();
    println!(
        "{} {} {}",
        paint(&"-".repeat(left), "blue"),
        paint(&title, "white"),
        paint(&"-".repeat(right), "blue")
    );
}

/// Print `Parse [- t unit -]`.
fn parse_time(seconds: f64) {
    let (plain, painted) = duration(seconds);
    row(
        &format!("--- Parse {plain}"),
        &format!("{} {painted}", paint("--- Parse", "white")),
    );
}

/// Print `Part N [- answer -] in [- t unit -]`.
fn answer(part: u8, value: &str, seconds: f64) {
    let (plain, painted) = duration(seconds);
    row(
        &format!("--- Part {part} [- {value} -] in {plain}"),
        &format!(
            "{}{}{}{painted}",
            paint(&format!("--- Part {part} [- "), "white"),
            paint(value, "yellow"),
            paint(" -] in ", "white"),
        ),
    );
}

/// Print the total runtime line.
fn total(seconds: f64) {
    let (plain, painted) = duration(seconds);
    row(
        &format!("--- Total Time: {plain}"),
        &format!("{} {painted}", paint("--- Total Time:", "white")),
    );
}

/// Print the `Example [- ok -]` line.
fn example_ok() {
    let plain = "--- Example [- ok -]";
    row(plain, &paint(plain, "green"));
}

fn fail(label: &str, expected: &str, got: &str) -> ! {
    eprintln!();
    eprintln!(
        "{}",
        paint(
            &format!("Example {label} failed: expected {expected}, got {got}"),
            "red"
        )
    );
    exit(1)
}

fn input_dir(day: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day{day}"))
}

fn read(path: &Path) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

/// Run one day: example check, then both parts on the real input.
pub fn run<D, A1, A2>(
    bin: &str,
    parse: impl Fn(&str) -> D,
    part1: impl Fn(&mut D) -> A1,
    part2: impl Fn(&mut D) -> A2,
    ex1: Option<&str>,
    ex2: Option<&str>,
) where
    A1: Display,
    A2: Display,
{
    let Some(day) = bin.strip_prefix("day").filter(|d| d.chars().all(|c| c.is_ascii_digit()))
    else {
        exit(format!("aoc::run called from {bin}; expected a src/bin/dayNN.rs target"));
    };

    let inputs = input_dir(day);
    plate(day);
    let start = Instant::now();

    let ex_text = read(&inputs.join("ex.txt")).unwrap_or_default();
    if std::env::args().skip(1).any(|a| a == "-e" || a == "--example") {
        if ex_text.trim().is_empty() {
            exit(format!("No example input at {}.", inputs.join("ex.txt").display()));
        }
        let mut data = parse(&ex_text);
        let a1 = part1(&mut data).to_string();
        let a2 = part2(&mut data).to_string();
        println!("--- Example part 1 [- {a1} -]");
        println!("--- Example part 2 [- {a2} -]");
        return;
    }

    if !ex_text.trim().is_empty() && (ex1.is_some() || ex2.is_some()) {
        if let Some(expected) = ex1 {
            let got = part1(&mut parse(&ex_text)).to_string();
            if got != *expected {
                fail("part 1", expected, &got);
            }
        }
        if let Some(expected) = ex2 {
            let got = part2(&mut parse(&ex_text)).to_string();
            if got != *expected {
                fail("part 2", expected, &got);
            }
        }
        example_ok();
    }

    let in_path = inputs.join("in.txt");
    let Some(text) = read(&in_path).filter(|t| !t.trim().is_empty()) else {
        exit(format!(
            "\nNo puzzle input at {}.\nRun ./new {day} or paste it in.",
            in_path.display()
        ));
    };

    let t = Instant::now();
    let mut data = parse(&text);
    parse_time(t.elapsed().as_secs_f64());

    let t = Instant::now();
    let a1 = part1(&mut data).to_string();
    answer(1, &a1, t.elapsed().as_secs_f64());

    let t = Instant::now();
    let a2 = part2(&mut data).to_string();
    answer(2, &a2, t.elapsed().as_secs_f64());

    total(start.elapsed().as_secs_f64());
    println!();
}
