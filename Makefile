ifeq ($(OS),Windows_NT)
PYTHON ?= python
else
PYTHON ?= python3
endif

.PHONY: build test verify fixtures differential randomized demo lint
build:
	cd lean && lake build
	cargo build --locked --workspace

verify:
	$(PYTHON) scripts/verify.py

test: verify
	cargo test --locked --workspace

fixtures:
	cargo run --locked -p proofboy-fixtures

differential:
	cd lean && lake build proofboy
	cargo test --locked -p proofboy-reference --test differential

randomized:
	cd lean && lake build proofboy
	cargo test --locked -p proofboy-reference --test randomized

demo:
	cd lean && lake build proofboy
	cargo run --locked -p proofboy-simulator -- $(ARGS)

lint:
	cargo fmt --all -- --check
	cargo clippy --locked --workspace --all-targets -- -D warnings
