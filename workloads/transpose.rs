// Transpose a 4096 by 4096 byte image in tiles and verify every output coordinate.
fn main() {
	let side = 4_096usize;
	let tile = 32usize;
	let cells = side * side;
	let mut src = vec![0u8; cells];
	let mut dst = vec![0u8; cells];
	for i in 0..cells {
		src[i] = ((i * 17 + (i / side) * 101) % 256) as u8;
	}
	let blocks = side / tile;
	for by in 0..blocks {
		for bx in 0..blocks {
			for dy in 0..tile {
				let y = by * tile + dy;
				for dx in 0..tile {
					let x = bx * tile + dx;
					dst[x * side + y] = src[y * side + x];
				}
			}
		}
	}
	let mut errors = 0usize;
	let mut total = 0usize;
	for i in 0..cells {
		let value = dst[i] as usize;
		if value != ((i / side) * 17 + (i % side) * 101) % 256 {
			errors += 1;
		}
		total += value;
	}
	println!("transpose: {} {}", total, errors);
}
