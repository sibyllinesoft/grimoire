# Lens Benchmark Suite Makefile
# Provides convenient targets for running benchmarks, generating reports, and managing data

.PHONY: all build test clean benchmark report showcase docker-baselines help

# Default target
all: build test

# Build the benchmark suite
build:
	@echo "🔨 Building benchmark suite..."
	cargo build --release
	@echo "✅ Build completed"

# Run tests
test:
	@echo "🧪 Running tests..."
	cargo test --all-features
	@echo "✅ Tests completed"

# Clean build artifacts
clean:
	@echo "🧹 Cleaning build artifacts..."
	cargo clean
	rm -rf benchmark-suite/reports/*
	rm -rf benchmark-suite/data/oss-commits/*
	@echo "✅ Clean completed"

# === BENCHMARK TARGETS ===

# Run all benchmark suites
benchmark: benchmark-all

benchmark-all:
	@echo "🎯 Running complete benchmark suite..."
	cargo run --release --bin benchmark-runner -- run --suite all --jobs 8
	@echo "✅ All benchmarks completed"

# Run specific benchmark suites
benchmark-retrieval:
	@echo "🔍 Running retrieval benchmarks..."
	cargo run --release --bin benchmark-runner -- run --suite retrieval --split dev
	@echo "✅ Retrieval benchmarks completed"

benchmark-patching:
	@echo "🩹 Running patching benchmarks..."
	cargo run --release --bin benchmark-runner -- run --suite spatch --split dev
	@echo "✅ Patching benchmarks completed"

benchmark-impact:
	@echo "📊 Running impact analysis benchmarks..."
	cargo run --release --bin benchmark-runner -- run --suite impact --split dev
	@echo "✅ Impact benchmarks completed"

benchmark-context:
	@echo "📝 Running context packing benchmarks..."
	cargo run --release --bin benchmark-runner -- run --suite context --split dev
	@echo "✅ Context benchmarks completed"

benchmark-graph:
	@echo "🕸️ Running graph query benchmarks..."
	cargo run --release --bin benchmark-runner -- run --suite graph --split dev
	@echo "✅ Graph benchmarks completed"

benchmark-diff:
	@echo "🔀 Running diff benchmarks..."
	cargo run --release --bin benchmark-runner -- run --suite diff --split dev
	@echo "✅ Diff benchmarks completed"

benchmark-qa:
	@echo "🎯 Running QA benchmarks..."
	cargo run --release --bin benchmark-runner -- run --suite qa --split dev
	@echo "✅ QA benchmarks completed"

# Run quick smoke tests (smaller dataset)
benchmark-smoke:
	@echo "💨 Running smoke test benchmarks..."
	cargo run --release --bin benchmark-runner -- run --suite retrieval --split dev --jobs 2 --timeout 30
	@echo "✅ Smoke tests completed"

# === PARAMETER SWEEPS ===

sweep-retrieval:
	@echo "🔄 Running retrieval parameter sweep..."
	cargo run --release --bin benchmark-runner -- sweep --suite retrieval --strategy bayes --trials 25
	@echo "✅ Retrieval sweep completed"

sweep-patching:
	@echo "🔄 Running patching parameter sweep..."
	cargo run --release --bin benchmark-runner -- sweep --suite spatch --strategy grid --trials 50
	@echo "✅ Patching sweep completed"

# === REPORT GENERATION ===

# Generate all report formats
report: report-html report-pdf report-json

report-html:
	@echo "📄 Generating HTML report..."
	@mkdir -p benchmark-suite/reports
	cargo run --release --bin benchmark-runner -- report \
		--from benchmark-suite/reports \
		--out benchmark-suite/reports/comprehensive_report.html \
		--format html
	@echo "✅ HTML report generated: benchmark-suite/reports/comprehensive_report.html"

report-pdf:
	@echo "📑 Generating PDF report..."
	@mkdir -p benchmark-suite/reports
	cargo run --release --bin benchmark-runner -- report \
		--from benchmark-suite/reports \
		--out benchmark-suite/reports/lens_benchmark_report.pdf \
		--format pdf
	@echo "✅ PDF report generated: benchmark-suite/reports/lens_benchmark_report.pdf"

report-json:
	@echo "📊 Generating JSON report..."
	@mkdir -p benchmark-suite/reports
	cargo run --release --bin benchmark-runner -- report \
		--from benchmark-suite/reports \
		--out benchmark-suite/reports/results.json \
		--format json
	@echo "✅ JSON report generated: benchmark-suite/reports/results.json"

# === SHOWCASE SCENARIOS ===

# Run all showcase scenarios
showcase:
	@echo "🎭 Running showcase scenarios..."
	cargo run --release --bin benchmark-runner -- showcase --record --output benchmark-suite/reports/showcase
	@echo "✅ Showcase scenarios completed"

showcase-spatch:
	@echo "🩹 Running spatch rename/move showcase..."
	cargo run --release --bin benchmark-runner -- showcase --scenario spatch-rename-move --record
	@echo "✅ spatch showcase completed"

showcase-impact:
	@echo "📊 Running impact analysis showcase..."
	cargo run --release --bin benchmark-runner -- showcase --scenario impact-test-surfacing --record
	@echo "✅ Impact showcase completed"

# === DATA MANAGEMENT ===

# Mine data from OSS repositories
mine-data:
	@echo "⛏️ Mining data from OSS repositories..."
	@mkdir -p benchmark-suite/data/oss-commits
	cargo run --release --bin benchmark-runner -- mine-data \
		--repos-file benchmark-suite/data/repo-list.txt \
		--output benchmark-suite/data/oss-commits \
		--languages rust,python,javascript,go,java
	@echo "✅ Data mining completed"

# Generate golden datasets from mined data
generate-golden:
	@echo "✨ Generating golden datasets..."
	@mkdir -p benchmark-suite/data/golden-datasets
	cargo run --release --bin benchmark-runner -- generate-golden \
		--input benchmark-suite/data/oss-commits \
		--output benchmark-suite/data/golden-datasets
	@echo "✅ Golden dataset generation completed"

# Validate data quality
validate-data:
	@echo "✅ Validating data quality..."
	cargo run --release --bin benchmark-runner -- validate-data \
		--data-dir benchmark-suite/data/golden-datasets
	@echo "✅ Data validation completed"

# === DOCKER BASELINES ===

# Build all baseline Docker containers
docker-baselines: docker-ripgrep docker-patch docker-comby

docker-ripgrep:
	@echo "🐳 Building ripgrep baseline container..."
	docker build -t lens-bench/ripgrep:latest benchmark-suite/baselines/ripgrep/
	@echo "✅ ripgrep container built"

docker-patch:
	@echo "🐳 Building GNU patch baseline container..."
	docker build -t lens-bench/gnu-patch:latest benchmark-suite/baselines/gnu-patch/
	@echo "✅ GNU patch container built"

docker-comby:
	@echo "🐳 Building comby baseline container..."
	docker build -t lens-bench/comby:latest benchmark-suite/baselines/comby/
	@echo "✅ comby container built"

# Test baseline containers
test-docker:
	@echo "🧪 Testing Docker baseline containers..."
	docker run --rm lens-bench/ripgrep:latest --version
	docker run --rm lens-bench/gnu-patch:latest --version
	docker run --rm lens-bench/comby:latest --version
	@echo "✅ Docker containers tested successfully"

# === INTEGRATION WITH MAIN PROJECT ===

# Build everything (benchmark suite + main lens tools)
build-all:
	@echo "🔨 Building lens tools and benchmark suite..."
	cargo build --release --all
	@echo "✅ Complete build finished"

# Run lens tools tests + benchmark tests
test-all:
	@echo "🧪 Running all tests (lens tools + benchmarks)..."
	cargo test --workspace
	@echo "✅ All tests completed"

# === CI/CD TARGETS ===

# CI smoke test (fast subset for PR validation)
ci-test:
	@echo "🚀 Running CI smoke tests..."
	cargo test --release --all
	cargo run --release --bin benchmark-runner -- run --suite retrieval --split dev --jobs 1 --timeout 60
	@echo "✅ CI tests completed"

# Full CI benchmark run (for main branch)
ci-benchmark:
	@echo "🚀 Running full CI benchmark..."
	cargo run --release --bin benchmark-runner -- run --suite all --split eval --jobs 4
	cargo run --release --bin benchmark-runner -- report --format json --out ci-results.json
	@echo "✅ CI benchmark completed"

# === DEVELOPMENT HELPERS ===

# Format code
fmt:
	@echo "🎨 Formatting code..."
	cargo fmt --all
	@echo "✅ Code formatting completed"

# Lint code
lint:
	@echo "🔍 Linting code..."
	cargo clippy --all-features --all-targets -- -D warnings
	@echo "✅ Linting completed"

# Security audit
audit:
	@echo "🔒 Running security audit..."
	cargo audit
	@echo "✅ Security audit completed"

# Update dependencies
update:
	@echo "📦 Updating dependencies..."
	cargo update
	@echo "✅ Dependencies updated"

# === UTILITY TARGETS ===

# Show benchmark status
status:
	@echo "📊 Benchmark Suite Status"
	@echo "========================="
	@echo "Lens tools available:"
	@cargo run --bin sripgrep -- --version 2>/dev/null && echo "  ✅ sripgrep" || echo "  ❌ sripgrep"
	@cargo run --bin scontext -- --version 2>/dev/null && echo "  ✅ scontext" || echo "  ❌ scontext"
	@cargo run --bin spatch -- --version 2>/dev/null && echo "  ✅ spatch" || echo "  ❌ spatch"
	@cargo run --bin simpact -- --version 2>/dev/null && echo "  ✅ simpact" || echo "  ❌ simpact"
	@cargo run --bin sgraph -- --version 2>/dev/null && echo "  ✅ sgraph" || echo "  ❌ sgraph"
	@echo ""
	@echo "Baseline tools:"
	@which rg >/dev/null 2>&1 && echo "  ✅ ripgrep" || echo "  ❌ ripgrep (install with: cargo install ripgrep)"
	@which patch >/dev/null 2>&1 && echo "  ✅ GNU patch" || echo "  ❌ GNU patch"
	@which git >/dev/null 2>&1 && echo "  ✅ git" || echo "  ❌ git"
	@which comby >/dev/null 2>&1 && echo "  ✅ comby" || echo "  ❌ comby (optional)"
	@echo ""
	@echo "Docker:"
	@docker --version >/dev/null 2>&1 && echo "  ✅ Docker available" || echo "  ❌ Docker not available"
	@echo ""
	@echo "Recent results:"
	@find benchmark-suite/reports -name "*.json" -type f -exec ls -la {} \; 2>/dev/null | head -3 || echo "  No results found"

# Clean everything (including lens tools)
clean-all:
	@echo "🧹 Cleaning everything..."
	cargo clean
	rm -rf target/
	rm -rf benchmark-suite/reports/*
	rm -rf benchmark-suite/data/oss-commits/*
	@echo "✅ Deep clean completed"

# Install required tools
install-deps:
	@echo "📦 Installing required dependencies..."
	cargo install ripgrep
	@echo "Installing system dependencies..."
	@echo "Please install manually:"
	@echo "  - Docker: https://docs.docker.com/get-docker/"
	@echo "  - asciinema: pip install asciinema"
	@echo "  - GNU patch: usually pre-installed on Unix systems"
	@echo "✅ Dependency installation completed"

# === HELP ===

help:
	@echo "Lens Benchmark Suite - Available Targets"
	@echo "========================================"
	@echo ""
	@echo "🔨 Building:"
	@echo "  build              - Build benchmark suite"
	@echo "  build-all          - Build lens tools + benchmark suite" 
	@echo "  test               - Run tests"
	@echo "  test-all           - Run all tests (lens + benchmarks)"
	@echo "  clean              - Clean benchmark artifacts"
	@echo "  clean-all          - Clean everything including lens tools"
	@echo ""
	@echo "🎯 Benchmarks:"
	@echo "  benchmark-all      - Run complete benchmark suite"
	@echo "  benchmark-retrieval - Run retrieval benchmarks (sripgrep)"
	@echo "  benchmark-patching - Run patching benchmarks (spatch)"
	@echo "  benchmark-impact   - Run impact analysis (simpact)"
	@echo "  benchmark-context  - Run context packing (scontext)"
	@echo "  benchmark-graph    - Run graph queries (sgraph)"
	@echo "  benchmark-diff     - Run diff benchmarks (sdiffx)"
	@echo "  benchmark-qa       - Run QA benchmarks (sqa)"
	@echo "  benchmark-smoke    - Quick smoke tests"
	@echo ""
	@echo "🔄 Parameter Sweeps:"
	@echo "  sweep-retrieval    - Parameter sweep for retrieval"
	@echo "  sweep-patching     - Parameter sweep for patching"
	@echo ""
	@echo "📄 Reports:"
	@echo "  report             - Generate all report formats"
	@echo "  report-html        - Generate HTML report"
	@echo "  report-pdf         - Generate PDF report"
	@echo "  report-json        - Generate JSON report"
	@echo ""
	@echo "🎭 Showcase:"
	@echo "  showcase           - Run all showcase scenarios"
	@echo "  showcase-spatch    - Run spatch showcase"
	@echo "  showcase-impact    - Run impact analysis showcase"
	@echo ""
	@echo "⛏️ Data:"
	@echo "  mine-data          - Mine OSS commit data"
	@echo "  generate-golden    - Generate golden datasets"
	@echo "  validate-data      - Validate data quality"
	@echo ""
	@echo "🐳 Docker:"
	@echo "  docker-baselines   - Build all baseline containers"
	@echo "  test-docker        - Test Docker containers"
	@echo ""
	@echo "🚀 CI/CD:"
	@echo "  ci-test            - Fast CI tests"
	@echo "  ci-benchmark       - Full CI benchmark"
	@echo ""
	@echo "🛠️ Development:"
	@echo "  fmt                - Format code"
	@echo "  lint               - Lint code"
	@echo "  audit              - Security audit"
	@echo "  update             - Update dependencies"
	@echo ""
	@echo "ℹ️ Utilities:"
	@echo "  status             - Show system status"
	@echo "  install-deps       - Install required tools"
	@echo "  help               - Show this help"

# Set default shell for better error handling
SHELL := /bin/bash
.SHELLFLAGS := -eu -o pipefail -c

# Variables
CARGO_FLAGS := --release
BENCHMARK_JOBS := 8
REPORTS_DIR := benchmark-suite/reports
DATA_DIR := benchmark-suite/data