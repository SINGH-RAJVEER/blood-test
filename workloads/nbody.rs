// Five-body gravitational simulation for five million steps.
const BODIES: usize = 5;
const STRIDE: usize = 7;

fn init_bodies() -> Vec<f64> {
	let mut b = vec![0.0f64; BODIES * STRIDE];
	// Sun
	b[6] = 39.47841760435743;
	// Jupiter
	b[7] = 4.841431442464721;
	b[8] = -1.1603200440274284;
	b[9] = -0.10362204447112311;
	b[10] = 0.606326392995832;
	b[11] = 2.81198684491629;
	b[12] = -0.0258771778538874;
	b[13] = 0.03769367487038949;
	// Saturn
	b[14] = 8.34336671824458;
	b[15] = 4.124798564124305;
	b[16] = -0.4035234171143214;
	b[17] = -1.01077434617564;
	b[18] = 0.711149341153842;
	b[19] = 0.0250541247609022;
	b[20] = 0.011286326131968766;
	// Uranus
	b[21] = 12.894369562139131;
	b[22] = -15.111151401698631;
	b[23] = -0.22330757889265573;
	b[24] = 0.640148892475258;
	b[25] = 0.0815104851374173;
	b[26] = -0.0170353833575174;
	b[27] = 0.0016838326551140909;
	// Neptune
	b[28] = 15.379697114850917;
	b[29] = -25.919314609987964;
	b[30] = 0.17925877295037118;
	b[31] = 0.483013614641316;
	b[32] = 0.0333170680242463;
	b[33] = -0.0051177982600938;
	b[34] = 0.0026837010232200947;
	b
}

fn advance(pos: &mut [f64], dt: f64) {
	for i in 0..BODIES {
		let pi = i * STRIDE;
		let mi = pos[pi + 6];
		for j in (i + 1)..BODIES {
			let pj = j * STRIDE;
			let mj = pos[pj + 6];
			let dx = pos[pi] - pos[pj];
			let dy = pos[pi + 1] - pos[pj + 1];
			let dz = pos[pi + 2] - pos[pj + 2];
			let d2 = dx * dx + dy * dy + dz * dz;
			let mag = dt / (d2 * d2.sqrt());
			pos[pi + 3] -= dx * mj * mag;
			pos[pi + 4] -= dy * mj * mag;
			pos[pi + 5] -= dz * mj * mag;
			pos[pj + 3] += dx * mi * mag;
			pos[pj + 4] += dy * mi * mag;
			pos[pj + 5] += dz * mi * mag;
		}
	}
	for i in 0..BODIES {
		let p = i * STRIDE;
		pos[p] += dt * pos[p + 3];
		pos[p + 1] += dt * pos[p + 4];
		pos[p + 2] += dt * pos[p + 5];
	}
}

fn energy(pos: &[f64]) -> f64 {
	let mut sum = 0.0f64;
	for i in 0..BODIES {
		let pi = i * STRIDE;
		let mi = pos[pi + 6];
		let vx = pos[pi + 3];
		let vy = pos[pi + 4];
		let vz = pos[pi + 5];
		sum += 0.5 * mi * (vx * vx + vy * vy + vz * vz);
		for j in (i + 1)..BODIES {
			let pj = j * STRIDE;
			let dx = pos[pi] - pos[pj];
			let dy = pos[pi + 1] - pos[pj + 1];
			let dz = pos[pi + 2] - pos[pj + 2];
			let dist = (dx * dx + dy * dy + dz * dz).sqrt();
			sum -= mi * pos[pj + 6] / dist;
		}
	}
	sum
}

fn main() {
	let mut pos = init_bodies();
	let steps: u64 = 5_000_000;
	let dt = 0.01f64;
	for _ in 0..steps {
		advance(&mut pos, dt);
	}
	let e = energy(&pos);
	let scaled = ((e + 1000.0) * 1_000_000.0) as u64;
	println!("nbody: {scaled}");
}
