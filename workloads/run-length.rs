// Run-length encode alternating plateaus of 1 to 32 bytes and verify the decoded stream.
fn main() {
	let runs = 2_097_152usize;
	let mut input = Vec::<u8>::with_capacity(runs * 33 / 2);
	for i in 0..runs {
		let width = i % 32 + 1;
		let value = (i % 251) as u8;
		for _ in 0..width {
			input.push(value);
		}
	}
	let mut packed = Vec::<u8>::with_capacity(runs * 2);
	let mut pos = 0usize;
	while pos < input.len() {
		let start = pos;
		let value = input[pos];
		pos += 1;
		while pos < input.len() && input[pos] == value && pos - start < 255 {
			pos += 1;
		}
		packed.push((pos - start) as u8);
		packed.push(value);
	}
	let mut decoded = 0usize;
	let mut errors = 0usize;
	pos = 0;
	while pos < packed.len() {
		let count = packed[pos] as usize;
		let value = packed[pos + 1];
		for _ in 0..count {
			if input[decoded] != value {
				errors += 1;
			}
			decoded += 1;
		}
		pos += 2;
	}
	let length = packed.len();
	println!("run-length: {} {} {}", length, decoded, errors);
}
