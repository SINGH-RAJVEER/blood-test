// Enumerate every placement of thirteen non-attacking queens using recursive bit masks.
fn solve(columns: usize, left: usize, right: usize) -> usize {
	let mask = 8_191usize;
	if columns == mask {
		return 1;
	}
	let mut free = mask - (columns | left | right);
	let mut ways = 0usize;
	while free > 0 {
		let bit = free & (mask + 1 - free);
		free -= bit;
		let next_left = ((left | bit) << 1) & mask;
		let next_right = (right | bit) >> 1;
		ways += solve(columns | bit, next_left, next_right);
	}
	ways
}

fn main() {
	let solutions = solve(0, 0, 0);
	println!("queens: {}", solutions);
}
