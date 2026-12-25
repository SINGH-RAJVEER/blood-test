// LSD radix sort over eight million pseudorandom u32 values.
fn lcg(x: u64) -> u64 {
	x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)
}

fn main() {
	let n: usize = 8_000_000;
	let mut arr = vec![0u32; n];
	let mut tmp = vec![0u32; n];
	let mut state: u64 = 0x1234_5678_9abc_def0;
	for i in 0..n {
		state = lcg(state);
		arr[i] = (state >> 32) as u32;
	}
	for pass in 0..4u64 {
		let mut counts = [0u64; 256];
		let shift = (pass * 8) as u32;
		for value in &arr {
			let d = ((*value >> shift) & 255) as usize;
			counts[d] += 1;
		}
		let mut pos: u64 = 0;
		for count in &mut counts {
			let n = *count;
			*count = pos;
			pos += n;
		}
		for value in &arr {
			let d = ((*value >> shift) & 255) as usize;
			let p = counts[d] as usize;
			tmp[p] = *value;
			counts[d] = (p + 1) as u64;
		}
		arr.copy_from_slice(&tmp);
	}
	let mut sum: u64 = 0;
	for value in &arr {
		sum += *value as u64;
	}
	println!("radix-sort: {sum} {} {}", arr[0], arr[n - 1]);
}
