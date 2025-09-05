# Lens Agent CLI Benchmark Suite

A comprehensive benchmarking framework for the Lens Agent CLI suite, implementing rigorous fairness protocols, statistical analysis, and publication-ready reporting.

## 🎯 Overview

This benchmark suite evaluates lens agent CLI tools (sripgrep, scontext, spatch, simpact, sgraph, sdiffx, sqa, etc.) against established baselines, providing quantitative evidence of performance improvements while maintaining strict fairness and reproducibility standards.

### Design Pillars

- **Fairness**: Preregistered metrics, time-based splits, random sampling, no cherry-picking, license-clean data
- **Reproducibility**: Fixed seeds, pinned SHAs, Docker images, deterministic JSONL outputs  
- **Comprehensiveness**: Multiple languages (Python, JS/TS, Go, Rust, Java), repo sizes, and task families
- **Automation**: One command to run all tasks, sweep parameters, and emit signed reports

## 🏗️ Architecture

```
benchmark-suite/
├── src/
│   ├── main.rs              # CLI entry point
│   ├── lib.rs               # Main orchestrator
│   ├── data_mining.rs       # OSS commit pair mining
│   ├── baselines.rs         # Baseline tool implementations
│   ├── retrieval_bench.rs   # sripgrep vs ripgrep benchmarks
│   ├── context_bench.rs     # scontext token packing benchmarks
│   ├── patching_bench.rs    # spatch vs GNU patch benchmarks
│   ├── impact_bench.rs      # simpact analysis benchmarks
│   ├── graph_bench.rs       # sgraph query benchmarks
│   ├── diff_bench.rs        # sdiffx vs traditional diff
│   ├── qa_bench.rs          # sqa vs baseline QA tools
│   ├── reports.rs           # HTML/PDF report generation
│   ├── showcase.rs          # Demo scenario runner
│   └── utils.rs             # Shared utilities
├── showcase/                # Curated demonstration scenarios
│   ├── spatch-rename-move.yaml
│   ├── impact-test-surfacing.yaml
│   └── ...
├── baselines/               # Baseline tool configurations
│   ├── ripgrep/            # ripgrep Docker setup
│   ├── gnu-patch/          # GNU patch configurations
│   ├── git-apply/          # git apply baselines
│   └── docker-containers/  # Isolated baseline environments
├── data/                   # Benchmark datasets
│   ├── oss-commits/        # Mined commit pairs
│   ├── golden-datasets/    # Ground truth annotations
│   ├── perturbations/      # Controlled variations
│   └── language-splits/    # Per-language task splits
├── reports/                # Generated benchmark results
└── scripts/                # Automation and helper scripts
```

## 🚀 Quick Start

### Prerequisites

- Rust 1.70+
- Docker (for baseline comparisons)
- Git
- 16GB+ RAM (for large repository analysis)

### Installation

```bash
git clone <repository-url>
cd benchmark-suite
cargo build --release
```

### Basic Usage

```bash
# Run all benchmark suites
cargo run --bin benchmark-runner -- run --suite all

# Run specific benchmark suite
cargo run --bin benchmark-runner -- run --suite retrieval --split dev

# Parameter sweep for optimization
cargo run --bin benchmark-runner -- sweep --suite retrieval --trials 50

# Generate comprehensive report
cargo run --bin benchmark-runner -- report --from results/ --out report.html

# Run showcase demonstrations
cargo run --bin benchmark-runner -- showcase --record
```

## 📊 Benchmark Suites

### 1. Retrieval Benchmarks (`retrieval`)

**Tool**: `sripgrep` vs `ripgrep`, `ag`, trivial string matching

**Metrics**: Recall@K (K=1,5,10,20), MRR, nDCG, latency percentiles

**Tasks**: ≥1k tasks across 5 languages with gold spans from symbol definitions and PR hunks

**Key Claims**:
- 20% improvement in Recall@10 over lexical baselines at equal latency
- Hybrid retrieval (AST + semantic + fuzzy) outperforms pure text search

