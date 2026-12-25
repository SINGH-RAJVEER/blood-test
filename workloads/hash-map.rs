// Insert one million pseudorandom keys into a hash map, then probe two million.
use std::collections::HashMap;

fn lcg(x: u64) -> u64 {
	x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407)
}

fn main() {
	let entries: u64 = 1_000_000;
	let mut map: HashMap<u64, u64> = HashMap::new();
	let mut state: u64 = 0x0123_4567_89ab_cdef;
	for i in 0..entries {
		state = lcg(state);
		map.insert(state, i);
	}
	let lookups: u64 = 2_000_000;
	let mut probe: u64 = 0x0123_4567_89ab_cdef;
	let mut sum: u64 = 0;
	let mut found: u64 = 0;
	for _ in 0..lookups {
		probe = lcg(probe);
		if let Some(value) = map.get(&probe) {
			sum += *value;
			found += 1;
		}
	}
	println!("hash-map: {} {found} {sum}", map.len());
}
