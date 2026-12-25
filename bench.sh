#!/usr/bin/env bash
# Compiles and measures every Blood/Rust workload pair in workloads/.
# Reports best compile time, best runtime and peak RSS for each side.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BUILD="$ROOT/build"
WORKLOADS="$ROOT/workloads"
mkdir -p "$BUILD"

RUNS="${RUNS:-5}"
COMPILE_RUNS="${COMPILE_RUNS:-3}"
FILTER=()

usage() {
	cat <<'EOF'
usage: ./bench.sh [--list] [WORKLOAD...]

Runs every WORKLOAD pair in workloads/ (<name>.blood, <name>.rs and
<name>.expected), or only the named workloads. Environment:
	RUNS          runtime samples per binary (default 5)
	COMPILE_RUNS  compile samples per language (default 3)
	BLOOD_BIN     blood executable override
	RUSTC         rustc executable override
	CLANG         clang executable override
	LD_LLD        ld.lld executable override
	TIME_BIN      GNU time executable override
EOF
}

list_workloads() {
	local path name
	for path in "$WORKLOADS"/*.blood; do
		name="$(basename "$path" .blood)"
		if [[ -f "$WORKLOADS/$name.rs" && -f "$WORKLOADS/$name.expected" ]]; then
			printf '%-16s %s\n' "$name" "$(<"$WORKLOADS/$name.expected")"
		fi
	done
}

while (($# > 0)); do
	case "$1" in
		-h|--help)
			usage
			exit 0
			;;
		--list)
			list_workloads
			exit 0
			;;
		--)
			shift
			while (($# > 0)); do
				FILTER+=("$1")
				shift
			done
			;;
		-*)
			echo "error: unknown option: $1" >&2
			usage >&2
			exit 2
			;;
		*)
			FILTER+=("$1")
			shift
			;;
	esac
done

export LC_ALL=C

TIME_BIN="${TIME_BIN:-$(type -P time || true)}"
if [[ -z "$TIME_BIN" ]]; then
	TIME_BIN="$(ls -1 /nix/store/*-time-[0-9]*/bin/time 2>/dev/null | sort -V | tail -n1 || true)"
fi
if [[ -z "$TIME_BIN" ]]; then
	echo "error: GNU time not found; install it or set TIME_BIN" >&2
	exit 1
fi

BLOOD_BIN="${BLOOD_BIN:-$(command -v blood || true)}"
if [[ -z "$BLOOD_BIN" && -x "$HOME/.nix-profile/bin/blood" ]]; then
	BLOOD_BIN="$HOME/.nix-profile/bin/blood"
fi
if [[ -z "$BLOOD_BIN" ]]; then
	echo "error: blood not found; add it to PATH or set BLOOD_BIN" >&2
	exit 1
fi

RUSTC_BIN="${RUSTC:-$(command -v rustc || true)}"
if [[ -z "$RUSTC_BIN" ]]; then
	RUSTC_BIN="$(ls -1 /nix/store/*-rust-toolchain-nixpkgs/bin/rustc 2>/dev/null | sort -V | tail -n1 || true)"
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

