//! Test runner binary for the grimoire lens toolkit
//!
//! This binary provides a command-line interface for running specific test suites
//! and scenarios, useful for CI/CD and development workflows.

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::process;
use tokio::time::Instant;
use tracing::{info, warn, error};

mod test_suites;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Commands,
    
    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,
    
    /// Quiet mode (errors only)
    #[arg(short, long)]
    quiet: bool,
    
    /// Fail fast on first error
    #[arg(short, long)]
    fail_fast: bool,
    
    /// Number of parallel workers
    #[arg(short, long, default_value_t = 4)]
    parallel: usize,
}

#[derive(Subcommand)]
enum Commands {
    /// Run integration tests
    Integration {
        /// Specific test pattern to run
        #[arg(short, long)]
        pattern: Option<String>,
        
        /// SPI server URL for testing
        #[arg(long, default_value = "http://localhost:3000/v1/spi")]
        spi_url: String,
    },
    
    /// Run benchmark tests
    Benchmarks {
        /// Benchmark duration in seconds
        #[arg(short, long, default_value_t = 10)]
        duration: u64,
        
        /// Number of iterations
        #[arg(short, long, default_value_t = 100)]
        iterations: u64,
        
        /// Output format (json, csv, text)
        #[arg(long, default_value = "text")]
        format: String,
    },
    
    /// Run cross-language tests
    CrossLang {
        /// Languages to test (comma-separated)
        #[arg(short, long)]
        languages: Option<String>,
        
        /// SPI server URL for testing
        #[arg(long, default_value = "http://localhost:3000/v1/spi")]
        spi_url: String,
    },
    
    /// Validate golden files
    Golden {
        /// Update golden files instead of comparing
        #[arg(short, long)]
        update: bool,
        
        /// Specific tool to test
        #[arg(short, long)]
        tool: Option<String>,
    },
    
    /// Run SLA compliance tests
    Sla {
        /// Strict mode (fail on any SLA violation)
        #[arg(short, long)]
        strict: bool,
        
        /// Custom SLA targets file
        #[arg(long)]
        targets: Option<String>,
    },
    
    /// Run all test suites
    All {
        /// Skip long-running tests
        #[arg(long)]
        skip_slow: bool,
        
        /// SPI server URL for testing
        #[arg(long, default_value = "http://localhost:3000/v1/spi")]
        spi_url: String,
    },
    
    /// Validate test environment
    Validate,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    
    // Initialize tracing
    let subscriber = tracing_subscriber::FmtSubscriber::builder()
        .with_max_level(if args.verbose {
            tracing::Level::DEBUG
        } else if args.quiet {
            tracing::Level::ERROR
        } else {
            tracing::Level::INFO
        })
        .finish();
    tracing::subscriber::set_global_default(subscriber)
        .expect("Failed to set tracing subscriber");

    info!("Starting grimoire test runner");
    let start_time = Instant::now();
    
    let result = match args.command {
        Commands::Integration { pattern, spi_url } => {
            info!("Running integration tests");
            test_suites::run_integration_tests(pattern, spi_url, args.fail_fast, args.parallel).await
        }
        
        Commands::Benchmarks { duration, iterations, format } => {
            info!("Running benchmark tests");
            test_suites::run_benchmark_tests(duration, iterations, format, args.parallel).await
        }
        
        Commands::CrossLang { languages, spi_url } => {
            info!("Running cross-language tests");
            test_suites::run_cross_language_tests(languages, spi_url, args.fail_fast).await
        }
        
        Commands::Golden { update, tool } => {
            info!("Running golden file tests");
            test_suites::run_golden_file_tests(update, tool, args.fail_fast).await
        }
        
        Commands::Sla { strict, targets } => {
            info!("Running SLA compliance tests");
            test_suites::run_sla_compliance_tests(strict, targets, args.fail_fast).await
        }
        
        Commands::All { skip_slow, spi_url } => {
            info!("Running all test suites");
            test_suites::run_all_tests(skip_slow, spi_url, args.fail_fast, args.parallel).await
        }
        
        Commands::Validate => {
            info!("Validating test environment");
            test_suites::validate_test_environment().await
        }
    };

    let duration = start_time.elapsed();
    
    match result {
        Ok(()) => {
            info!("Test runner completed successfully in {:.2}s", duration.as_secs_f64());
            process::exit(0);
        }
        Err(e) => {
            error!("Test runner failed: {}", e);
            error!("Total runtime: {:.2}s", duration.as_secs_f64());
            process::exit(1);
        }
    }
}

mod test_suites {
    use anyhow::{Result, Context};
    use std::collections::HashMap;
    use tokio::process::Command;
    use tracing::{info, warn, error, debug};

