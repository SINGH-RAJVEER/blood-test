// Join sorted columns with duplicate keys and unmatched rows, retaining join multiplicity.
fn main() {
	let groups = 2_097_152usize;
	let a_len = 3 * groups;
	let b_len = groups;
	let mut a = vec![0usize; a_len];
	let mut b = vec![0usize; b_len];
	for i in 0..a_len {
		a[i] = i / 3;
	}
	for i in 0..b_len {
		b[i] = (i / 2) * 2;
	}
	let mut left = 0usize;
	let mut right = 0usize;
	let mut matches = 0usize;
	let mut total = 0usize;
	while left < a_len && right < b_len {
		let key = a[left];
		if key < b[right] {
			left += 1;
		} else if key > b[right] {
			right += 1;
		} else {
			let start_a = left;
			let start_b = right;
			while left < a_len && a[left] == key {
				left += 1;
			}
			while right < b_len && b[right] == key {
				right += 1;
			}
			let rows = (left - start_a) * (right - start_b);
			matches += rows;
			total += rows * key;
		}
	}
	println!("merge-join: {} {}", matches, total);
}
