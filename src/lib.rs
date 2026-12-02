//! Pretty console output and timing for Advent of Code days. Stdlib only.
//!
//! A day file (`src/bin/dayNN.rs`) looks like:
//!
//! ```text
//!     use aoc::run;
//!
//!     fn parse(text: &str) -> Vec<String> { ... }
//!     fn part1(data: &mut Vec<String>) -> i64 { ... }
//!     fn part2(data: &mut Vec<String>) -> u64 { ... }
//!
//!     const EX1: Option<i64> = None;   // same type part1 returns
//!     const EX2: Option<u64> = None;   // same type part2 returns
//!
//!     fn main() {
//!         run(env!("CARGO_BIN_NAME"), parse, part1, part2, EX1, EX2);
//!     }
//! ```
//!
//! `run` prints the day plate, checks the example answers (skipped while
//! EX1/EX2 are None; each is the answer's own type, compared by `Display`), then runs both parts on inputs/dayNN/in.txt and times
//! each one. Parsing gets its own line, so part 1 and part 2 are solve time
//! only. Both parts get `&mut` to the same parsed data, so part 2 can reuse
//! anything part 1 left behind. Pass `-e` (or `--example`) to print both
//! parts' answers on inputs/dayNN/ex.txt instead, which is how EX1/EX2 get
//! filled in:
//!
//! ```text
//!     ./run 2 -e
//! ```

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

fn die(message: &str) -> ! {
    eprintln!("{message}");
    exit(1)
}

/// Check the example answers, each part on a fresh parse. `Ok` when nothing is
/// filled in yet, so a day in progress does not fail.
pub fn check_examples<D, A1, A2>(
    text: &str,
    parse: impl Fn(&str) -> D,
    part1: impl Fn(&mut D) -> A1,
    part2: impl Fn(&mut D) -> A2,
    ex1: Option<A1>,
    ex2: Option<A2>,
) -> Result<(), String>
where
    A1: Display,
    A2: Display,
{
    check_one("part 1", ex1, || part1(&mut parse(text)))?;
    check_one("part 2", ex2, || part2(&mut parse(text)))
}

/// Compare one part's example answer, running it only when one is filled in.
fn check_one<A: Display, G: Display>(
    label: &str,
    expected: Option<A>,
    got: impl FnOnce() -> G,
) -> Result<(), String> {
    let Some(expected) = expected else {
        return Ok(());
    };
    let expected = expected.to_string();
    let got = got().to_string();
    if got == expected {
        Ok(())
    } else {
        Err(format!(
            "Example {label} failed: expected {expected}, got {got}"
        ))
    }
}

/// `cargo test` for a day: asserts EX1/EX2 against `inputs/dayNN/ex.txt`.
/// EX1/EX2 are `Option<answer>`, so a wrong type is a compile error, not a
/// string mismatch.
/// One line at the bottom of the day file; the day comes from the file name.
#[macro_export]
macro_rules! example_test {
    ($parse:expr, $part1:expr, $part2:expr, $ex1:expr, $ex2:expr) => {
        #[test]
        fn example() {
            let day = ::std::path::Path::new(file!())
                .file_stem()
                .unwrap()
                .to_str()
                .unwrap()
                .to_string();
            let text = ::std::fs::read_to_string(
                ::std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("inputs")
                    .join(&day)
                    .join("ex.txt"),
            )
            .unwrap_or_default();
            if text.trim().is_empty() {
                eprintln!("no example input for {day} yet; skipping");
                return;
            }
            if $ex1.is_none() && $ex2.is_none() {
                eprintln!("EX1/EX2 still None for {day}; skipping");
                return;
            }
            $crate::check_examples(&text, $parse, $part1, $part2, $ex1, $ex2).unwrap();
        }
    };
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
    ex1: Option<A1>,
    ex2: Option<A2>,
) where
    A1: Display,
    A2: Display,
{
    let Some(day) = bin
        .strip_prefix("day")
        .filter(|d| d.chars().all(|c| c.is_ascii_digit()))
    else {
        die(&format!(
            "aoc::run called from {bin}; expected a src/bin/dayNN.rs target"
        ));
    };

    let inputs = input_dir(day);
    plate(day);
    let start = Instant::now();

    let ex_text = read(&inputs.join("ex.txt")).unwrap_or_default();
    if std::env::args()
        .skip(1)
        .any(|a| a == "-e" || a == "--example")
    {
        if ex_text.trim().is_empty() {
            die(&format!(
                "No example input at {}.",
                inputs.join("ex.txt").display()
            ));
        }
        let mut data = parse(&ex_text);
        let a1 = part1(&mut data).to_string();
        let a2 = part2(&mut data).to_string();
        println!("--- Example part 1 [- {a1} -]");
        println!("--- Example part 2 [- {a2} -]");
        return;
    }

    if !ex_text.trim().is_empty() && (ex1.is_some() || ex2.is_some()) {
        if let Err(message) = check_examples(&ex_text, &parse, &part1, &part2, ex1, ex2) {
            eprintln!();
            eprintln!("{}", paint(&message, "red"));
            exit(1);
        }
        example_ok();
    }

    let in_path = inputs.join("in.txt");
    let Some(text) = read(&in_path).filter(|t| !t.trim().is_empty()) else {
        die(&format!(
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_pick_a_unit() {
        assert_eq!(unit(0.0005), (500.0, "µs"));
        assert_eq!(unit(0.25), (250.0, "ms"));
        assert_eq!(unit(2.0), (2.0, "s"));
        assert_eq!(unit(120.0), (2.0, "m"));
        assert_eq!(unit(7200.0), (2.0, "h"));
        assert_eq!(duration(0.0125).0, "[- 12.5000 ms -]");
    }

    #[test]
    fn examples_compare_as_display() {
        let parse = |t: &str| {
            t.lines()
                .map(|l| l.parse::<i64>().unwrap())
                .collect::<Vec<_>>()
        };
        let part1 = |d: &mut Vec<i64>| d.iter().sum::<i64>();
        let part2 = |d: &mut Vec<i64>| d.len() as i64;
        let text = "1\n2\n";
        assert!(check_examples(text, parse, part1, part2, Some(3), Some(2)).is_ok());
        assert!(check_examples(text, parse, part1, part2, Some(4), None).is_err());
        assert!(check_examples(text, parse, part1, part2, None::<i64>, None::<i64>).is_ok());
    }
}
