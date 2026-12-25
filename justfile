set indentation := "\t"

# Show available recipes.
default:
	@just --list

# Run every Blood/Rust comparison workload.
bench:
	./bench.sh

# Run one or more named workloads.
bench-one *names:
	./bench.sh {{names}}

# List the workloads and expected outputs.
bench-list:
	./bench.sh --list
