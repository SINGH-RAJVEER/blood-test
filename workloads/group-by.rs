// Aggregate sales over a dense account index with a hot key receiving every fourth record.
fn main() {
	let groups = 262_144usize;
	let mut counts = vec![0usize; groups];
	let mut amounts = vec![0usize; groups];
	let rows = groups * 128;
	for i in 0..rows {
		let mut account = (i * 104_729) % groups;
		if i % 4 == 0 {
			account = 0;
		}
		counts[account] += 1;
		amounts[account] += i % 1_024 + 1;
	}
	let mut active = 0usize;
	let mut total = 0usize;
	for i in 0..groups {
		if counts[i] > 0 {
			active += 1;
			total += amounts[i];
		}
	}
	let hot = amounts[0];
	println!("group-by: {} {} {}", active, total, hot);
}
