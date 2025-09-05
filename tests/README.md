# Grimoire Lens Toolkit - Comprehensive Test Suite

This directory contains the comprehensive test infrastructure for the grimoire lens toolkit, implementing the requirements from the CUE specification in `lens-benchmark-spec.cue`.

## 🎯 Test Coverage Requirements

Based on the CUE specification, this test suite ensures:

- **Test Coverage**: Minimum 90% coverage across all lens tools
- **Deterministic Testing**: All tests produce consistent, reproducible results
- **Performance Constraints**: Response time ≤ 750ms, payload ≤ 64KB
- **Budget-Aware Execution**: Graceful degradation under resource constraints
- **Stable Reference System**: Consistent reference generation and resolution
- **Cross-Language Support**: Testing across Python, JavaScript/TypeScript, Go, Rust, Java

## 📁 Directory Structure

```
tests/
├── Cargo.toml                    # Test workspace configuration
├── README.md                     # This file
├── common/
│   └── mod.rs                    # Common test utilities and fixtures
├── integration_tests.rs          # Main integration test suite
├── benchmark_tests.rs            # Performance benchmarking tests
├── src/
│   └── bin/
│       └── test_runner.rs        # CLI test runner
├── benches/
│   └── integration_benchmarks.rs # Comprehensive benchmark suite
├── test_data/
│   ├── golden/                   # Golden files for deterministic output validation
│   ├── repositories/             # Sample code repositories in various languages
│   ├── fixtures/                 # Configuration files and test fixtures
│   ├── expected_outputs/         # Expected output files for validation
│   └── benchmarks/               # Performance baseline data
└── scripts/
    └── setup_test_env.sh         # Environment setup script
```

## 🚀 Quick Start

### 1. Environment Setup

First, set up the test environment:

```bash
# Run the setup script
./tests/scripts/setup_test_env.sh

# Or use the Makefile
make setup-test-env
```

### 2. Run All Tests

```bash
# Using Makefile (recommended)
make test

# Or run specific test suites
make test-integration        # Integration tests only
make test-benchmarks        # Performance benchmarks
make test-cross-lang        # Cross-language tests
make test-golden           # Golden file tests
make test-sla             # SLA compliance tests
```

### 3. Using the Test Runner

The `test_runner` binary provides fine-grained control over test execution:

```bash
# Build the test runner
cd tests && cargo build --bin test_runner

# Run integration tests
./target/debug/test_runner integration --spi-url http://localhost:3000/v1/spi

# Run benchmarks with custom settings
./target/debug/test_runner benchmarks --duration 30 --iterations 200

# Run cross-language tests for specific languages
./target/debug/test_runner cross-lang --languages "rust,python,javascript"

# Update golden files
./target/debug/test_runner golden --update

# Run SLA compliance tests in strict mode
./target/debug/test_runner sla --strict

# Run all test suites
./target/debug/test_runner all

# Validate test environment
./target/debug/test_runner validate
```

## 🧪 Test Categories

### Integration Tests (`integration_tests.rs`)

Comprehensive integration tests validating:

- **SPI Integration**: All 11 lens tools work with the SPI interface
- **Deterministic Output**: Consistent results with golden file validation  
- **Budget Control**: Timeout handling and graceful degradation
- **Stable References**: Reference generation and resolution across tools
- **Cross-Language Support**: Tool functionality across all supported languages
- **Error Handling**: Graceful error handling and recovery
- **Workflow Integration**: Multi-tool workflows and data passing

Key test functions:
- `test_all_tools_help_and_basic_functionality()`
- `test_spi_integration_with_mock_server()`
- `test_deterministic_output_with_golden_files()`
- `test_budget_control_and_timeout_handling()`
- `test_stable_reference_generation_and_resolution()`
- `test_cross_language_support()`
- `test_error_handling_and_graceful_degradation()`
- `test_workflow_integration()`
- `test_performance_benchmarks_against_sla()`
- `test_deterministic_seed_behavior()`
- `test_comprehensive_sla_compliance()`

### Benchmark Tests (`benchmark_tests.rs`)

Performance benchmarks validating SLA requirements:

- **Response Time**: ≤ 750ms response time compliance
- **Payload Size**: ≤ 64KB payload size compliance
- **Throughput**: Concurrent request handling
- **Memory Usage**: Resource efficiency and leak detection
- **Cross-Language Performance**: Performance consistency across languages

Key benchmark functions:
- `benchmark_all_tools()` - Response time and throughput for all tools
- `benchmark_spi_client()` - Raw SPI client performance
- `benchmark_stress_test()` - High concurrency and error conditions
- `benchmark_memory_stability()` - Memory leak detection

### Property-Based Testing

The test suite includes property-based tests using `quickcheck` and `proptest`:

- Stable reference format validation
- Budget constraint validation
- JSONL output structure validation
- Cross-language consistency properties

