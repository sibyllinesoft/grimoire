# Grimoire Research Reproducibility Makefile
# Complete automation for reproducing paper results

# Configuration
CONTAINER_NAME = grimoire-bench
IMAGE_NAME = grimoire-research/grimoire-bench:latest
RESULTS_DIR = results/reproduction
VALIDATION_TOLERANCE = 0.02

# Default target
.PHONY: help
help:
	@echo "=== Grimoire Research Reproducibility ==="
	@echo ""
	@echo "Quick Start Commands:"
	@echo "  make build-reproducibility  # Build Grimoire-bench container"
	@echo "  make reproduce-all          # Complete reproduction pipeline"
	@echo "  make validate-reproduction  # Validate results against paper"
	@echo ""
	@echo "Reproduction Levels:"
	@echo "  make reproduce-quick        # Key results only (5 min)"
	@echo "  make reproduce-full         # Complete evaluation (2 hours)"
	@echo "  make reproduce-extended     # Extended analysis (4 hours)"
	@echo ""
	@echo "Validation and Testing:"
	@echo "  make validate-baselines     # Validate baseline implementations"
	@echo "  make validate-datasets      # Validate dataset integrity"
	@echo "  make system-check           # Comprehensive system validation"
	@echo ""
	@echo "Development and Debugging:"
	@echo "  make build-dev             # Development container"
	@echo "  make shell                 # Interactive container shell"
	@echo "  make debug-reproduction    # Debug mode with verbose output"
	@echo "  make clean                 # Clean up containers and results"

# Container management
.PHONY: build-reproducibility
build-reproducibility:
	@echo "🐳 Building Grimoire-bench reproducibility container..."
	docker build -t $(IMAGE_NAME) -f Dockerfile .
	@echo "✅ Container built successfully"
	@make validate-container

.PHONY: build-dev
build-dev:
	@echo "🐳 Building development container with debugging tools..."
	docker build -t $(IMAGE_NAME)-dev \
		--build-arg INCLUDE_DEV_TOOLS=true \
		--build-arg ENABLE_DEBUGGING=true \
		-f Dockerfile .

.PHONY: validate-container
validate-container:
	@echo "🔍 Validating container installation..."
	docker run --rm $(IMAGE_NAME) validate-installation
	@echo "✅ Container validation passed"

# Reproduction pipeline
.PHONY: reproduce-all
reproduce-all: build-reproducibility
	@echo "🚀 Starting complete reproduction pipeline..."
	@make reproduce-quick
	@make reproduce-full
	@make validate-reproduction
	@echo "🎯 Complete reproduction finished successfully"

.PHONY: reproduce-quick
reproduce-quick:
	@echo "⚡ Running quick reproduction (key results only)..."
	@mkdir -p $(RESULTS_DIR)
	docker run --rm \
		-v $(PWD)/$(RESULTS_DIR):/home/researcher/grimoire-bench/results \
		--name $(CONTAINER_NAME)-quick \
		$(IMAGE_NAME) \
		reproduce-quick
	@echo "✅ Quick reproduction completed"
	@make validate-quick-results

.PHONY: reproduce-full
reproduce-full:
	@echo "🔬 Running full reproduction (all experiments)..."
	@mkdir -p $(RESULTS_DIR)
	docker run --rm \
		-v $(PWD)/$(RESULTS_DIR):/home/researcher/grimoire-bench/results \
		-v $(PWD)/logs:/home/researcher/grimoire-bench/logs \
		--name $(CONTAINER_NAME)-full \
		--memory=8g \
		--cpus=4 \
		$(IMAGE_NAME) \
		reproduce-full
	@echo "✅ Full reproduction completed"
	@make validate-full-results

.PHONY: reproduce-extended
reproduce-extended:
	@echo "📊 Running extended analysis..."
	@mkdir -p $(RESULTS_DIR)
	docker run --rm \
		-v $(PWD)/$(RESULTS_DIR):/home/researcher/grimoire-bench/results \
		-v $(PWD)/logs:/home/researcher/grimoire-bench/logs \
		--name $(CONTAINER_NAME)-extended \
		--memory=12g \
		--cpus=6 \
		$(IMAGE_NAME) \
		reproduce-extended
	@echo "✅ Extended analysis completed"

