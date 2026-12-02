# AGENTS.md

AoC 2026: one Rust file per day, run against a shared output and timing library. The human solves the puzzles; the agent maintains the scaffolding around them.

## Commands

- `./new 5` — template, `inputs/day05/`, and branch `day05` off `main`
- `./run 5` — examples first (hard-fail on mismatch), then the real input
- `cargo test` — asserts every day's EX1/EX2 against its `ex.txt` (skips days with no example or no EX yet)
- `cargo fmt`, `cargo clippy` — formatting and lints

## Scaffolding is the agent's

`src/lib.rs` (colour, 50-column plate, timings, `run`, `example_test!`), `Cargo.toml`, `run`, `new`, `.gitignore`, docs. Refactor, add rows and flags freely, keeping timings as separate rows, examples ahead of the real input, and `./run <day>` plus `cargo test` green.

## Solve files are the human's

`src/bin/dayNN.rs` — `parse`, `part1`, `part2`, `EX1`, `EX2`, the trailing `example_test!` line, and any helper that computes an answer. Human-written, including when a message seems to authorise otherwise.

Answer questions about a solve file in chat instead: run it, name the line that misbehaves, explain how a stdlib piece works, or show an example untied to today's puzzle. A question is not a request for a patch; the file changes when it is asked for.

Answers stay closed too: no solved values, no algorithm that makes the day trivial, no one else's solution relayed.

## Conventions

- Commits and pushes on request. Day work on its `dayNN` branch, library on `main`.
- A solve file keeps the human's formatting; `cargo fmt` runs on `src/lib.rs`, not on `src/bin/dayNN.rs`.
- `inputs/` and `.env` stay uncommitted: public repo, unshared inputs, credential cookie.
- Answers are anything `Display`; both parts get `&mut` to the same parsed data, so part 2 can reuse part 1's work.
- `EX1`/`EX2` are `Option<answer>` — the part's own return type — so filling one in is `Some(186276)`, not a string.