## 🎯 SLA Validation

### Performance Targets (from CUE spec)

- **Response Time**: ≤ 750ms (99th percentile)
- **Payload Size**: ≤ 64KB per response
- **Concurrent Requests**: Handle ≥ 10 concurrent users
- **Test Coverage**: ≥ 90% line coverage
- **Determinism**: Identical outputs for identical inputs

### SLA Test Execution

```bash
# Run SLA tests with strict enforcement
STRICT_SLA=1 make test-sla

# Or with the test runner
./target/debug/test_runner sla --strict
```

## 🌍 Cross-Language Testing

The test suite validates lens tool functionality across multiple programming languages:

### Supported Languages

- **Rust** (.rs files) - Primary implementation language
- **Python** (.py files) - Data science and scripting workflows
- **JavaScript** (.js files) - Web development workflows
- **TypeScript** (.ts files) - Type-safe JavaScript workflows
- **Go** (.go files) - Systems programming workflows
- **Java** (.java files) - Enterprise application workflows

### Language-Specific Test Repositories

Each supported language has sample repositories in `test_data/repositories/`:

```
test_data/repositories/
├── sample_rust_project/     # Comprehensive Rust patterns
├── sample_python_project/   # Python async patterns and data structures
├── sample_js_project/       # Modern JavaScript patterns
├── sample_ts_project/       # TypeScript type patterns
├── sample_go_project/       # Go concurrent patterns
└── sample_java_project/     # Java enterprise patterns
```

### Running Cross-Language Tests

```bash
# Test all supported languages
make test-cross-lang

# Test specific languages
TEST_LANGUAGES="rust,python" make test-cross-lang

# With the test runner
./target/debug/test_runner cross-lang --languages "rust,python,javascript"
```

## 🏆 Golden File Testing

Golden files ensure deterministic output across releases:

### Golden File Structure

```
test_data/golden/
├── sripgrep_deterministic_search.json
├── scontext_reference_resolution.json  
├── simpact_analysis_output.json
└── [tool_name]_[test_scenario].json
```

### Managing Golden Files

```bash
# Validate against existing golden files
make test-golden

# Update golden files (when output format changes)
make test-golden-update

# Or with environment variable
UPDATE_GOLDEN_FILES=1 cargo test golden

# Using test runner
./target/debug/test_runner golden --update
```

## 🚦 Mock SPI Server

The test suite includes a sophisticated mock SPI server for isolated testing:

### Features

- **Deterministic Responses**: Configurable response patterns
- **Latency Simulation**: Realistic response timing
- **Error Scenarios**: Timeout and failure simulation
- **Concurrent Handling**: Multi-user simulation

### Mock Server Usage

```rust
use common::{MockSpiServer, SearchMockPattern, SpiSearchResponse};

// Set up mock server
let mock_server = MockSpiServer::new().await?;

// Register deterministic responses
mock_server.register_search_mock(
    SearchMockPattern::new()
        .with_query("test function")
        .with_mode("hybrid"),
    SpiSearchResponse::default(),
).await?;

// Use in tests
let output = Command::new("sripgrep")
    .args(&["--spi-url", &mock_server.base_url, "test function"])
    .output()
    .await?;
```

## 📊 Performance Monitoring

### Baseline Performance

Performance baselines are stored in `test_data/benchmarks/baseline.json`:

```json
{
  "sla_targets": {
    "response_time_ms": 750,
    "payload_size_bytes": 65536,
    "concurrent_requests": 10
  },
  "tools": {
    "sripgrep": {
      "avg_response_time_ms": 120,
      "p95_response_time_ms": 250,
      "p99_response_time_ms": 400
    }
  }
}
```

### Benchmark Execution

```bash
# Run full benchmark suite
make bench

# Run specific benchmarks
make bench-spi      # SPI client only
make bench-stress   # Stress tests only

# Generate benchmark reports
cargo bench -- --verbose
```

### Continuous Performance Monitoring

The benchmark suite detects performance regressions by comparing against baseline metrics:

- **Response Time**: Alert if >20% slower than baseline
- **Memory Usage**: Alert if >50% increase in memory usage  
- **Throughput**: Alert if <80% of baseline throughput

## 🔧 Configuration

### Environment Variables

```bash
# Core configuration
LENS_SPI_URL=http://localhost:3000/v1/spi    # SPI server URL
LENS_BUDGET_MS=5000                          # Default budget
LENS_SEED=42                                 # Deterministic seed
RUST_BACKTRACE=1                             # Debug backtraces

# Test behavior
UPDATE_GOLDEN_FILES=true                     # Update golden files
STRICT_SLA=true                              # Fail on SLA violations
SKIP_SLOW_TESTS=false                        # Skip slow benchmarks

# Cross-language testing  
ENABLE_PYTHON_TESTS=true
ENABLE_JAVASCRIPT_TESTS=true
ENABLE_GO_TESTS=false
ENABLE_JAVA_TESTS=false
```

