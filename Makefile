# Makefile for grimoire lens toolkit
#
# This Makefile provides build and test automation for the grimoire lens toolkit,
# supporting development workflows, CI/CD, and comprehensive testing.

# Project configuration
PROJECT_NAME := grimoire
VERSION := $(shell grep '^version' Cargo.toml | sed 's/.*"\(.*\)".*/\1/')
RUST_VERSION := $(shell rustc --version | cut -d' ' -f2)

# Directory paths
PROJECT_ROOT := $(shell pwd)
TEST_DIR := $(PROJECT_ROOT)/tests
BIN_DIR := $(PROJECT_ROOT)/target/release
DEBUG_BIN_DIR := $(PROJECT_ROOT)/target/debug
DOCS_DIR := $(PROJECT_ROOT)/target/doc

# Lens tools that should be available
LENS_TOOLS := sripgrep scontext simpact sgraph spatch sqa sdiffx srefactor sdoc shealth

# Build configuration
CARGO_BUILD_FLAGS := --release
CARGO_TEST_FLAGS := --workspace
CARGO_BENCH_FLAGS := --workspace

# Colors for output
RED := \033[0;31m
GREEN := \033[0;32m
YELLOW := \033[1;33m
BLUE := \033[0;34m
NC := \033[0m

# Default target
.DEFAULT_GOAL := help

# Environment detection
OS := $(shell uname -s)
ARCH := $(shell uname -m)

# Test environment
TEST_ENV_FILE := $(TEST_DIR)/.env.test
SPI_URL := http://localhost:3000/v1/spi
RUST_BACKTRACE := 1

.PHONY: help info clean build build-debug install test test-integration test-benchmarks \
        test-cross-lang test-golden test-sla setup-test-env validate-env \
        bench bench-all bench-spi bench-stress check lint fmt fmt-check \
        doc doc-open coverage release audit security \
        run-sripgrep run-scontext run-simpact mock-spi docker-build docker-test

##@ Help

help: ## Display this help
	@echo "$(GREEN)grimoire lens toolkit - Build and Test Automation$(NC)"
	@echo
	@echo "$(BLUE)Project:$(NC) $(PROJECT_NAME) v$(VERSION)"
	@echo "$(BLUE)Rust:$(NC)    $(RUST_VERSION)"
	@echo "$(BLUE)OS/Arch:$(NC) $(OS)/$(ARCH)"
	@echo
	@awk 'BEGIN {FS = ":.*##"; printf "\nUsage:\n  make $(YELLOW)<target>$(NC)\n"} /^[a-zA-Z_0-9-]+:.*?##/ { printf "  $(BLUE)%-20s$(NC) %s\n", $$1, $$2 } /^##@/ { printf "\n$(GREEN)%s$(NC)\n", substr($$0, 5) } ' $(MAKEFILE_LIST)

info: ## Display project information
	@echo "$(GREEN)Project Information$(NC)"
	@echo "  Name:           $(PROJECT_NAME)"
	@echo "  Version:        $(VERSION)"
	@echo "  Rust Version:   $(RUST_VERSION)"
	@echo "  OS/Arch:        $(OS)/$(ARCH)"
	@echo "  Project Root:   $(PROJECT_ROOT)"
	@echo "  Binary Dir:     $(BIN_DIR)"
	@echo "  Test Dir:       $(TEST_DIR)"
	@echo
	@echo "$(GREEN)Lens Tools$(NC)"
	@for tool in $(LENS_TOOLS); do \
		if [ -x "$(BIN_DIR)/$$tool" ]; then \
			echo "  ✅ $$tool (release)"; \
		elif [ -x "$(DEBUG_BIN_DIR)/$$tool" ]; then \
			echo "  ⚠️  $$tool (debug only)"; \
		else \
			echo "  ❌ $$tool (missing)"; \
		fi; \
	done
	@echo
	@echo "$(GREEN)Environment$(NC)"
	@echo "  SPI URL:        $(SPI_URL)"
	@echo "  Rust Backtrace: $(RUST_BACKTRACE)"
	@echo "  Test Env File:  $(TEST_ENV_FILE)"

##@ Build

clean: ## Clean build artifacts
	@echo "$(YELLOW)Cleaning build artifacts...$(NC)"
	cargo clean
	rm -rf $(TEST_DIR)/test_data/temp/*
	rm -rf $(TEST_DIR)/test_data/benchmarks/results/*
	@echo "$(GREEN)Clean completed$(NC)"

build: ## Build all lens tools in release mode
	@echo "$(YELLOW)Building lens tools (release)...$(NC)"
	cargo build $(CARGO_BUILD_FLAGS)
	@echo "$(GREEN)Build completed$(NC)"
	@$(MAKE) --no-print-directory info

build-debug: ## Build all lens tools in debug mode
	@echo "$(YELLOW)Building lens tools (debug)...$(NC)"
	cargo build
	@echo "$(GREEN)Debug build completed$(NC)"

install: build ## Install lens tools to system (requires sudo)
	@echo "$(YELLOW)Installing lens tools to system...$(NC)"
	@for tool in $(LENS_TOOLS); do \
		if [ -x "$(BIN_DIR)/$$tool" ]; then \
			echo "Installing $$tool..."; \
			sudo cp "$(BIN_DIR)/$$tool" /usr/local/bin/; \
		else \
			echo "$(RED)Error: $$tool not found in $(BIN_DIR)$(NC)"; \
			exit 1; \
		fi; \
	done
	@echo "$(GREEN)Installation completed$(NC)"

##@ Testing

setup-test-env: ## Set up comprehensive test environment
	@echo "$(YELLOW)Setting up test environment...$(NC)"
	@if [ -x "$(TEST_DIR)/scripts/setup_test_env.sh" ]; then \
		$(TEST_DIR)/scripts/setup_test_env.sh; \
	else \
		echo "$(RED)Error: setup script not found$(NC)"; \
		exit 1; \
	fi

validate-env: ## Validate test environment setup
	@echo "$(YELLOW)Validating test environment...$(NC)"
	@if [ -x "$(TEST_DIR)/test_data/fixtures/validate_env.sh" ]; then \
		$(TEST_DIR)/test_data/fixtures/validate_env.sh; \
	else \
		echo "$(RED)Error: validation script not found$(NC)"; \
		exit 1; \
	fi

test: build-debug setup-test-env ## Run all tests
	@echo "$(YELLOW)Running all tests...$(NC)"
	RUST_BACKTRACE=$(RUST_BACKTRACE) cargo test $(CARGO_TEST_FLAGS)
	@echo "$(GREEN)All tests completed$(NC)"

test-integration: build-debug setup-test-env ## Run integration tests only
	@echo "$(YELLOW)Running integration tests...$(NC)"
	cd $(TEST_DIR) && RUST_BACKTRACE=$(RUST_BACKTRACE) cargo test --test integration_tests
	@echo "$(GREEN)Integration tests completed$(NC)"

test-benchmarks: build validate-env ## Run benchmark tests
	@echo "$(YELLOW)Running benchmark tests...$(NC)"
	cd $(TEST_DIR) && RUST_BACKTRACE=$(RUST_BACKTRACE) cargo test --test benchmark_tests
	@echo "$(GREEN)Benchmark tests completed$(NC)"

test-cross-lang: build-debug setup-test-env ## Run cross-language tests
	@echo "$(YELLOW)Running cross-language tests...$(NC)"
	cd $(TEST_DIR) && ENABLE_PYTHON_TESTS=true ENABLE_JAVASCRIPT_TESTS=true cargo test cross_language
	@echo "$(GREEN)Cross-language tests completed$(NC)"

test-golden: build-debug setup-test-env ## Run golden file tests (deterministic output validation)
	@echo "$(YELLOW)Running golden file tests...$(NC)"
	cd $(TEST_DIR) && cargo test golden
	@echo "$(GREEN)Golden file tests completed$(NC)"

test-golden-update: build-debug setup-test-env ## Update golden files (use when output format changes)
	@echo "$(YELLOW)Updating golden files...$(NC)"
	cd $(TEST_DIR) && UPDATE_GOLDEN_FILES=1 cargo test golden
	@echo "$(GREEN)Golden files updated$(NC)"

test-sla: build validate-env ## Run SLA compliance tests (750ms response time, 64KB payload)
	@echo "$(YELLOW)Running SLA compliance tests...$(NC)"
	cd $(TEST_DIR) && STRICT_SLA=true cargo test sla
	@echo "$(GREEN)SLA compliance tests completed$(NC)"

##@ Benchmarking

bench: build validate-env ## Run performance benchmarks
	@echo "$(YELLOW)Running performance benchmarks...$(NC)"
	cd $(TEST_DIR) && cargo bench
	@echo "$(GREEN)Benchmarks completed$(NC)"

bench-all: build validate-env ## Run comprehensive benchmarks (all tools, all scenarios)
	@echo "$(YELLOW)Running comprehensive benchmarks...$(NC)"
	cd $(TEST_DIR) && cargo bench -- --verbose
	@echo "$(GREEN)Comprehensive benchmarks completed$(NC)"

bench-spi: build validate-env ## Run SPI client benchmarks only
	@echo "$(YELLOW)Running SPI client benchmarks...$(NC)"
	cd $(TEST_DIR) && cargo bench spi_client
	@echo "$(GREEN)SPI client benchmarks completed$(NC)"

bench-stress: build validate-env ## Run stress tests and concurrent load benchmarks
	@echo "$(YELLOW)Running stress tests...$(NC)"
	cd $(TEST_DIR) && cargo bench stress_test
	@echo "$(GREEN)Stress tests completed$(NC)"

##@ Code Quality

check: ## Run Rust checks (clippy, fmt, etc.)
	@echo "$(YELLOW)Running Rust checks...$(NC)"
	cargo check --workspace
	cargo clippy --workspace -- -D warnings
	@echo "$(GREEN)Checks completed$(NC)"

lint: ## Run linting (clippy with strict settings)
	@echo "$(YELLOW)Running linting...$(NC)"
	cargo clippy --workspace --all-targets --all-features -- -D warnings -D clippy::all -D clippy::pedantic
	@echo "$(GREEN)Linting completed$(NC)"

fmt: ## Format code
	@echo "$(YELLOW)Formatting code...$(NC)"
	cargo fmt --all
	@echo "$(GREEN)Code formatted$(NC)"

fmt-check: ## Check code formatting
	@echo "$(YELLOW)Checking code formatting...$(NC)"
	cargo fmt --all -- --check
	@echo "$(GREEN)Formatting check completed$(NC)"

##@ Documentation

doc: ## Generate documentation
	@echo "$(YELLOW)Generating documentation...$(NC)"
	cargo doc --workspace --no-deps --document-private-items
	@echo "$(GREEN)Documentation generated at $(DOCS_DIR)$(NC)"

doc-open: doc ## Generate and open documentation
	@echo "$(YELLOW)Opening documentation...$(NC)"
	cargo doc --workspace --no-deps --document-private-items --open

##@ Coverage and Security

coverage: ## Generate test coverage report (requires tarpaulin)
	@echo "$(YELLOW)Generating coverage report...$(NC)"
	@if command -v cargo-tarpaulin >/dev/null 2>&1; then \
		cargo tarpaulin --workspace --timeout 120 --out Html --output-dir target/coverage; \
		echo "$(GREEN)Coverage report generated at target/coverage/tarpaulin-report.html$(NC)"; \
	else \
		echo "$(RED)cargo-tarpaulin not installed. Install with: cargo install cargo-tarpaulin$(NC)"; \
		exit 1; \
	fi

audit: ## Run security audit
	@echo "$(YELLOW)Running security audit...$(NC)"
	@if command -v cargo-audit >/dev/null 2>&1; then \
		cargo audit; \
		echo "$(GREEN)Security audit completed$(NC)"; \
	else \
		echo "$(RED)cargo-audit not installed. Install with: cargo install cargo-audit$(NC)"; \
		exit 1; \
	fi

security: audit ## Run comprehensive security checks
	@echo "$(YELLOW)Running comprehensive security checks...$(NC)"
	@if command -v cargo-audit >/dev/null 2>&1; then \
		cargo audit --deny warnings; \
	fi
	@if command -v cargo-deny >/dev/null 2>&1; then \
		cargo deny check; \
	fi
	@echo "$(GREEN)Security checks completed$(NC)"

##@ Tool Execution

run-sripgrep: build ## Run sripgrep with sample query
	@echo "$(YELLOW)Running sripgrep...$(NC)"
	$(BIN_DIR)/sripgrep --spi-url $(SPI_URL) --format jsonl "function"

run-scontext: build ## Run scontext with sample reference
	@echo "$(YELLOW)Running scontext...$(NC)"
	$(BIN_DIR)/scontext --spi-url $(SPI_URL) --format jsonl "rust:main:src/main.rs:10:1"

run-simpact: build ## Run simpact with sample analysis
	@echo "$(YELLOW)Running simpact...$(NC)"
	$(BIN_DIR)/simpact --spi-url $(SPI_URL) --format jsonl "main.rs"

##@ Mock Services

mock-spi: ## Start mock SPI server for testing (requires Python)
	@echo "$(YELLOW)Starting mock SPI server...$(NC)"
	@if command -v python3 >/dev/null 2>&1; then \
		cd $(TEST_DIR)/test_data/fixtures && python3 -m http.server 3000; \
	else \
		echo "$(RED)Python 3 required for mock SPI server$(NC)"; \
		exit 1; \
	fi

##@ Docker

docker-build: ## Build Docker image for testing
	@echo "$(YELLOW)Building Docker image...$(NC)"
	docker build -t $(PROJECT_NAME):$(VERSION) .
	@echo "$(GREEN)Docker image built: $(PROJECT_NAME):$(VERSION)$(NC)"

docker-test: docker-build ## Run tests in Docker container
	@echo "$(YELLOW)Running tests in Docker...$(NC)"
	docker run --rm -v $(PROJECT_ROOT):/workspace -w /workspace $(PROJECT_NAME):$(VERSION) make test
	@echo "$(GREEN)Docker tests completed$(NC)"

##@ Release

release: clean check test doc ## Prepare release build with full validation
	@echo "$(YELLOW)Preparing release build...$(NC)"
	cargo build --release
	@echo "$(GREEN)Release build completed$(NC)"
	@echo
	@echo "$(GREEN)Release Summary$(NC)"
	@echo "  Version: $(VERSION)"
	@echo "  Binaries:"
	@for tool in $(LENS_TOOLS); do \
		if [ -x "$(BIN_DIR)/$$tool" ]; then \
			size=$$(ls -lh "$(BIN_DIR)/$$tool" | awk '{print $$5}'); \
			echo "    ✅ $$tool ($$size)"; \
		fi; \
	done

##@ CI/CD Support

ci-setup: ## Set up CI environment
	@echo "$(YELLOW)Setting up CI environment...$(NC)"
	rustup component add clippy rustfmt
	@if ! command -v cargo-tarpaulin >/dev/null 2>&1; then \
		cargo install cargo-tarpaulin; \
	fi
	@if ! command -v cargo-audit >/dev/null 2>&1; then \
		cargo install cargo-audit; \
	fi
	$(MAKE) setup-test-env
	@echo "$(GREEN)CI environment setup completed$(NC)"

ci-test: ci-setup ## Run CI test suite
	@echo "$(YELLOW)Running CI test suite...$(NC)"
	$(MAKE) fmt-check
	$(MAKE) lint
	$(MAKE) test
	$(MAKE) test-sla
	$(MAKE) bench
	@echo "$(GREEN)CI test suite completed$(NC)"

ci-coverage: ci-setup ## Generate CI coverage report
	@echo "$(YELLOW)Generating CI coverage report...$(NC)"
	$(MAKE) coverage
	@echo "$(GREEN)CI coverage report completed$(NC)"

##@ Development Helpers

dev-setup: ## Set up development environment
	@echo "$(YELLOW)Setting up development environment...$(NC)"
	rustup component add clippy rustfmt rust-src
	cargo install cargo-watch cargo-expand cargo-tarpaulin cargo-audit
	$(MAKE) setup-test-env
	@echo "$(GREEN)Development environment setup completed$(NC)"

dev-watch: ## Watch for changes and run tests
	@echo "$(YELLOW)Watching for changes...$(NC)"
	cargo watch -x "test --workspace"

dev-watch-check: ## Watch for changes and run checks
	@echo "$(YELLOW)Watching for changes (checks only)...$(NC)"
	cargo watch -x check -x clippy

##@ Maintenance

update-deps: ## Update dependencies
	@echo "$(YELLOW)Updating dependencies...$(NC)"
	cargo update
	@echo "$(GREEN)Dependencies updated$(NC)"

tree: ## Show dependency tree
	cargo tree

outdated: ## Check for outdated dependencies (requires cargo-outdated)
	@if command -v cargo-outdated >/dev/null 2>&1; then \
		cargo outdated; \
	else \
		echo "$(RED)cargo-outdated not installed. Install with: cargo install cargo-outdated$(NC)"; \
	fi

##@ Debug Information

debug-env: ## Show debug environment information
	@echo "$(GREEN)Debug Environment Information$(NC)"
	@echo "Makefile Variables:"
	@echo "  PROJECT_NAME    = $(PROJECT_NAME)"
	@echo "  VERSION         = $(VERSION)"
	@echo "  RUST_VERSION    = $(RUST_VERSION)"
	@echo "  PROJECT_ROOT    = $(PROJECT_ROOT)"
	@echo "  TEST_DIR        = $(TEST_DIR)"
	@echo "  BIN_DIR         = $(BIN_DIR)"
	@echo "  DEBUG_BIN_DIR   = $(DEBUG_BIN_DIR)"
	@echo "  SPI_URL         = $(SPI_URL)"
	@echo
	@echo "Environment Variables:"
	@env | grep -E '^(RUST_|CARGO_|LENS_)' | sort
	@echo
	@echo "Tool Paths:"
	@for tool in $(LENS_TOOLS); do \
		echo -n "  $$tool: "; \
		if [ -x "$(BIN_DIR)/$$tool" ]; then \
			echo "$(BIN_DIR)/$$tool"; \
		elif [ -x "$(DEBUG_BIN_DIR)/$$tool" ]; then \
			echo "$(DEBUG_BIN_DIR)/$$tool (debug)"; \
		else \
			echo "not found"; \
		fi; \
	done