    pub async fn run_integration_tests(
        pattern: Option<String>,
        spi_url: String,
        fail_fast: bool,
        parallel: usize,
    ) -> Result<()> {
        info!("Running integration tests with SPI URL: {}", spi_url);
        
        let mut cmd = Command::new("cargo");
        cmd.args(&["test", "--test", "integration_tests"]);
        
        if let Some(pattern) = pattern {
            cmd.arg(&pattern);
            info!("Filtering tests with pattern: {}", pattern);
        }
        
        cmd.env("LENS_SPI_URL", spi_url);
        cmd.env("RUST_BACKTRACE", "1");
        
        if fail_fast {
            cmd.arg("--");
            cmd.arg("--fail-fast");
        }
        
        let output = cmd.output().await
            .context("Failed to run integration tests")?;
        
        if output.status.success() {
            info!("Integration tests passed");
            Ok(())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            error!("Integration tests failed: {}", stderr);
            Err(anyhow::anyhow!("Integration tests failed"))
        }
    }

    pub async fn run_benchmark_tests(
        duration: u64,
        iterations: u64,
        format: String,
        parallel: usize,
    ) -> Result<()> {
        info!("Running benchmark tests: {}s duration, {} iterations", duration, iterations);
        
        let mut cmd = Command::new("cargo");
        cmd.args(&["bench", "--bench", "integration_benchmarks"]);
        
        cmd.env("BENCHMARK_DURATION", duration.to_string());
        cmd.env("BENCHMARK_ITERATIONS", iterations.to_string());
        cmd.env("BENCHMARK_FORMAT", format);
        
        let output = cmd.output().await
            .context("Failed to run benchmark tests")?;
        
        if output.status.success() {
            info!("Benchmark tests completed");
            Ok(())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            error!("Benchmark tests failed: {}", stderr);
            Err(anyhow::anyhow!("Benchmark tests failed"))
        }
    }

    pub async fn run_cross_language_tests(
        languages: Option<String>,
        spi_url: String,
        fail_fast: bool,
    ) -> Result<()> {
        let language_list = languages.unwrap_or_else(|| "rust,python,javascript".to_string());
        info!("Running cross-language tests for: {}", language_list);
        
        let mut cmd = Command::new("cargo");
        cmd.args(&["test", "--test", "integration_tests", "cross_language"]);
        
        cmd.env("LENS_SPI_URL", spi_url);
        cmd.env("TEST_LANGUAGES", language_list);
        cmd.env("RUST_BACKTRACE", "1");
        
        let output = cmd.output().await
            .context("Failed to run cross-language tests")?;
        
        if output.status.success() {
            info!("Cross-language tests passed");
            Ok(())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            error!("Cross-language tests failed: {}", stderr);
            Err(anyhow::anyhow!("Cross-language tests failed"))
        }
    }

    pub async fn run_golden_file_tests(
        update: bool,
        tool: Option<String>,
        fail_fast: bool,
    ) -> Result<()> {
        if update {
            info!("Updating golden files");
        } else {
            info!("Validating golden files");
        }
        
        let mut cmd = Command::new("cargo");
        cmd.args(&["test", "--test", "integration_tests", "golden"]);
        
        if update {
            cmd.env("UPDATE_GOLDEN_FILES", "1");
        }
        
        if let Some(tool) = tool {
            cmd.env("GOLDEN_FILE_TOOL", tool);
            info!("Testing golden files for specific tool");
        }
        
        cmd.env("RUST_BACKTRACE", "1");
        
        let output = cmd.output().await
            .context("Failed to run golden file tests")?;
        
        if output.status.success() {
            if update {
                info!("Golden files updated successfully");
            } else {
                info!("Golden file validation passed");
            }
            Ok(())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            error!("Golden file tests failed: {}", stderr);
            Err(anyhow::anyhow!("Golden file tests failed"))
        }
    }

    pub async fn run_sla_compliance_tests(
        strict: bool,
        targets_file: Option<String>,
        fail_fast: bool,
    ) -> Result<()> {
        info!("Running SLA compliance tests (strict: {})", strict);
        
        let mut cmd = Command::new("cargo");
        cmd.args(&["test", "--test", "integration_tests", "sla"]);
        
        if strict {
            cmd.env("STRICT_SLA", "1");
        }
        
        if let Some(targets) = targets_file {
            cmd.env("SLA_TARGETS_FILE", targets);
            info!("Using custom SLA targets file");
        }
        
        cmd.env("RUST_BACKTRACE", "1");
        
        let output = cmd.output().await
            .context("Failed to run SLA compliance tests")?;
        
        if output.status.success() {
            info!("SLA compliance tests passed");
            Ok(())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            if strict {
                error!("SLA compliance tests failed in strict mode: {}", stderr);
            } else {
                warn!("SLA compliance tests had issues (non-strict): {}", stderr);
            }
            Err(anyhow::anyhow!("SLA compliance tests failed"))
        }
    }

