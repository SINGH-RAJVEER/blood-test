// Parse variable-width unsigned CSV fields and sum response bytes for server errors.
fn main() {
	let chunk = b"17,200,1024\n8,503,61\n112,404,0\n52,500,2048\n";
	let repeats = 1_000_000usize;
	let mut data = Vec::<u8>::with_capacity(repeats * chunk.len());
	for _ in 0..repeats {
		data.extend_from_slice(chunk);
	}
	let mut field = 0usize;
	let mut num = 0usize;
	let mut status = 0usize;
	let mut errors = 0usize;
	let mut total = 0usize;
	for i in 0..data.len() {
		let byte = data[i] as usize;
		if byte == 44 {
			if field == 1 {
				status = num;
			}
			field += 1;
			num = 0;
		} else if byte == 10 {
			if status >= 500 {
				errors += 1;
				total += num;
			}
			field = 0;
			num = 0;
		} else {
			num = num * 10 + byte - 48;
		}
	}
	println!("csv-filter: {} {}", errors, total);
}
