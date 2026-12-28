// Compute Levenshtein distance with a rolling row and one out-of-alphabet symbol per four bytes.
fn main() {
	let n = 8_192usize;
	let mut a = vec![0u8; n];
	let mut b = vec![0u8; n];
	for i in 0..n {
		let letter = (97 + (i * 31 + i / 13) % 26) as u8;
		a[i] = letter;
		if i % 4 == 0 {
			b[i] = 33;
		} else {
			b[i] = letter;
		}
	}
	let mut row = vec![0usize; n + 1];
	for j in 0..n {
		row[j + 1] = j + 1;
	}
	for i in 0..n {
		let mut diagonal = i;
		row[0] = i + 1;
		for j in 0..n {
			let above = row[j + 1];
			let mut best = diagonal;
			if a[i] != b[j] {
				best += 1;
			}
			if above + 1 < best {
				best = above + 1;
			}
			if row[j] + 1 < best {
				best = row[j] + 1;
			}
			row[j + 1] = best;
			diagonal = above;
		}
	}
	let distance = row[n];
	println!("edit-distance: {}", distance);
}
