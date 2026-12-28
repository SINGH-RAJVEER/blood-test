// Format four permutations of the integers below a million as newline-delimited decimal text.
use std::fmt::Write;

fn main() {
	let mut buf = String::with_capacity(28_000_000);
	for i in 0..4_000_000usize {
		let value = (i * 104_729) % 1_000_000;
		writeln!(&mut buf, "{}", value).unwrap();
	}
	let mut sum = 0u64;
	for &byte in buf.as_bytes() {
		sum += byte as u64;
	}
	println!("decimal-format: {} {}", buf.len(), sum);
}
