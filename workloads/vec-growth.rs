// Repeatedly allocate, grow and traverse short variable-length vectors in reverse order.
fn main() {
	let batches = 524_288usize;
	let mut total = 0usize;
	let mut elements = 0usize;
	for batch in 0..batches {
		let size = batch % 128 + 1;
		let mut values = Vec::<usize>::new();
		for j in 0..size {
			values.push(batch + j);
		}
		let mut k = values.len();
		elements += k;
		while k > 0 {
			k -= 1;
			total += values[k];
		}
	}
	println!("vec-growth: {} {}", elements, total);
}
