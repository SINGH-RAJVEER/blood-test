// Sieve of Eratosthenes: allocates a large byte buffer and counts primes.
fn main() {
	let n: usize = 50_000_000;
	let mut sieve = vec![1u8; n];
	sieve[0] = 0;
	sieve[1] = 0;
	let mut p: usize = 2;
	while p * p < n {
		if sieve[p] == 1 {
			let mut m = p * p;
			while m < n {
				sieve[m] = 0;
				m += p;
			}
		}
		p += 1;
	}
	let mut count: u64 = 0;
	for i in 0..n {
		if sieve[i] == 1 {
			count += 1;
		}
	}
	println!("primes: {count}");
}