selected=()
for path in "$WORKLOADS"/*.blood; do
	name="$(basename "$path" .blood)"
	if [[ ! -f "$WORKLOADS/$name.rs" ]]; then
		echo "error: $name has no matching .rs file" >&2
		exit 1
	fi
	if [[ ! -f "$WORKLOADS/$name.expected" ]]; then
		echo "error: $name has no matching .expected file" >&2
		exit 1
	fi
	if ((${#FILTER[@]} == 0)); then
		selected+=("$name")
	else
		for want in "${FILTER[@]}"; do
			if [[ "$name" == "$want" ]]; then
				selected+=("$name")
				break
			fi
		done
	fi
done

if ((${#FILTER[@]} > 0 && ${#selected[@]} == 0)); then
	echo "error: no matching workloads: ${FILTER[*]}" >&2
	exit 1
fi

T_NS=0
T_RSS=0

# Uses GNU time for peak RSS and the monotonic wall clock for elapsed time.
timed_run() {
	local out_file="$1" log_file="$2" rss_file="$3"
	shift 3
	local start end status
	start=$(date +%s%N)
	if "$TIME_BIN" -f '%M' -o "$rss_file" "$@" >"$out_file" 2>"$log_file"; then
		end=$(date +%s%N)
		status=0
	else
		status=$?
		end=$(date +%s%N)
	fi
	T_NS=$((end - start))
	T_RSS="$(cat "$rss_file")"
	return "$status"
}

COMPILE_NS=0
COMPILE_RSS=0

measure_blood_compile() {
	local name="$1" out="$2"
	local best_ns="" best_rss=0
	local i src db log rss
	for ((i = 0; i < COMPILE_RUNS; i++)); do
		src="$BUILD/blood-src-$name"
		db="$BUILD/blood-db-$name"
		rm -rf "$src" "$db"
		mkdir -p "$src"
		cp "$WORKLOADS/$name.blood" "$src/$name.blood"
		printf 'Package { name: "bench" }\n' > "$src/package.blood"
		log="$BUILD/compile-$name-blood.log"
		rss="$BUILD/compile-$name-blood.rss"
		pushd "$src" >/dev/null
		if ! timed_run /dev/null "$log" "$rss" "$BLOOD_BIN" --db "$db" build --release bench.main -o "$out"; then
			popd >/dev/null
			cat "$log" >&2
			echo "error: blood failed to compile $name" >&2
			exit 1
		fi
		popd >/dev/null
		if [[ -z "$best_ns" ]] || ((T_NS < best_ns)); then
			best_ns="$T_NS"
		fi
		if ((T_RSS > best_rss)); then
			best_rss="$T_RSS"
		fi
	done
	COMPILE_NS="$best_ns"
	COMPILE_RSS="$best_rss"
}

measure_rust_compile() {
	local name="$1" out="$2"
	local best_ns="" best_rss=0
	local i log rss
	for ((i = 0; i < COMPILE_RUNS; i++)); do
		log="$BUILD/compile-$name-rust.log"
		rss="$BUILD/compile-$name-rust.rss"
		if ! timed_run /dev/null "$log" "$rss" "$RUSTC_BIN" --edition=2021 -C opt-level=3 -C overflow-checks=yes "${RUST_LINK_ARGS[@]}" "$WORKLOADS/$name.rs" -o "$out"; then
			cat "$log" >&2
			echo "error: rustc failed to compile $name" >&2
			exit 1
		fi
		if [[ -z "$best_ns" ]] || ((T_NS < best_ns)); then
			best_ns="$T_NS"
		fi
		if ((T_RSS > best_rss)); then
			best_rss="$T_RSS"
		fi
	done
	COMPILE_NS="$best_ns"
	COMPILE_RSS="$best_rss"
}

RUN_NS=0
RUN_RSS=0

measure_binary() {
	local name="$1" lang="$2" bin="$3" expected="$4"
	local best_ns="" best_rss=0 output="" i
	local out_file log rss got
	for ((i = 0; i < RUNS; i++)); do
		out_file="$BUILD/run-$name-$lang.out"
		log="$BUILD/run-$name-$lang.err"
		rss="$BUILD/run-$name-$lang.rss"
		if ! timed_run "$out_file" "$log" "$rss" "$bin"; then
			cat "$log" >&2
			echo "error: $name ($lang) exited nonzero" >&2
			exit 1
		fi
		got="$(cat "$out_file")"
		if [[ "$got" != "$expected" ]]; then
			echo "error: $name ($lang) printed '$got', expected '$expected'" >&2
			exit 1
		fi
		if [[ -z "$output" ]]; then
			output="$got"
		elif [[ "$output" != "$got" ]]; then
			echo "error: $name ($lang) is nondeterministic: '$got' vs '$output'" >&2
			exit 1
		fi
		if [[ -z "$best_ns" ]] || ((T_NS < best_ns)); then
			best_ns="$T_NS"
		fi
		if ((T_RSS > best_rss)); then
			best_rss="$T_RSS"
		fi
	done
	RUN_NS="$best_ns"
	RUN_RSS="$best_rss"
}

declare -A BLOOD_COMPILE_NS RUST_COMPILE_NS BLOOD_COMPILE_KB RUST_COMPILE_KB
declare -A BLOOD_RUN_NS RUST_RUN_NS BLOOD_RUN_KB RUST_RUN_KB

for name in "${selected[@]}"; do
	expected="$(<"$WORKLOADS/$name.expected")"
	blood_out="$BUILD/workload-$name-blood"
	rust_out="$BUILD/workload-$name-rust"

	printf 'running %-16s ' "$name" >&2
	measure_blood_compile "$name" "$blood_out"
	BLOOD_COMPILE_NS["$name"]="$COMPILE_NS"
	BLOOD_COMPILE_KB["$name"]="$COMPILE_RSS"

	measure_rust_compile "$name" "$rust_out"
	RUST_COMPILE_NS["$name"]="$COMPILE_NS"
	RUST_COMPILE_KB["$name"]="$COMPILE_RSS"

	measure_binary "$name" blood "$blood_out" "$expected"
	BLOOD_RUN_NS["$name"]="$RUN_NS"
	BLOOD_RUN_KB["$name"]="$RUN_RSS"

	measure_binary "$name" rust "$rust_out" "$expected"
	RUST_RUN_NS["$name"]="$RUN_NS"
	RUST_RUN_KB["$name"]="$RUN_RSS"
	printf 'done\n' >&2
done

ms() {
	awk -v ns="$1" 'BEGIN { printf "%.1f", ns / 1e6 }'
}

mib() {
	awk -v kb="$1" 'BEGIN { printf "%.1f", kb / 1024 }'
}

ratio() {
	awk -v blood="$1" -v rust="$2" 'BEGIN {
		if (blood > 0) printf "%.2fx", rust / blood;
		else printf "-";
	}'
}

print_table() {
	local label="$1" reps="$2"
	local -n b_ns_ref="$3" r_ns_ref="$4" b_kb_ref="$5" r_kb_ref="$6"
	local total_b=0 total_r=0 name b_ns r_ns b_kb r_kb
	printf '\n%s (best of %d, lower is better; ratio is rust / blood)\n' "$label" "$reps"
	printf '%-16s %12s %12s %11s %14s %14s\n' "program" "blood ms" "rust ms" "rust/blood" "blood rss MiB" "rust rss MiB"
	for name in "${selected[@]}"; do
		b_ns="${b_ns_ref[$name]}"
		r_ns="${r_ns_ref[$name]}"
		b_kb="${b_kb_ref[$name]}"
		r_kb="${r_kb_ref[$name]}"
		total_b=$((total_b + b_ns))
		total_r=$((total_r + r_ns))
		printf '%-16s %12s %12s %11s %14s %14s\n' "$name" "$(ms "$b_ns")" "$(ms "$r_ns")" "$(ratio "$b_ns" "$r_ns")" "$(mib "$b_kb")" "$(mib "$r_kb")"
	done
	printf '%-16s %12s %12s %11s %14s %14s\n' "total" "$(ms "$total_b")" "$(ms "$total_r")" "$(ratio "$total_b" "$total_r")" "-" "-"
}

print_table "Compilation" "$COMPILE_RUNS" BLOOD_COMPILE_NS RUST_COMPILE_NS BLOOD_COMPILE_KB RUST_COMPILE_KB
print_table "Execution" "$RUNS" BLOOD_RUN_NS RUST_RUN_NS BLOOD_RUN_KB RUST_RUN_KB
