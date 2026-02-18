# ============================================================================
# NeuroLang Makefile
# Usage: make <target>
# ============================================================================

.PHONY: all check test lint fmt clean build run docker help

# Default target
all: check test lint

# ── Build & Check ──────────────────────────────────────────

check: ## Cargo check (fast compile verification)
	cargo check --all-targets

build: ## Build release binary
	cargo build --release
	@echo "✓ Binary: target/release/neurolang"

# ── Testing ────────────────────────────────────────────────

test: test-rust test-python ## Run all tests

test-rust: ## Run Rust tests only
	cargo test --all-targets

test-python: ## Run Python tests only
	python3 -m pytest tests/ -v --tb=short

test-watch: ## Watch mode — re-run tests on file change
	cargo watch -x test

coverage: ## Generate test coverage report
	cargo tarpaulin --out Html --output-dir coverage/
	@echo "✓ Coverage report: coverage/tarpaulin-report.html"

# ── Code Quality ───────────────────────────────────────────

lint: lint-rust lint-python ## Run all linters

lint-rust: ## Clippy lints
	cargo clippy --all-targets -- -W clippy::all

lint-python: ## Ruff linter
	python3 -m ruff check neurolang/ tests/

fmt: fmt-rust fmt-python ## Format all code

fmt-rust: ## Format Rust code
	cargo fmt

fmt-python: ## Format Python code
	python3 -m ruff format neurolang/ tests/

# ── Running ────────────────────────────────────────────────

run: ## Compile and run example (usage: make run FILE=examples/hello.nl)
	cargo run -- compile $(FILE) -o build/ -v

run-example: build ## Run the hello_consciousness example
	./target/release/neurolang compile specs/examples/01_hello_consciousness.nl -o build/ -v
	python3 build/01_hello_consciousness.py

# ── Benchmarks ─────────────────────────────────────────────

bench: ## Run benchmarks
	cargo bench

bench-phi: ## Benchmark Phi calculation
	python3 -m pytest benchmarks/ -v --benchmark-only

# ── Docker ─────────────────────────────────────────────────

docker-build: ## Build dev Docker image
	docker build -t neurolang-dev .

docker-run: ## Run dev container with source mounted
	docker run -it -v $(PWD):/workspace neurolang-dev

docker-research: ## Build research Docker image (includes Jupyter)
	docker build --target research -t neurolang-research .

docker-jupyter: docker-research ## Start Jupyter notebook server
	docker run -it -p 8888:8888 -v $(PWD):/workspace neurolang-research

# ── Cleanup ────────────────────────────────────────────────

clean: ## Remove build artifacts
	cargo clean
	rm -rf build/ coverage/ __pycache__/
	find . -type d -name __pycache__ -exec rm -rf {} + 2>/dev/null || true
	find . -name "*.pyc" -delete 2>/dev/null || true

# ── Setup ──────────────────────────────────────────────────

setup: ## First-time project setup
	@echo "⚡ NeuroLang Setup"
	@echo "  Checking Rust..."
	@rustc --version
	@echo "  Checking Python..."
	@python3 --version
	@echo "  Installing Python deps..."
	pip3 install -e ".[dev]" || pip3 install torch numpy networkx pytest ruff
	@echo "  Fetching Rust deps..."
	cargo fetch
	@echo "  Running tests..."
	cargo test
	@echo "✓ Setup complete!"

# ── Info ───────────────────────────────────────────────────

status: ## Show project status
	@echo "⚡ NeuroLang Status"
	@echo "  Rust:   $$(rustc --version)"
	@echo "  Cargo:  $$(cargo --version)"
	@echo "  Python: $$(python3 --version)"
	@echo "  Tests:  $$(cargo test 2>&1 | grep 'test result' | head -1)"
	@echo "  Lines:  $$(find src -name '*.rs' | xargs cat | wc -l) Rust / $$(find neurolang -name '*.py' | xargs cat | wc -l) Python"
	@echo "  Git:    $$(git log --oneline -1 2>/dev/null || echo 'not initialized')"

help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | sort | \
		awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-18s\033[0m %s\n", $$1, $$2}'