.PHONY: reproduce-statistics
reproduce-statistics:
	@echo "📈 Reproducing statistical analysis..."
	docker run --rm \
		-v $(PWD)/$(RESULTS_DIR):/home/researcher/grimoire-bench/results \
		--name $(CONTAINER_NAME)-stats \
		$(IMAGE_NAME) \
		reproduce-statistics
	@echo "✅ Statistical analysis completed"

# Validation commands
.PHONY: validate-reproduction
validate-reproduction:
	@echo "🔍 Validating reproduction results against paper..."
	docker run --rm \
		-v $(PWD)/$(RESULTS_DIR):/home/researcher/grimoire-bench/results \
		$(IMAGE_NAME) \
		validate-results --tolerance=$(VALIDATION_TOLERANCE)
	@echo "✅ Reproduction validation passed"

.PHONY: validate-quick-results
validate-quick-results:
	@echo "🔍 Validating quick reproduction results..."
	@python3 scripts/validate_quick_results.py $(RESULTS_DIR)

.PHONY: validate-full-results
validate-full-results:
	@echo "🔍 Validating full reproduction results..."
	@python3 scripts/validate_full_results.py $(RESULTS_DIR)

.PHONY: validate-baselines
validate-baselines:
	@echo "🔍 Validating baseline implementations..."
	docker run --rm $(IMAGE_NAME) validate-baselines
	@echo "✅ Baseline validation passed"

.PHONY: validate-datasets
validate-datasets:
	@echo "🔍 Validating dataset integrity..."
	docker run --rm $(IMAGE_NAME) validate-datasets
	@echo "✅ Dataset validation passed"

# System diagnostics
.PHONY: system-check
system-check:
	@echo "🔧 Running comprehensive system check..."
	@echo "Docker version:" && docker --version
	@echo "Available memory:" && free -h
	@echo "Available disk space:" && df -h
	@echo "CPU cores:" && nproc
	@docker run --rm $(IMAGE_NAME) system-check
	@echo "✅ System check completed"

# Development and debugging
.PHONY: shell
shell:
	@echo "🐚 Starting interactive shell in container..."
	docker run -it --rm \
		-v $(PWD)/$(RESULTS_DIR):/home/researcher/grimoire-bench/results \
		-v $(PWD)/logs:/home/researcher/grimoire-bench/logs \
		--name $(CONTAINER_NAME)-shell \
		$(IMAGE_NAME) \
		bash

.PHONY: debug-reproduction
debug-reproduction:
	@echo "🐛 Running reproduction in debug mode..."
	@mkdir -p $(RESULTS_DIR) debug
	docker run --rm \
		-v $(PWD)/$(RESULTS_DIR):/home/researcher/grimoire-bench/results \
		-v $(PWD)/debug:/home/researcher/grimoire-bench/debug \
		-v $(PWD)/logs:/home/researcher/grimoire-bench/logs \
		-e GRIMOIRE_DEBUG=1 \
		-e GRIMOIRE_VERBOSE=1 \
		--name $(CONTAINER_NAME)-debug \
		$(IMAGE_NAME) \
		reproduce-full --debug

.PHONY: jupyter
jupyter:
	@echo "📊 Starting Jupyter Lab for interactive analysis..."
	docker run -it --rm \
		-p 8888:8888 \
		-v $(PWD)/$(RESULTS_DIR):/home/researcher/grimoire-bench/results \
		-v $(PWD)/notebooks:/home/researcher/grimoire-bench/notebooks \
		--name $(CONTAINER_NAME)-jupyter \
		$(IMAGE_NAME) \
		jupyter lab --ip=0.0.0.0 --port=8888 --no-browser --allow-root

# Performance benchmarking
.PHONY: benchmark-performance
benchmark-performance:
	@echo "⏱️  Running performance benchmarks..."
	docker run --rm \
		-v $(PWD)/$(RESULTS_DIR):/home/researcher/grimoire-bench/results \
		--name $(CONTAINER_NAME)-benchmark \
		--memory=8g \
		--cpus=4 \
		$(IMAGE_NAME) \
		benchmark-performance

.PHONY: profile-memory
profile-memory:
	@echo "💾 Running memory profiling..."
	docker run --rm \
		-v $(PWD)/$(RESULTS_DIR):/home/researcher/grimoire-bench/results \
		--name $(CONTAINER_NAME)-profile \
		$(IMAGE_NAME) \
		profile-memory

