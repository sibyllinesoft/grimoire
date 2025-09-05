#!/bin/bash
# Grimoire-bench Docker Container Entry Point
# Provides unified interface for all reproduction commands

set -e

# Configuration
export GRIMOIRE_BENCH_ROOT="/home/researcher/grimoire-bench"
export PYTHONPATH="${GRIMOIRE_BENCH_ROOT}:${PYTHONPATH}"
export PATH="${GRIMOIRE_BENCH_ROOT}/scripts:${PATH}"

# Logging setup
mkdir -p logs
export GRIMOIRE_LOG_FILE="logs/grimoire-bench.log"

# Color output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[0;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

log() {
    echo -e "${GREEN}[$(date +'%Y-%m-%d %H:%M:%S')]${NC} $1" | tee -a "$GRIMOIRE_LOG_FILE"
}

warn() {
    echo -e "${YELLOW}[$(date +'%Y-%m-%d %H:%M:%S')] WARNING:${NC} $1" | tee -a "$GRIMOIRE_LOG_FILE"
}

error() {
    echo -e "${RED}[$(date +'%Y-%m-%d %H:%M:%S')] ERROR:${NC} $1" | tee -a "$GRIMOIRE_LOG_FILE"
}

# Show usage information
show_usage() {
    cat << 'EOF'
=== Grimoire-bench Container ===

Available Commands:

Reproduction Pipeline:
  reproduce-quick        Run quick validation (5 minutes)
  reproduce-full         Run complete evaluation (2 hours) 
  reproduce-extended     Run extended analysis (4 hours)
  reproduce-statistics   Run statistical analysis only

Validation:
  validate-installation  Validate container setup
  validate-results       Compare results to paper
  validate-baselines     Test baseline implementations
  validate-datasets      Check dataset integrity

System Diagnostics:
  system-check          Comprehensive system validation
  benchmark-performance Run performance benchmarks
  profile-memory        Memory usage profiling

Development:
  generate-figures      Create paper figures and tables
  download-datasets     Download research datasets
  shell                 Interactive bash shell

Example Usage:
  docker run grimoire-bench reproduce-quick
  docker run -v ./results:/results grimoire-bench reproduce-full
  docker run -it grimoire-bench shell

For detailed documentation, see README.md
EOF
}

# Validate container installation
validate_installation() {
    log "🔍 Validating Grimoire-bench installation..."
    
    # Check Python environment
    python3.11 --version || { error "Python 3.11 not available"; exit 1; }
    
    # Check key Python packages
    python3.11 -c "import numpy, scipy, pandas, sklearn, matplotlib" || {
        error "Required Python packages not available"; exit 1;
    }
    
    # Check tree-sitter languages
    python3.11 -c "import tree_sitter_python, tree_sitter_typescript" || {
        error "Tree-sitter language bindings not available"; exit 1;
    }
    
    # Check baseline tools
    which ripgrep > /dev/null || { error "ripgrep not installed"; exit 1; }
    which comby > /dev/null || { error "Comby not installed"; exit 1; }
    
    # Check datasets directory structure
    for lang in python typescript rust go javascript; do
        [ -d "datasets/$lang" ] || mkdir -p "datasets/$lang"
    done
    
    log "✅ Installation validation passed"
    return 0
}

# System diagnostics
system_check() {
    log "🔧 Running system diagnostics..."
    
    echo "=== System Information ==="
    uname -a
    echo ""
    
    echo "=== Memory Information ==="
    free -h
    echo ""
    
    echo "=== Disk Usage ==="
    df -h
    echo ""
    
    echo "=== Python Environment ==="
    python3.11 --version
    python3.11 -c "import sys; print(f'Python path: {sys.path[0]}')"
    echo ""
    
    echo "=== Tool Versions ==="
    ripgrep --version | head -1
    comby -version | head -1
    echo ""
    
    log "✅ System check completed"
}

# Quick reproduction (key results only)
reproduce_quick() {
    log "⚡ Starting quick reproduction..."
    
    # Ensure results directory
    mkdir -p results/reproduction
    
    # Set random seeds for reproducibility
    export PYTHONHASHSEED=42
    export GRIMOIRE_RANDOM_SEED=42
    export NUMPY_RANDOM_SEED=42
    
    log "Running performance comparison..."
    python3.11 scripts/reproduce_performance_comparison.py \
        --output results/reproduction/table1_performance_comparison.tex \
        --quick-mode
    
    log "Running ablation study..."
    python3.11 scripts/reproduce_ablation_study.py \
        --output results/reproduction/table2_ablation_study.tex \
        --quick-mode
    
    log "Generating latency analysis figure..."
    python3.11 scripts/generate_latency_figure.py \
        --output results/reproduction/figure3_latency_analysis.png \
        --quick-mode
    
    log "✅ Quick reproduction completed successfully"
    log "📊 Results available in: results/reproduction/"
    
    # Validate quick results
    python3.11 scripts/validate_quick_results.py results/reproduction/
}

