// Intersect two packed membership indexes and enumerate set bits by clearing the lowest bit.
fn main() {
	let words = 1_048_576usize;
	let mut a = vec![0usize; words];
	let mut b = vec![0usize; words];
	let items = words * 64;
	for i in 0..items {
		let slot = (i * 104_729) % items;
		let word = slot / 64;
		let bit = 1usize << (slot % 64);
		if i % 3 == 0 {
			a[word] = a[word] | bit;
		}
		if i % 5 == 0 {
			b[word] = b[word] | bit;
		}
	}
	let mut common = 0usize;
	let mut either = 0usize;
	for i in 0..words {
		let mut intersection = a[i] & b[i];
		let mut union_bits = a[i] | b[i];
		while intersection > 0 {
			intersection = intersection & (intersection - 1);
			common += 1;
		}
		while union_bits > 0 {
			union_bits = union_bits & (union_bits - 1);
			either += 1;
		}
	}
	println!("bitmap: {} {}", common, either);
}