### 2. Context Packing Benchmarks (`context`)

**Tool**: `scontext` vs naive file concatenation

**Metrics**: Gold-span coverage, token efficiency, deduplication rate

**Target**: ≥95% gold-span coverage within 2k token budget with no duplicate lines

**Key Claims**:
- Token-bounded context achieves 95% coverage with ≤2k tokens
- Smart deduplication reduces noise while preserving semantic completeness

### 3. Structure-Aware Patching Benchmarks (`spatch`)

**Tool**: `spatch` vs GNU patch, git apply

**Metrics**: Exact apply rate, damage rate, reliability score (AUC ≥ 0.8)

**Tasks**: ≥2k patch cases with ≥5 drift types (format, whitespace, rename, move, context shift)

**Key Claims**:
- 10× reduction in damage rate vs GNU patch under drift conditions
- Semantic patch application succeeds where textual tools fail

### 4. Impact Analysis Benchmarks (`impact`)

**Tool**: `simpact` vs grep-based change detection

**Metrics**: P@10 ≥ 0.75 on gold test identification

**Focus**: Transitive dependency analysis and test surfacing accuracy

**Key Claims**:
- Semantic impact analysis discovers hidden dependencies missed by textual tools
- Risk-based test prioritization optimizes CI/CD efficiency

### 5. Graph Query Benchmarks (`graph`)

**Tool**: `sgraph` vs grep/ripgrep approximations

**Metrics**: Answer correctness ≥ 0.9 for structural queries

**Tasks**: Cross-reference analysis, dependency traversal, architectural queries

**Key Claims**:
- AST-based graph queries provide precise structural analysis
- Complex relationship queries impossible with text-based tools

### 6. Semantic Diff Benchmarks (`diff`)

**Tool**: `sdiffx` vs traditional diff, git diff

**Metrics**: F1 ≥ 0.9 on rename/move detection

**Focus**: Structural change detection beyond line-level modifications

**Key Claims**:
- Semantic diff correctly identifies refactoring operations
- Move/rename detection far exceeds traditional diff capabilities

### 7. Quality Assurance Benchmarks (`qa`)

**Tool**: `sqa` vs static analysis baselines

**Metrics**: Precision ≥ 0.99 under strict mode, ≥0.8 agreement with expert ratings

**Focus**: Code quality assessment and automated review suggestions

## 🎭 Showcase Scenarios

Interactive demonstrations showing before/after improvements:

### `spatch-rename-move`
Shows how spatch handles code that has been renamed and moved, where GNU patch completely fails.

**Key Demo**: Function renamed from `calculate_sum` to `compute_sum` and moved from `math_utils.rs` to `statistics/mod.rs`. GNU patch fails instantly, spatch applies the patch correctly with 95+ confidence.

### `impact-test-surfacing`  
Demonstrates comprehensive impact analysis discovering transitive test dependencies.

**Key Demo**: Change to `validateEmail()` utility affects 3 test files through dependency chains. Grep finds 1, simpact finds all 3 with risk-based prioritization.

### `qa-with-citations`
Shows automated code review with precise citations and confidence scoring.

**Key Demo**: Quality issues identified with specific code locations, severity levels, and actionable fix suggestions.

## 🔬 Fairness & Reproducibility

### Data Collection
- **Time-split**: Train/dev before 2024-01-01, eval after (no temporal leakage)
- **Random sampling**: Fixed seed 42, quota-based selection
- **License compliance**: Only OSI-approved repositories with attribution preserved
- **Quality filters**: Parse-stable, formatter-stable, build-verifiable commits

### Statistical Methods
- **Bootstrap confidence intervals** (1000 iterations)
- **Randomization tests** for significance
- **Multiple comparison correction** (Bonferroni, Benjamini-Hochberg)
- **Effect size reporting** (Cohen's d, Cliff's delta)

### Reproducibility Measures
- **Pinned SHAs** for all repositories and dependencies
- **Docker containers** for baseline tool isolation
- **Deterministic JSONL** output with sorted keys
- **Fixed random seeds** throughout pipeline