# Full reproduction pipeline
reproduce_full() {
    log "🔬 Starting full reproduction pipeline..."
    
    # Ensure directories exist
    mkdir -p results/reproduction/{figures,tables,data}
    
    # Set environment for reproducibility
    export PYTHONHASHSEED=42
    export GRIMOIRE_RANDOM_SEED=42
    export NUMPY_RANDOM_SEED=42
    export OMP_NUM_THREADS=4
    
    # Download datasets if not present
    if [ ! -f "datasets/.datasets_ready" ]; then
        log "📥 Downloading datasets..."
        python3.11 scripts/download_datasets.py
        touch datasets/.datasets_ready
    fi
    
    # Run baseline evaluations
    log "🔄 Running baseline evaluations..."
    python3.11 scripts/run_baseline_evaluation.py \
        --baselines ripgrep tree-sitter comby \
        --languages python typescript rust go javascript \
        --output results/reproduction/baseline_results.json
    
    # Run Grimoire evaluation
    log "🎯 Running Grimoire evaluation..."
    python3.11 scripts/run_grimoire_evaluation.py \
        --languages python typescript rust go javascript \
        --output results/reproduction/grimoire_results.json
    
    # Statistical analysis
    log "📈 Performing statistical analysis..."
    python3.11 scripts/statistical_analysis.py \
        --baseline-results results/reproduction/baseline_results.json \
        --grimoire-results results/reproduction/grimoire_results.json \
        --output results/reproduction/statistical_analysis.json
    
    # Generate all figures and tables
    log "📊 Generating figures and tables..."
    python3.11 scripts/generate_all_figures.py \
        --results-dir results/reproduction \
        --output-dir results/reproduction/figures
    
    python3.11 scripts/generate_all_tables.py \
        --results-dir results/reproduction \
        --output-dir results/reproduction/tables
    
    # Performance benchmarking
    log "⏱️  Running performance benchmarks..."
    python3.11 scripts/benchmark_performance.py \
        --output results/reproduction/performance_benchmarks.json
    
    log "✅ Full reproduction completed successfully"
    log "📁 All results available in: results/reproduction/"
    
    # Generate summary report
    python3.11 scripts/generate_summary_report.py \
        --results-dir results/reproduction \
        --output results/reproduction/REPRODUCTION_SUMMARY.md
}

# Extended analysis
reproduce_extended() {
    log "📊 Starting extended analysis..."
    
    # Run full reproduction first
    reproduce_full
    
    # Additional analyses
    log "🔬 Running sensitivity analysis..."
    python3.11 scripts/sensitivity_analysis.py \
        --output results/reproduction/sensitivity_analysis.json
    
    log "🔍 Running failure analysis..."
    python3.11 scripts/detailed_failure_analysis.py \
        --output results/reproduction/failure_analysis.json
    
    log "📈 Running scaling analysis..."
    python3.11 scripts/scaling_analysis.py \
        --output results/reproduction/scaling_analysis.json
    
    log "🎯 Running cross-language analysis..."
    python3.11 scripts/cross_language_analysis.py \
        --output results/reproduction/cross_language_analysis.json
    
    log "✅ Extended analysis completed"
}

# Statistical analysis only
reproduce_statistics() {
    log "📈 Running statistical analysis..."
    
    if [ ! -f "results/reproduction/baseline_results.json" ] || [ ! -f "results/reproduction/grimoire_results.json" ]; then
        warn "Results files not found, running evaluation first..."
        reproduce_full
    fi
    
    python3.11 scripts/statistical_analysis.py \
        --baseline-results results/reproduction/baseline_results.json \
        --grimoire-results results/reproduction/grimoire_results.json \
        --output results/reproduction/statistical_analysis.json \
        --detailed
    
    log "✅ Statistical analysis completed"
}

# Validate results against paper
validate_results() {
    log "🔍 Validating results against paper..."
    
    local tolerance=${1:-0.02}  # Default 2% tolerance
    
    python3.11 scripts/validate_reproduction.py \
        --results-dir results/reproduction \
        --reference-file reference/paper_results.json \
        --tolerance "$tolerance" \
        --verbose
    
    local exit_code=$?
    
    if [ $exit_code -eq 0 ]; then
        log "✅ Result validation passed"
    else
        error "❌ Result validation failed"
        exit $exit_code
    fi
}

