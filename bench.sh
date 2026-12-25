#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BUILD="$ROOT/build"
mkdir -p "$BUILD"

RUNS="${RUNS:-5}"
COMPILE_RUNS="${COMPILE_RUNS:-3}"
EXPECTED_OUTPUT="primes: 3001134"

TIME_BIN="${TIME_BIN:-$(type -P time || true)}"
if [[ -z "$TIME_BIN" ]]; then
	echo "error: GNU time not found; install it or set TIME_BIN" >&2
	exit 1
fi
export LC_ALL=C

BLOOD_BIN="${BLOOD_BIN:-$(command -v blood || true)}"
if [[ -z "$BLOOD_BIN" ]]; then
	echo "error: blood not found in PATH" >&2
	exit 1
fi

RUSTC_BIN="${RUSTC:-$(command -v rustc || true)}"
if [[ -z "$RUSTC_BIN" ]]; then
	RUSTC_BIN="$(ls -1 /nix/store/*-rust-toolchain-nixpkgs/bin/rustc 2>/dev/null | tail -n1 || true)"
fi
if [[ -z "$RUSTC_BIN" ]]; then
	RUSTC_BIN="$(ls -1 /nix/store/*-rustc-wrapper-*/bin/rustc 2>/dev/null | sort -V | tail -n1 || true)"
fi
if [[ -z "$RUSTC_BIN" ]]; then
	echo "error: rustc not found; add it to PATH or set RUSTC" >&2
	exit 1
fi

clang_bin="${CLANG:-$(command -v clang || true)}"
lld_bin="${LD_LLD:-$(command -v ld.lld || true)}"
if [[ -z "$clang_bin" ]]; then
	clang_bin="$(ls -1 /nix/store/*-clang-wrapper-*/bin/clang 2>/dev/null | sort -V | tail -n1 || true)"
fi
if [[ -z "$lld_bin" ]]; then
	lld_bin="$(ls -1 /nix/store/*-lld-*/bin/ld.lld 2>/dev/null | sort -V | tail -n1 || true)"
fi
if [[ -z "${BLOOD_CC:-}" && -n "$clang_bin" && -n "$lld_bin" ]]; then
	BLOOD_CC="$BUILD/blood-cc"
	printf '#!/bin/sh\nexec "%s" -fuse-ld="%s" "$@"\n' "$clang_bin" "$lld_bin" > "$BLOOD_CC"
	chmod +x "$BLOOD_CC"
	export BLOOD_CC
fi

RUST_LINK_ARGS=()
if [[ -n "$clang_bin" && -n "$lld_bin" ]]; then
	RUST_LINK_ARGS=(-C "linker=$clang_bin" -C "link-arg=-fuse-ld=$lld_bin")
fi

elapsed_s() {
	awk -v ns="$1" 'BEGIN { printf "%.3f", ns / 1e9 }'
}

pick_best() {
	local best="$1" next="$2"
	if [[ -z "$best" ]] || awk -v a="$next" -v b="$best" 'BEGIN { exit !(a < b) }'; then
		printf '%s' "$next"
	else
		printf '%s' "$best"
	fi
}

BLOOD_COMPILE=""
BLOOD_WORK="$BUILD/blood-src"
BLOOD_DB="$BUILD/blood-db"
for ((i = 0; i < COMPILE_RUNS; i++)); do
	rm -rf "$BLOOD_WORK" "$BLOOD_DB"
	mkdir -p "$BLOOD_WORK"
	cp "$ROOT/workload.blood" "$BLOOD_WORK/"
	printf 'Package { name: "bench" }\n' > "$BLOOD_WORK/package.blood"
	start=$(date +%s%N)
	(cd "$BLOOD_WORK" && "$BLOOD_BIN" --db "$BLOOD_DB" build --release workload.blood -o "$BUILD/workload-blood" >/dev/null)
	end=$(date +%s%N)
	BLOOD_COMPILE="$(pick_best "$BLOOD_COMPILE" "$(elapsed_s $((end - start)))")"
done

RUST_COMPILE=""
for ((i = 0; i < COMPILE_RUNS; i++)); do
	start=$(date +%s%N)
	"$RUSTC_BIN" --edition=2021 -C opt-level=3 "${RUST_LINK_ARGS[@]}" "$ROOT/workload.rs" -o "$BUILD/workload-rust"
	end=$(date +%s%N)
	RUST_COMPILE="$(pick_best "$RUST_COMPILE" "$(elapsed_s $((end - start)))")"
done

BEST_T=""
PEAK_KB=0
OUTPUT=""
measure_binary() {
	local bin="$1" i t mem out
	BEST_T=""
	PEAK_KB=0
	OUTPUT=""
	for ((i = 0; i < RUNS; i++)); do
		"$TIME_BIN" -f '%e %M' -o "$BUILD/time.txt" "$bin" > "$BUILD/out.txt"
		read -r t mem < "$BUILD/time.txt"
		out="$(cat "$BUILD/out.txt")"
		BEST_T="$(pick_best "$BEST_T" "$t")"
		if ((mem > PEAK_KB)); then
			PEAK_KB=$mem
		fi
		if [[ -z "$OUTPUT" ]]; then
			OUTPUT="$out"
		elif [[ "$OUTPUT" != "$out" ]]; then
			echo "error: non-deterministic output from $bin" >&2
			exit 1
		fi
	done
}

measure_binary "$BUILD/workload-blood"
BLOOD_RUN="$BEST_T"
BLOOD_KB="$PEAK_KB"
BLOOD_OUT="$OUTPUT"

measure_binary "$BUILD/workload-rust"
RUST_RUN="$BEST_T"
RUST_KB="$PEAK_KB"
RUST_OUT="$OUTPUT"

if [[ "$BLOOD_OUT" != "$EXPECTED_OUTPUT" || "$RUST_OUT" != "$EXPECTED_OUTPUT" ]]; then
	echo "error: expected '$EXPECTED_OUTPUT', got blood='$BLOOD_OUT' rust='$RUST_OUT'" >&2
	exit 1
fi

mib() {
	awk -v kb="$1" 'BEGIN { printf "%.1f", kb / 1024 }'
}

printf '\nBest of %d compiles, best of %d runs (%s)\n\n' "$COMPILE_RUNS" "$RUNS" "$EXPECTED_OUTPUT"
printf '%-8s %14s %14s %16s\n' "lang" "compile (s)" "run best (s)" "peak RSS (MiB)"
printf '%-8s %14s %14s %16s\n' "blood" "$BLOOD_COMPILE" "$BLOOD_RUN" "$(mib "$BLOOD_KB")"
printf '%-8s %14s %14s %16s\n' "rust" "$RUST_COMPILE" "$RUST_RUN" "$(mib "$RUST_KB")"
