// Maintain a monotone deque over 256-sample windows of a falling sawtooth signal.
fn main() {
	let period = 1_024usize;
	let width = 256usize;
	let windows = 16_777_216usize;
	let samples = windows + width - 1;
	let mut queue = vec![0usize; width];
	let mut head = 0usize;
	let mut tail = 0usize;
	let mut total = 0usize;
	for i in 0..samples {
		let value = period - i % period;
		if head < tail && queue[head % width] + width <= i {
			head += 1;
		}
		while tail > head {
			let previous = queue[(tail - 1) % width];
			if period - previous % period > value {
				break;
			}
			tail -= 1;
		}
		queue[tail % width] = i;
		tail += 1;
		if i + 1 >= width {
			total += period - queue[head % width] % period;
		}
	}
	println!("window-max: {}", total);
}
