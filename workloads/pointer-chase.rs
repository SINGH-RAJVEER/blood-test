// Follow four laps of a single full-period permutation across a 32 MiB table.
fn main() {
	let n = 4_194_304usize;
	let mut links = vec![0usize; n];
	for i in 0..n {
		links[i] = (1_664_525 * i + 1_013_904_223) % n;
	}
	let mut cursor = 17usize;
	let mut total = 0usize;
	let steps = 4 * n;
	for _ in 0..steps {
		cursor = links[cursor];
		total += cursor;
	}
	println!("pointer-chase: {} {}", total, cursor);
}
