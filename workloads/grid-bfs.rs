// Breadth-first traversal of a grid with permuted vertex IDs and explicit adjacency lists.
fn main() {
	let side = 1_024usize;
	let n = side * side;
	let mut edges = vec![0usize; n * 4];
	for i in 0..n {
		let base = 4 * ((i * 65_537) % n);
		for direction in 0..4 {
			let mut neighbor = i;
			if direction == 0 && i % side > 0 {
				neighbor = i - 1;
			}
			if direction == 1 && i % side + 1 < side {
				neighbor = i + 1;
			}
			if direction == 2 && i >= side {
				neighbor = i - side;
			}
			if direction == 3 && i + side < n {
				neighbor = i + side;
			}
			edges[base + direction] = (neighbor * 65_537) % n;
		}
	}
	let mut queue = vec![0usize; n];
	let mut distance = vec![0usize; n];
	distance[0] = 1;
	let mut head = 0usize;
	let mut tail = 1usize;
	let mut total = 0usize;
	while head < tail {
		let v = queue[head];
		head += 1;
		let depth = distance[v];
		total += depth - 1;
		for k in 0..4 {
			let next = edges[4 * v + k];
			if distance[next] == 0 {
				distance[next] = depth + 1;
				queue[tail] = next;
				tail += 1;
			}
		}
	}
	println!("grid-bfs: {} {}", tail, total);
}
