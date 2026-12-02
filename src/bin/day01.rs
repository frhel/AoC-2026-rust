use aoc::run;

struct Input {
	top: Vec<usize>,
}

fn parse(text: &str) -> Input {
	let ids: Vec<u32> = text
		.lines()
		.map(|line| line.trim()
			.parse()
			.unwrap()
		)
		.collect();
	let max = *ids.iter().max().unwrap() as usize;
	let mut freq = vec![0u32; max + 1];

	for &id in ids.iter() {
		freq[id as usize] += 1;
	}

	let mut top: Vec<usize> = (0..=max).filter(|&i| freq[i] > 0).collect();
	top.sort_unstable_by_key(|&i| std::cmp::Reverse(freq[i]));
	Input { top }
}

fn part1(input: &mut Input) -> usize {
    input.top.iter().take(3).map(|&i| i).product()
}

fn part2(input: &mut Input) -> usize {
    input.top.iter().rev().take(3).map(|&i| i).product()
}

const EX1: Option<usize> = Some(186276);
const EX2: Option<usize> = Some(193050);

fn main() {
    run(env!("CARGO_BIN_NAME"), parse, part1, part2, EX1, EX2);
}

// fill EX1/EX2 with ./run NN -e
aoc::example_test!(parse, part1, part2, EX1, EX2);
