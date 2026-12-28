// Probe every hit and every gap of a sorted index in shuffled order.
fn main() {
	let n = 1_048_576usize;
	let mut keys = vec![0usize; n];
	for i in 0..n {
		keys[i] = 2 * i;
	}
	let mut hits = 0usize;
	let mut ranks = 0usize;
	let queries = n * 2;
	for i in 0..queries {
		let key = (i * 1_664_525 + 101) % queries;
		let mut lo = 0usize;
		let mut hi = n;
		while lo < hi {
			let mid = (lo + hi) / 2;
			if keys[mid] < key {
				lo = mid + 1;
			} else {
				hi = mid;
			}
		}
		ranks += lo;
		if lo < n && keys[lo] == key {
			hits += 1;
		}
	}
	println!("binary-search: {} {}", hits, ranks);
}
