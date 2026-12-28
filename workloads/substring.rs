// Find overlapping matches with a KMP prefix table on repetitive text with near misses.
fn main() {
	let pattern = b"abababa";
	let chunk = b"abababababaxabababx";
	let repeats = 2_000_000usize;
	let mut data = Vec::<u8>::with_capacity(repeats * chunk.len());
	for _ in 0..repeats {
		data.extend_from_slice(chunk);
	}
	let mut prefix = vec![0usize; pattern.len()];
	let mut k = 0usize;
	for i in 1..pattern.len() {
		while k > 0 && pattern[k] != pattern[i] {
			k = prefix[k - 1];
		}
		if pattern[k] == pattern[i] {
			k += 1;
		}
		prefix[i] = k;
	}
	k = 0;
	let mut count = 0usize;
	let mut offsets = 0usize;
	for i in 0..data.len() {
		while k > 0 && pattern[k] != data[i] {
			k = prefix[k - 1];
		}
		if pattern[k] == data[i] {
			k += 1;
		}
		if k == pattern.len() {
			count += 1;
			offsets += i + 1 - k;
			k = prefix[k - 1];
		}
	}
	println!("substring: {} {}", count, offsets);
}
