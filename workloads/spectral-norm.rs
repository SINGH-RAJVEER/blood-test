// Classic spectral-norm benchmark over a 5500x5500 implicit matrix.
fn mul_av(v: &[f64], out: &mut [f64], n: usize) {
	for i in 0..n {
		let mut sum = 0.0f64;
		for j in 0..n {
			let ij = i + j;
			sum += v[j] / ((ij * (ij + 1) / 2 + i + 1) as f64);
		}
		out[i] = sum;
	}
}

fn mul_atv(v: &[f64], out: &mut [f64], n: usize) {
	for j in 0..n {
		let mut sum = 0.0f64;
		for i in 0..n {
			let ij = i + j;
			sum += v[i] / ((ij * (ij + 1) / 2 + i + 1) as f64);
		}
		out[j] = sum;
	}
}

fn main() {
	let n: usize = 5500;
	let mut u = vec![1.0f64; n];
	let mut v = vec![0.0f64; n];
	for _ in 0..10 {
		mul_av(&u, &mut v, n);
		mul_atv(&v, &mut u, n);
	}
	let mut vbv = 0.0f64;
	let mut vv = 0.0f64;
	for i in 0..n {
		vbv += u[i] * v[i];
		vv += v[i] * v[i];
	}
	let norm = (vbv / vv).sqrt();
	let scaled = (norm * 1_000_000_000.0) as u64;
	println!("spectral-norm: {scaled}");
}
