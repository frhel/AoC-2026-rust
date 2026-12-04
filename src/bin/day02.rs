use aoc::run;

const WAYPOINTS: &str = "roygbv";
const WP_LEN: usize = WAYPOINTS.len();

const TRANSLATE: [u8; 256] = {
	let mut table = [0u8; 256];
	let mut i = 0;
	while i < 256 {
		table[i] = i as u8;
		i += 1;
	}
	let src = WAYPOINTS.as_bytes();
	let mut w = 0;
	while w < src.len() {
		table[src[w] as usize] = w as u8;
		w += 1;
	}
	table
};

fn parse(text: &str) -> String {
	text.lines().next().unwrap().to_string()
}


fn execute(program: &[u8]) -> usize {
	let (laps, last) = program
		.iter()
		.map(|&b| TRANSLATE[b as usize])
		.fold((0usize, 0u8), |(laps, prev), c| (laps + usize::from(c <= prev), c));

	laps * WP_LEN + usize::from(last)
}

fn reorder(program: &[u8], order: &[u8]) -> Vec<u8> {
	let mut counts = [0usize; 256];
	for &b in program {
		counts[b as usize] += 1;
	}

	let mut out = Vec::with_capacity(program.len());
	for &c in order {
		out.extend(std::iter::repeat_n(c, counts[c as usize]));
	}
	out
}

fn part1(program: &mut String) -> usize {
	execute(program.as_bytes())
}

fn part2(program: &mut String) -> usize {
	let mut optimized = WAYPOINTS.as_bytes().to_vec();
	optimized[1..].reverse();
	execute(&reorder(program.as_bytes(), &optimized))

}

const EX1: Option<usize> = Some(21);
const EX2: Option<usize> = Some(33);

fn main() {
    run(env!("CARGO_BIN_NAME"), parse, part1, part2, EX1, EX2);
}

// fill EX1/EX2 with ./run NN -e
aoc::example_test!(parse, part1, part2, EX1, EX2);