    pub async fn run_all_tests(
        skip_slow: bool,
        spi_url: String,
        fail_fast: bool,
        parallel: usize,
    ) -> Result<()> {
        info!("Running all test suites (skip_slow: {})", skip_slow);
        
        let mut results = HashMap::new();
        let mut total_errors = 0;

        // Run integration tests
        info!("🔄 Running integration tests...");
        match run_integration_tests(None, spi_url.clone(), fail_fast, parallel).await {
            Ok(()) => {
                results.insert("integration", true);
                info!("✅ Integration tests passed");
            }
            Err(e) => {
                results.insert("integration", false);
                error!("❌ Integration tests failed: {}", e);
                total_errors += 1;
                if fail_fast {
                    return Err(e);
                }
            }
        }

        // Run cross-language tests
        info!("🔄 Running cross-language tests...");
        match run_cross_language_tests(None, spi_url.clone(), fail_fast).await {
            Ok(()) => {
                results.insert("cross_language", true);
                info!("✅ Cross-language tests passed");
            }
            Err(e) => {
                results.insert("cross_language", false);
                error!("❌ Cross-language tests failed: {}", e);
                total_errors += 1;
                if fail_fast {
                    return Err(e);
                }
            }
        }

        // Run golden file tests
        info!("🔄 Running golden file tests...");
        match run_golden_file_tests(false, None, fail_fast).await {
            Ok(()) => {
                results.insert("golden_files", true);
                info!("✅ Golden file tests passed");
            }
            Err(e) => {
                results.insert("golden_files", false);
                error!("❌ Golden file tests failed: {}", e);
                total_errors += 1;
                if fail_fast {
                    return Err(e);
                }
            }
        }

        // Run SLA compliance tests
        info!("🔄 Running SLA compliance tests...");
        match run_sla_compliance_tests(false, None, fail_fast).await {
            Ok(()) => {
                results.insert("sla_compliance", true);
                info!("✅ SLA compliance tests passed");
            }
            Err(e) => {
                results.insert("sla_compliance", false);
                error!("❌ SLA compliance tests failed: {}", e);
                total_errors += 1;
                if fail_fast {
                    return Err(e);
                }
            }
        }

        // Run benchmarks if not skipping slow tests
        if !skip_slow {
            info!("🔄 Running benchmark tests...");
            match run_benchmark_tests(5, 50, "text".to_string(), parallel).await {
                Ok(()) => {
                    results.insert("benchmarks", true);
                    info!("✅ Benchmark tests passed");
                }
                Err(e) => {
                    results.insert("benchmarks", false);
                    error!("❌ Benchmark tests failed: {}", e);
                    total_errors += 1;
                    if fail_fast {
                        return Err(e);
                    }
                }
            }
        } else {
            info!("⏭️  Skipping benchmark tests (slow tests disabled)");
        }

        // Print summary
        info!("");
        info!("📊 Test Suite Summary:");
        for (suite, passed) in &results {
            let status = if *passed { "✅ PASS" } else { "❌ FAIL" };
            info!("  {}: {}", suite, status);
        }

        let total_suites = results.len();
        let passed_suites = results.values().filter(|&&v| v).count();
        
        info!("");
        info!("🎯 Overall Result: {}/{} test suites passed", passed_suites, total_suites);

        if total_errors > 0 {
            error!("{} test suite(s) failed", total_errors);
            Err(anyhow::anyhow!("{} test suite(s) failed", total_errors))
        } else {
            info!("🎉 All test suites passed!");
            Ok(())
        }
    }

    pub async fn validate_test_environment() -> Result<()> {
        info!("Validating test environment...");
        
        // Check if validation script exists and is executable
        let validate_script = std::path::Path::new("test_data/fixtures/validate_env.sh");
        
        if !validate_script.exists() {
            return Err(anyhow::anyhow!("Validation script not found at {:?}", validate_script));
        }
        
        let mut cmd = Command::new("bash");
        cmd.arg(validate_script);
        
        let output = cmd.output().await
            .context("Failed to run validation script")?;
        
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        
        // Print validation output
        for line in stdout.lines() {
            if line.starts_with("✅") {
                info!("{}", line);
            } else if line.starts_with("❌") {
                error!("{}", line);
            } else if line.starts_with("⚠️") {
                warn!("{}", line);
            } else {
                debug!("{}", line);
            }
        }

        if !stderr.is_empty() {
            warn!("Validation stderr: {}", stderr);
        }
        
        if output.status.success() {
            info!("✅ Test environment validation passed");
            Ok(())
        } else {
            error!("❌ Test environment validation failed");
            Err(anyhow::anyhow!("Test environment validation failed"))
        }
    }
}