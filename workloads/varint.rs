// Encode and decode a shuffled stream spanning all four unsigned base-128 lengths.
fn main() {
	let n = 4_194_304usize;
	let mut bytes = Vec::<u8>::with_capacity(n * 4);
	for i in 0..n {
		let mut value = (i * 104_729) % n;
		while value >= 128 {
			bytes.push((128 + value % 128) as u8);
			value /= 128;
		}
		bytes.push(value as u8);
	}
	let mut count = 0usize;
	let mut total = 0usize;
	let mut errors = 0usize;
	let mut scale = 1usize;
	let mut decoded = 0usize;
	for i in 0..bytes.len() {
		let byte = bytes[i] as usize;
		decoded += (byte % 128) * scale;
		if byte >= 128 {
			scale *= 128;
		} else {
			if decoded != (count * 104_729) % n {
				errors += 1;
			}
			total += decoded;
			count += 1;
			decoded = 0;
			scale = 1;
		}
	}
	let length = bytes.len();
	println!("varint: {} {} {} {}", count, length, total, errors);
}
