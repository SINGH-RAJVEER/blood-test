// Collatz sequence lengths for the first five million starting values.
fn main() {
	let mut total: u64 = 0;
	let mut peak: u64 = 0;
	for start in 1..5_000_000u64 {
		let mut n = start;
		let mut count: u64 = 0;
		while n != 1 {
			if n % 2 == 0 {
				n /= 2;
			} else {
				n = n.wrapping_mul(3).wrapping_add(1);
			}
			count += 1;
		}
		total += count;
		if count > peak {
			peak = count;
		}
	}
	println!("collatz: {total} {peak}");
}
