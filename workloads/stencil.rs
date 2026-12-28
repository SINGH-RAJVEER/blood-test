// Apply ten five-point sum stencils to a periodic grid, alternating the source and destination planes.
fn main() {
	let side = 2_048usize;
	let cells = side * side;
	let mut grid = vec![0usize; cells * 2];
	for i in 0..cells {
		grid[i] = (i * 73 + i / side) % 256;
	}
	let mut src = 0usize;
	let mut dst = cells;
	for _ in 0..10 {
		for y in 0..side {
			let row = src + y * side;
			let up = src + ((y + side - 1) % side) * side;
			let down = src + ((y + 1) % side) * side;
			for x in 0..side {
				let west = row + (x + side - 1) % side;
				let east = row + (x + 1) % side;
				let sum = grid[west] + grid[east] + grid[row + x] + grid[up + x] + grid[down + x];
				grid[dst + y * side + x] = sum;
			}
		}
		let old = src;
		src = dst;
		dst = old;
	}
	let mut total = 0usize;
	for i in 0..cells {
		total += grid[src + i];
	}
	println!("stencil: {}", total);
}
