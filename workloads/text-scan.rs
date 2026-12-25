// Build a 45 MB byte buffer and classify its bytes.
fn main() {
	let chunk = b"the quick brown fox jumps over the lazy dog\n";
	let repeats: usize = 1_000_000;
	let mut buf = Vec::with_capacity(repeats * chunk.len());
	for _ in 0..repeats {
		buf.extend_from_slice(chunk);
	}
	let mut letters: u64 = 0;
	let mut spaces: u64 = 0;
	let mut newlines: u64 = 0;
	for &b in &buf {
		if b == b' ' {
			spaces += 1;
		} else if b == b'\n' {
			newlines += 1;
		} else if b.is_ascii_lowercase() {
			letters += 1;
		}
	}
	println!("text-scan: {letters} {spaces} {newlines}");
}
