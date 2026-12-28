// Merge balanced sets of 64 permuted IDs, then compress paths during lookups.
fn main() {
	let n = 1_048_576usize;
	let mut parent = vec![0usize; n];
	for i in 0..n {
		parent[i] = i;
	}
	let mut span = 1usize;
	while span < 64 {
		let mut i = 0usize;
		while i < n {
			let mut a = ((i + span - 1) * 104_729) % n;
			let mut b = ((i + 2 * span - 1) * 104_729) % n;
			while parent[a] != a {
				a = parent[a];
			}
			while parent[b] != b {
				b = parent[b];
			}
			parent[b] = a;
			i += 2 * span;
		}
		span *= 2;
	}
	let mut roots = 0usize;
	let mut total = 0usize;
	for i in 0..n {
		let mut v = i;
		while parent[v] != v {
			let grand = parent[parent[v]];
			parent[v] = grand;
			v = grand;
		}
		if i == v {
			roots += 1;
		}
		total += v;
	}
	println!("union-find: {} {}", roots, total);
}