## 📈 Statistical Analysis

The benchmark suite includes comprehensive statistical analysis:

- **Hypothesis testing**: Two-sample t-tests, Mann-Whitney U tests
- **Effect size calculation**: Cohen's d for practical significance  
- **Confidence intervals**: Bootstrap-based 95% CIs for all metrics
- **Power analysis**: Sample size validation for reliable conclusions
- **Multiple comparisons**: Proper correction for family-wise error rate

## 📊 Report Generation

Generate publication-ready reports in multiple formats:

```bash
# HTML report with interactive plots
benchmark-runner report --format html --out comprehensive_report.html

# PDF report for publication
benchmark-runner report --format pdf --out lens_benchmark_report.pdf

# JSON for machine processing
benchmark-runner report --format json --out results.json
```

Reports include:
- **Executive summary** with key findings
- **Statistical analysis** with significance tests
- **Performance comparisons** across all tools
- **Methodology validation** and fairness checks
- **Interactive visualizations** and plots
- **Threat assessment** and limitations

## 🐳 Docker Support

Isolated baseline tool execution:

```bash
# Run baseline comparisons in Docker
benchmark-runner run --use-docker --suite retrieval

# Build baseline tool containers
cd baselines && ./build_containers.sh
```

Supported baseline containers:
- `burntsushi/ripgrep:latest`
- `comby/comby:latest`  
- `gnu-patch:ubuntu-20.04`
- Custom git and patch tool configurations

## 🔧 Configuration

Benchmark behavior is controlled via `benchmark-config.yaml`:

```yaml
data_mining:
  time_split_cutoff: "2024-01-01T00:00:00Z"
  target_languages: ["rust", "python", "javascript", "go", "java"]
  repo_size_range: [1000, 100000]  # KB
  max_commits_per_repo: 1000

retrieval:
  min_tasks_per_language: 200
  recall_k_values: [1, 5, 10, 20]
  budget_ms: 200

patching:
  drift_types: ["fmt", "ws", "reorder", "rename", "move"]
  max_fuzz_factor: 3

reports:
  include_significance_tests: true
  bootstrap_iterations: 1000
  confidence_level: 0.95
```

## 🎯 Performance Claims

The benchmark suite is designed to validate these specific performance claims:

1. **Structure-aware patch reduces damage rate by ≥10× vs GNU patch under drift**
2. **Hybrid retrieval improves Recall@10 by ≥20% over lexical baselines at equal latency**  
3. **Token-bounded context packs achieve ≥95% gold coverage with ≤2k tokens**
4. **Impact analysis achieves P@10 ≥ 0.75 on test identification**
5. **Graph queries achieve ≥90% correctness vs grep approximations**
6. **Semantic diff achieves F1 ≥ 0.9 on rename/move detection**

## 🔍 Threat Model & Mitigations

### Identified Threats
- **Bias**: Cherry-picked examples, overfitted parameters
- **Leakage**: Temporal or author overlap between train/eval
- **Flakiness**: Non-deterministic outputs, environment variations

### Mitigations
- **Preregistered metrics** and evaluation protocols
- **Time-based splits** with strict author/repository separation
- **Fixed seeds** and Docker isolation for reproducibility
- **Statistical validation** with confidence intervals

## 🏆 Expected Results

Based on preliminary analysis, we expect:

- **Retrieval**: 15-25% improvement in Recall@10, 2-3× improvement in rare symbol discovery
- **Patching**: 90%+ success rate vs 10-20% for GNU patch on renamed/moved code
- **Impact**: 3-5× better test coverage vs grep-based approaches
- **Quality**: 95%+ precision in automated code review vs 60-70% for traditional linters

## 🤝 Contributing

See [CONTRIBUTING.md] for guidelines on:
- Adding new benchmark suites
- Creating showcase scenarios
- Extending baseline comparisons
- Improving statistical methods

## 📜 License

This benchmark suite is licensed under [MIT License](LICENSE).

---

**Generated with [Claude Code](https://claude.ai/code)**