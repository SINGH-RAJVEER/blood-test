// Read a 32 MiB log from standard input and count lines and server errors.
use std::io::Read;

fn main() {
	let mut buf = Vec::with_capacity(33_554_432);
	std::io::stdin().read_to_end(&mut buf).unwrap();
	let mut lines = 0usize;
	let mut errors = 0usize;
	let mut start = true;
	for &byte in &buf {
		if start && byte == 53 {
			errors += 1;
		}
		start = byte == 10;
		if start {
			lines += 1;
		}
	}
	println!("stream-read: {} {} {}", buf.len(), lines, errors);
}
