// Interpret stack bytecode for two arithmetic expressions over a stream of integer inputs.
fn main() {
	let rows = 4_194_304usize;
	let mut code = vec![0u8; 10];
	// Push input, push 3, add, push 7, multiply. The second expression reverses the operators.
	code[1] = 1;
	code[2] = 3;
	code[3] = 2;
	code[4] = 4;
	code[6] = 1;
	code[7] = 4;
	code[8] = 2;
	code[9] = 3;
	let mut stack = vec![0usize; 8];
	let mut total = 0usize;
	for i in 0..rows {
		let input = (i * 73) % 256;
		let mut pc = (i % 2) * 5;
		let end = pc + 5;
		let mut sp = 0usize;
		while pc < end {
			let op = code[pc];
			pc += 1;
			if op == 0 {
				stack[sp] = input;
				sp += 1;
			} else if op == 1 {
				stack[sp] = 3;
				sp += 1;
			} else if op == 2 {
				stack[sp] = 7;
				sp += 1;
			} else {
				sp -= 1;
				let rhs = stack[sp];
				if op == 3 {
					stack[sp - 1] += rhs;
				} else {
					stack[sp - 1] *= rhs;
				}
			}
		}
		total += stack[0];
	}
	println!("stack-vm: {}", total);
}