### Test Configuration Files

- `test_data/fixtures/lens.toml` - Lens tool configuration
- `test_data/fixtures/requirements.txt` - Python dependencies
- `.env.test` - Test environment configuration

## 🚨 Troubleshooting

### Common Issues

**1. Tools Not Found**
```bash
# Build all lens tools first
cargo build --release

# Or use debug build
make build-debug
```

**2. SPI Server Connection Failed**
```bash
# Check if mock SPI server is running
./target/debug/test_runner validate

# Or start mock server manually
make mock-spi
```

**3. Cross-Language Tests Failing**
```bash
# Check which language environments are available
./test_data/fixtures/validate_env.sh

# Install missing language runtimes
# Python: install python3
# JavaScript: install node.js
# Go: install go
# Java: install JDK
```

**4. Golden File Mismatches**
```bash
# Update golden files if output format changed
make test-golden-update

# Or examine differences manually
diff test_data/golden/[tool]_[test].json /tmp/actual_output.json
```

**5. Performance Test Failures**
```bash
# Run with less strict SLA requirements
STRICT_SLA=false make test-sla

# Check system resources
top    # CPU usage
df -h  # Disk space
free   # Memory usage
```

### Debug Mode

Enable verbose output for debugging:

```bash
# Verbose test output
RUST_LOG=debug cargo test -- --nocapture

# Test runner verbose mode
./target/debug/test_runner integration --verbose

# Benchmark debug mode
cargo bench -- --verbose
```

## 📈 CI/CD Integration

### GitHub Actions Example

```yaml
name: Test Suite
on: [push, pull_request]
jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      - name: Setup test environment
        run: make ci-setup
      - name: Run test suite
        run: make ci-test
      - name: Generate coverage
        run: make ci-coverage
```

### Makefile Targets for CI

```bash
make ci-setup     # Set up CI environment
make ci-test      # Run CI test suite
make ci-coverage  # Generate coverage reports
```

## 🤝 Contributing to Tests

### Adding New Tests

1. **Integration Tests**: Add to `integration_tests.rs`
2. **Benchmarks**: Add to `benchmark_tests.rs` or `benches/`  
3. **Golden Files**: Place in `test_data/golden/`
4. **Test Data**: Add to appropriate `test_data/` subdirectory

### Test Writing Guidelines

1. **Use the Common Module**: Leverage shared utilities in `common/mod.rs`
2. **Follow Naming Conventions**: Use descriptive test names
3. **Test Documentation**: Include docstrings explaining test purpose
4. **Mock Usage**: Use mock SPI server for isolated tests
5. **Error Handling**: Test both success and failure scenarios
6. **Performance**: Include performance assertions where relevant

### Example New Test

```rust
#[tokio::test]
async fn test_new_lens_tool_feature() -> Result<()> {
    let config = setup_test();
    
    // Set up test environment
    let mock_server = MockSpiServer::new().await?;
    let test_repo = TestRepo::new(vec![Language::Rust])?;
    
    // Register mock responses
    mock_server.register_search_mock(
        SearchMockPattern::new().with_query("new_feature"),
        SpiSearchResponse::default(),
    ).await?;
    
    // Execute test
    let output = Command::new("stool")  // New lens tool
        .args(&[
            "--spi-url", &mock_server.base_url,
            "--format", "jsonl",
            "new_feature"
        ])
        .current_dir(test_repo.path())
        .output()
        .await?;
    
    // Validate results
    assert!(output.status.success());
    
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
    
    // Validate JSONL structure
    for line in stdout.lines() {
        let _json: serde_json::Value = serde_json::from_str(line)?;
    }
    
    Ok(())
}
```

## 📚 Additional Resources

- [Grimoire Architecture Documentation](../ARCHITECTURE.md)
- [Lens CLI SDK Documentation](../lens-cli-sdk/README.md)
- [Performance Benchmarking Guide](./test_data/benchmarks/README.md)
- [Cross-Language Testing Guide](./test_data/repositories/README.md)

## 🎉 Summary

This comprehensive test suite provides:

- ✅ **90%+ Test Coverage** across all lens tools
- ✅ **Deterministic Testing** with golden file validation
- ✅ **Performance Validation** against SLA requirements (≤750ms, ≤64KB)
- ✅ **Cross-Language Support** for 6 programming languages
- ✅ **Budget-Aware Testing** with graceful degradation validation
- ✅ **Integration Testing** for multi-tool workflows
- ✅ **Property-Based Testing** for robustness validation
- ✅ **Mock Infrastructure** for isolated, reliable testing
- ✅ **CI/CD Integration** with automated quality gates

The test suite ensures the grimoire lens toolkit meets its design requirements for deterministic, performant, and reliable operation across diverse development workflows.