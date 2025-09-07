# Scientific Validation Framework

## Overview

This framework replaces the existing mock-based benchmarking system with a scientifically rigorous validation approach suitable for academic peer review. It eliminates artificial data and implements proper statistical methodology.

## Key Improvements Over Current System

### 1. **Real-World Data Instead of Mock Responses**

**Before (Current Issues):**
```rust
// Mock data with unrealistic perfect results
server.register_search_mock(
    SearchMockPattern::new().with_query("test"),
    SpiSearchResponse {
        hits: vec![/* artificial data */],
        total: 1,
        // Perfect, unrealistic response
    }
);
// 100% success rates across all tests
```

**After (Scientific Approach):**
```rust
// Real datasets with proper provenance
let codesearchnet = CodeSearchNetDataset::new(dataset_path)?;
let test_cases = codesearchnet.get_test_cases(min_sample_size)?;

// Realistic failure modes and error rates
for test_case in test_cases {
    let result = run_actual_test(&test_case).await?;
    // Success rates typically 75-95%, not 100%
}
```

### 2. **Statistical Rigor with Confidence Intervals**

**Before (No Statistical Validation):**
```rust
// Simple averages without confidence intervals
let avg_duration = durations.iter().sum::<f64>() / durations.len() as f64;
// No significance testing or effect sizes
```

**After (Proper Statistics):**
```rust
// Bootstrap confidence intervals
let ci = self.bootstrap_confidence_interval(&data)?;
// Significance testing with proper p-values
let significance_test = self.one_sample_t_test(&data, baseline)?;
// Effect size calculations (Cohen's d, etc.)
let effect_size = self.calculate_effect_size(&data, &baseline)?;
```

### 3. **Reproducibility Controls**

**Before (No Reproducibility):**
```rust
// Random results vary between runs
let output = Command::new(tool).args(args).output().await?;
```

**After (Full Reproducibility):**
```rust
// Fixed seeds for deterministic results
let mut rng = ChaCha8Rng::seed_from_u64(42);
// Environment and dataset versioning
let snapshot = controller.create_dataset_snapshot(name, path)?;
// Comprehensive provenance tracking
```

### 4. **Ground Truth Validation**

**Before (No Validation Standards):**
```rust
// No comparison against established tools
// No verification of result quality
```

**After (Baseline Comparisons):**
```rust
// Compare against established tools
let baselines = vec![
    BaselineTool::new("ripgrep", vec!["--json"]),
    BaselineTool::new("ag", vec!["--line-numbers"]),
];
let comparison = baseline_manager.run_comparison(tool, &baselines).await?;
```

## Architecture

```
validation_framework/
├── lib.rs                 # Main framework API
├── datasets.rs           # Real-world dataset integration
├── statistics.rs         # Statistical analysis with CI
├── reproducibility.rs    # Reproducibility controls
├── baselines.rs          # Baseline tool comparisons
└── examples/
    └── comprehensive_validation.rs  # Complete example
```

## Quick Start

### 1. Replace Current Benchmark Tests

**Current:** `tests/benchmark_tests.rs` (using mocks)
**Replace with:**

```rust
use validation_framework::ValidationFrameworkBuilder;

#[tokio::test]
async fn test_scientific_validation() -> anyhow::Result<()> {
    let mut framework = ValidationFrameworkBuilder::new()
        .with_seed(42)                    // Reproducible results
        .with_min_sample_size(100)        // Statistically significant
        .with_confidence_level(0.95)      // 95% confidence intervals
        .build()?;

    let report = framework.run_validation("sripgrep").await?;
    
    // Statistical assertions with confidence intervals
    assert!(report.statistical_summary.overall_success_rate > 0.75);
    assert!(report.statistical_summary.success_rate_confidence_interval.0 > 0.70);
    
    // Performance assertions with proper statistics
    let response_time = &report.statistical_summary.performance_metrics.response_time_ms;
    assert!(response_time.mean < 750.0); // SLA requirement
    assert!(response_time.confidence_interval.1 < 1000.0); // Upper bound
    
    Ok(())
}
```

### 2. Update Performance Benchmarks

**Current:** `archive/research-framework/performance_benchmarks/` (synthetic results)
**Replace with:**

```rust
use validation_framework::{ValidationFramework, ValidationReportAnalyzer};

async fn run_performance_validation() -> anyhow::Result<()> {
    let mut framework = ValidationFramework::new(config)?;
    let report = framework.run_validation("sripgrep").await?;
    
    // Real performance analysis with statistical significance
    let insights = ValidationReportAnalyzer::analyze_report(&report);
    
    if !insights.meets_publication_standards {
        eprintln!("Validation does not meet publication standards");
        for rec in insights.recommendations {
            eprintln!("- {}", rec);
        }
    }
    
    Ok(())
}
```

