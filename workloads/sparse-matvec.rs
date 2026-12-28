// Multiply a compressed sparse row matrix by a dense vector with scattered column reads.
fn main() {
	let n = 262_144usize;
	let degree = 16usize;
	let mut offsets = vec![0usize; n + 1];
	let mut columns = vec![0usize; n * degree];
	let mut weights = vec![0usize; n * degree];
	let mut x = vec![0usize; n];
	for i in 0..n {
		offsets[i + 1] = (i + 1) * degree;
		x[i] = i % 256;
		for k in 0..degree {
			let j = i * degree + k;
			columns[j] = (i * 104_729 + k * 4_099) % n;
			weights[j] = k + 1;
		}
	}
	let mut total = 0usize;
	for i in 0..n {
		let mut dot = 0usize;
		let mut j = offsets[i];
		while j < offsets[i + 1] {
			dot += weights[j] * x[columns[j]];
			j += 1;
		}
		total += dot;
	}
	println!("sparse-matvec: {}", total);
}
