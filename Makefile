CARGO_WRAPPER := $(shell command -v sccache >/dev/null 2>&1 && echo "RUSTC_WRAPPER=sccache")

.PHONY: fmt fmt-check clippy test check build release actionlint

fmt:
	cargo fmt

fmt-check:
	cargo fmt --check

clippy:
	$(CARGO_WRAPPER) cargo clippy --workspace --all-targets -- -D warnings

test:
	$(CARGO_WRAPPER) cargo test --workspace

check: fmt-check clippy test

build:
	$(CARGO_WRAPPER) cargo build -p rtbls

release:
	$(CARGO_WRAPPER) cargo build --release -p rtbls

actionlint:
	actionlint .github/workflows/*.yml