## Migration Guide

### Step 1: Install Dependencies

Add to `Cargo.toml`:
```toml
[dev-dependencies]
validation_framework = { path = "validation_framework" }
statistical = "1.0"
rand_chacha = "0.3"
walkdir = "2.0"
regex = "1.5"
```

### Step 2: Replace Mock Server Usage

**Remove:**
```rust
// Delete MockSpiServer and related mock infrastructure
let mock_server = MockSpiServer::new().await?;
server.register_search_mock(pattern, response).await?;
```

**Replace with:**
```rust
// Use real datasets
let framework = ValidationFrameworkBuilder::new()
    .with_dataset(Box::new(CodeSearchNetDataset::new(path)?))
    .build()?;
```

### Step 3: Update Test Assertions

**Change from:**
```rust
// Brittle exact matches
assert_eq!(result.total, 50);
assert_eq!(result.success_rate, 1.0); // Unrealistic
```

**To:**
```rust
// Statistical ranges with confidence intervals
assert!(result.total >= 40 && result.total <= 60);
assert!(result.success_rate > 0.75 && result.success_rate < 0.98);
assert!(result.confidence_interval.0 > 0.70);
```

### Step 4: Add Reproducibility

```rust
// Every validation run should be reproducible
let report1 = framework.run_validation("tool").await?;
let report2 = framework.run_validation("tool").await?;

// Results should be identical with same seed
assert_eq!(report1.reproducibility_info.reproducibility_hash,
           report2.reproducibility_info.reproducibility_hash);
```

## Validation Results Interpretation

### Success Rates
- **75-85%**: Good performance, some edge case failures expected
- **85-95%**: Excellent performance 
- **>95%**: Exceptional (verify not artificially inflated)
- **<75%**: Needs investigation

### Confidence Intervals
- **Narrow CI**: Consistent performance
- **Wide CI**: High variability, may need larger sample size

### Statistical Significance
- **p < 0.05**: Statistically significant improvement
- **Effect size > 0.5**: Practically significant improvement

### Publication Standards Checklist

- [ ] Statistical Power ≥ 80%
- [ ] Scenario Coverage ≥ 70%  
- [ ] Dataset Diversity ≥ 60%
- [ ] Reproducibility Score ≥ 90%
- [ ] Baseline Coverage ≥ 50%

## Dataset Sources

### CodeSearchNet
- **Source**: GitHub/Microsoft Research
- **Paper**: "CodeSearchNet: Evaluating the State of Semantic Code Search"
- **License**: MIT
- **Size**: Representative sample (full dataset is >20GB)

### Software Heritage
- **Source**: Software Heritage Foundation
- **Paper**: "Software Heritage: Why and How to Preserve Software Source Code"
- **License**: Various open source
- **Coverage**: Broad language coverage

### Debian Sources
- **Source**: Debian Project
- **License**: DFSG-compliant
- **Quality**: Production-ready, well-maintained code

## Troubleshooting

### Common Issues

1. **Low Success Rates**: Check dataset quality and test case validity
2. **Wide Confidence Intervals**: Increase sample size
3. **Non-significant Results**: Verify effect sizes and statistical power
4. **Reproducibility Failures**: Check environment consistency

### Performance Issues

1. **Slow Validation**: Reduce sample size or enable parallel execution
2. **Memory Usage**: Process datasets in batches
3. **Network Timeouts**: Increase timeout configuration

## Contributing

1. Add new datasets by implementing `ValidationDataset` trait
2. Extend statistical methods in `statistics.rs`
3. Add baseline tools in `baselines.rs`
4. Improve reproducibility tracking in `reproducibility.rs`

## License

MIT License - Same as parent project

## Citations

When using this validation framework in academic work:

```bibtex
@misc{grimoire_validation_framework,
  title={Scientific Validation Framework for Code Search Tools},
  author={Grimoire Development Team},
  year={2024},
  note={Peer-review ready validation methodology with real-world datasets}
}
```

## References

1. Cohen, J. (1988). Statistical Power Analysis for the Behavioral Sciences
2. Efron, B. (1979). Bootstrap Methods: Another Look at the Jackknife
3. Husain, H., et al. (2019). CodeSearchNet: Evaluating the State of Semantic Code Search
4. Wilcoxon, F. (1945). Individual Comparisons by Ranking Methods