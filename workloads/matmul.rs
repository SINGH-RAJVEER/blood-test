// Dense 700x700 integer matrix multiplication from flat buffers.
fn main() {
	let n: usize = 700;
	let cells = n * n;
	let mut a = vec![0u64; cells];
	let mut b = vec![0u64; cells];
	let mut c = vec![0u64; cells];
	for i in 0..n {
		for j in 0..n {
			a[i * n + j] = (i as u64 * 3 + j as u64 * 5) % 17 + 1;
			b[i * n + j] = (i as u64 * 7 + j as u64 * 11) % 13 + 1;
		}
	}
	let mut sum: u64 = 0;
	for i in 0..n {
		for j in 0..n {
			let mut acc: u64 = 0;
			for k in 0..n {
				acc += a[i * n + k] * b[k * n + j];
			}
			c[i * n + j] = acc;
			sum += acc;
		}
	}
	println!("matmul: {sum}");
}
