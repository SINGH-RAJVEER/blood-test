// Escaped-iteration count for a 1600x1600 region of the Mandelbrot set.
fn main() {
	let size: u64 = 1600;
	let max_iter: u64 = 200;
	let scale = size as f64;
	let mut total: u64 = 0;
	for y in 0..size {
		let ci = (y as f64 * 2.0 / scale) - 1.0;
		for x in 0..size {
			let cr = (x as f64 * 3.0 / scale) - 2.0;
			let mut zr = 0.0f64;
			let mut zi = 0.0f64;
			let mut i: u64 = 0;
			while i < max_iter {
				let zr2 = zr * zr;
				let zi2 = zi * zi;
				if zr2 + zi2 > 4.0 {
					break;
				}
				zi = 2.0 * zr * zi + ci;
				zr = zr2 - zi2 + cr;
				i += 1;
			}
			total += i;
		}
	}
	println!("mandelbrot: {total}");
}