# Paper generation
.PHONY: generate-paper-figures
generate-paper-figures:
	@echo "📈 Generating paper figures and tables..."
	docker run --rm \
		-v $(PWD)/$(RESULTS_DIR):/home/researcher/grimoire-bench/results \
		-v $(PWD)/paper:/home/researcher/grimoire-bench/paper \
		--name $(CONTAINER_NAME)-figures \
		$(IMAGE_NAME) \
		generate-figures

.PHONY: compile-paper
compile-paper:
	@echo "📄 Compiling research paper with updated results..."
	docker run --rm \
		-v $(PWD)/paper:/home/researcher/grimoire-bench/paper \
		--name $(CONTAINER_NAME)-latex \
		$(IMAGE_NAME) \
		compile-paper

# Dataset operations
.PHONY: download-datasets
download-datasets:
	@echo "📥 Downloading research datasets..."
	@mkdir -p datasets
	docker run --rm \
		-v $(PWD)/datasets:/home/researcher/grimoire-bench/datasets \
		--name $(CONTAINER_NAME)-download \
		$(IMAGE_NAME) \
		download-datasets

.PHONY: generate-sample-dataset
generate-sample-dataset:
	@echo "🔬 Generating sample dataset for testing..."
	docker run --rm \
		-v $(PWD)/datasets:/home/researcher/grimoire-bench/datasets \
		--name $(CONTAINER_NAME)-sample \
		$(IMAGE_NAME) \
		generate-sample-dataset

# Cleanup and maintenance
.PHONY: clean
clean:
	@echo "🧹 Cleaning up containers and temporary files..."
	docker container prune -f
	docker image prune -f
	rm -rf $(RESULTS_DIR)/tmp
	rm -rf logs/tmp
	rm -rf debug/tmp
	@echo "✅ Cleanup completed"

.PHONY: clean-all
clean-all: clean
	@echo "🧹 Deep cleaning: removing all containers and images..."
	-docker stop $(shell docker ps -aq --filter "name=$(CONTAINER_NAME)")
	-docker rm $(shell docker ps -aq --filter "name=$(CONTAINER_NAME)")
	-docker rmi $(IMAGE_NAME) $(IMAGE_NAME)-dev
	rm -rf $(RESULTS_DIR)
	rm -rf logs
	rm -rf debug
	@echo "✅ Deep cleanup completed"

# Continuous integration support
.PHONY: ci-test
ci-test:
	@echo "🔄 Running CI test suite..."
	@make build-reproducibility
	@make reproduce-quick
	@make validate-quick-results
	@echo "✅ CI tests passed"

.PHONY: ci-full
ci-full:
	@echo "🔄 Running full CI pipeline..."
	@make build-reproducibility
	@make reproduce-full
	@make validate-reproduction
	@make benchmark-performance
	@echo "✅ Full CI pipeline completed"

# Documentation and help
.PHONY: check-requirements
check-requirements:
	@echo "🔍 Checking system requirements..."
	@command -v docker >/dev/null 2>&1 || { echo "❌ Docker is required but not installed"; exit 1; }
	@echo "✅ Docker: $(shell docker --version)"
	@echo "✅ Available memory: $(shell free -h | grep '^Mem:' | awk '{print $$7}')"
	@echo "✅ Available disk: $(shell df -h . | tail -1 | awk '{print $$4}')"
	@echo "✅ All requirements satisfied"

.PHONY: info
info:
	@echo "=== Grimoire Reproducibility Package ==="
	@echo "Container: $(IMAGE_NAME)"
	@echo "Results directory: $(RESULTS_DIR)"
	@echo "Validation tolerance: $(VALIDATION_TOLERANCE)"
	@echo "Docker status: $(shell docker --version 2>/dev/null || echo 'Not available')"
	@if [ -d "$(RESULTS_DIR)" ]; then \
		echo "Previous results: $(shell find $(RESULTS_DIR) -name "*.json" -o -name "*.csv" | wc -l) files"; \
	fi

# Quality assurance
.PHONY: lint-code
lint-code:
	@echo "🔍 Running code quality checks..."
	docker run --rm $(IMAGE_NAME) lint-code

.PHONY: test-reproducibility
test-reproducibility:
	@echo "🧪 Testing reproducibility with multiple runs..."
	@make reproduce-quick
	@mv $(RESULTS_DIR) $(RESULTS_DIR)_run1
	@make reproduce-quick
	@mv $(RESULTS_DIR) $(RESULTS_DIR)_run2
	@python3 scripts/compare_runs.py $(RESULTS_DIR)_run1 $(RESULTS_DIR)_run2
	@echo "✅ Reproducibility test completed"