# Download datasets
download_datasets() {
    log "📥 Downloading research datasets..."
    
    # Create dataset directories
    for lang in python typescript rust go javascript; do
        mkdir -p "datasets/$lang"
    done
    
    # Download and extract datasets
    python3.11 scripts/download_datasets.py \
        --output-dir datasets \
        --verify-checksums
    
    # Validate dataset integrity
    python3.11 scripts/validate_datasets.py \
        --dataset-dir datasets \
        --check-completeness \
        --check-format
    
    touch datasets/.datasets_ready
    log "✅ Datasets downloaded and validated"
}

# Validate baseline implementations
validate_baselines() {
    log "🔍 Validating baseline implementations..."
    
    # Test ripgrep
    echo "Testing ripgrep..." | ripgrep "Testing" > /dev/null || {
        error "ripgrep validation failed"; exit 1;
    }
    
    # Test Comby
    echo 'def test(): pass' | comby 'def :[name](): :[body]' 'found :[name]' -stdin || {
        error "Comby validation failed"; exit 1;
    }
    
    # Test tree-sitter
    python3.11 -c "
import tree_sitter_python as tsp
import tree_sitter
parser = tree_sitter.Parser()
parser.set_language(tsp.language())
tree = parser.parse(b'def test(): pass')
assert tree.root_node.type == 'module'
print('Tree-sitter validation passed')
" || { error "Tree-sitter validation failed"; exit 1; }
    
    log "✅ Baseline validation passed"
}

# Validate datasets
validate_datasets() {
    log "🔍 Validating dataset integrity..."
    
    python3.11 scripts/validate_datasets.py \
        --dataset-dir datasets \
        --check-completeness \
        --check-format \
        --check-ground-truth \
        --verbose
    
    log "✅ Dataset validation completed"
}

# Generate figures and tables for paper
generate_figures() {
    log "📊 Generating paper figures and tables..."
    
    if [ ! -f "results/reproduction/grimoire_results.json" ]; then
        warn "Results not found, running reproduction first..."
        reproduce_full
    fi
    
    python3.11 scripts/generate_all_figures.py \
        --results-dir results/reproduction \
        --output-dir paper/figures \
        --format png,pdf \
        --high-dpi
    
    python3.11 scripts/generate_all_tables.py \
        --results-dir results/reproduction \
        --output-dir paper/tables \
        --format latex
    
    log "✅ Figures and tables generated"
}

# Performance benchmarking
benchmark_performance() {
    log "⏱️  Running performance benchmarks..."
    
    python3.11 scripts/benchmark_performance.py \
        --iterations 10 \
        --profile-memory \
        --profile-cpu \
        --output results/reproduction/performance_benchmarks.json
    
    log "✅ Performance benchmarking completed"
}

# Memory profiling
profile_memory() {
    log "💾 Running memory profiling..."
    
    python3.11 -m memory_profiler scripts/profile_memory_usage.py \
        --output results/reproduction/memory_profile.txt
    
    log "✅ Memory profiling completed"
}

# Interactive shell
start_shell() {
    log "🐚 Starting interactive shell..."
    log "Grimoire-bench environment ready"
    log "Use 'reproduce-quick' or 'reproduce-full' to start"
    exec /bin/bash
}

# Main command dispatcher
main() {
    local command=${1:-help}
    
    # Initialize logging
    log "Starting Grimoire-bench with command: $command"
    
    case "$command" in
        help|--help|-h)
            show_usage
            ;;
        validate-installation)
            validate_installation
            ;;
        system-check)
            system_check
            ;;
        reproduce-quick)
            reproduce_quick
            ;;
        reproduce-full)
            reproduce_full
            ;;
        reproduce-extended)
            reproduce_extended
            ;;
        reproduce-statistics)
            reproduce_statistics
            ;;
        validate-results)
            validate_results "${2:-0.02}"
            ;;
        validate-baselines)
            validate_baselines
            ;;
        validate-datasets)
            validate_datasets
            ;;
        download-datasets)
            download_datasets
            ;;
        generate-figures)
            generate_figures
            ;;
        benchmark-performance)
            benchmark_performance
            ;;
        profile-memory)
            profile_memory
            ;;
        shell|bash)
            start_shell
            ;;
        *)
            error "Unknown command: $command"
            echo ""
            show_usage
            exit 1
            ;;
    esac
}

# Run main function with all arguments
main "$@"