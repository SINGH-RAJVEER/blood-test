// Insert a permutation into a binary min-heap and drain it in order.
fn main() {
	let n = 1_048_576usize;
	let mut heap = vec![0usize; n];
	for i in 0..n {
		let value = (i * 1_664_525 + 101) % n;
		let mut at = i;
		while at > 0 {
			let parent = (at - 1) / 2;
			let up = heap[parent];
			if up <= value {
				break;
			}
			heap[at] = up;
			at = parent;
		}
		heap[at] = value;
	}
	let mut size = n;
	let mut errors = 0usize;
	let mut sum = 0usize;
	while size > 0 {
		let first = heap[0];
		if first != n - size {
			errors += 1;
		}
		sum += first;
		size -= 1;
		let last = heap[size];
		let mut at = 0usize;
		while at * 2 + 1 < size {
			let mut child = at * 2 + 1;
			if child + 1 < size && heap[child + 1] < heap[child] {
				child += 1;
			}
			let down = heap[child];
			if last <= down {
				break;
			}
			heap[at] = down;
			at = child;
		}
		heap[at] = last;
	}
	println!("heap-queue: {} {}", sum, errors);
}
