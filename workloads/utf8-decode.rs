// Decode a repeating mix of one-, two-, three- and four-byte Unicode scalars.
fn main() {
	let chunk = "Aé水𐍈";
	let repeats = 3_000_000usize;
	let mut text = String::new();
	for _ in 0..repeats {
		text.push_str(chunk);
	}
	let mut count = 0u64;
	let mut total = 0u64;
	for ch in text.chars() {
		count += 1;
		total += ch as u64;
	}
	println!("utf8-decode: {} {} {}", text.len(), count, total);
}
