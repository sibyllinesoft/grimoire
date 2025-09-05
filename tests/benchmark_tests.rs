//! Performance benchmark tests for the grimoire lens toolkit
//!
//! This module contains comprehensive benchmarks that validate:
//! - Response time performance against 750ms SLA target
//! - Payload size constraints (<=64KB) 
//! - Throughput and concurrency characteristics
//! - Memory usage and resource efficiency
//! - Performance regression detection across releases
//! - Cross-language performance consistency

use anyhow::Result;
use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tokio::process::Command;
use tokio::runtime::Runtime;
use tracing::{info, warn};

mod common;
use common::{
    init_test_tracing, MockSpiServer, SearchMockPattern, SpiSearchResponse,
    TestRepo, Language, PerformanceBenchmarker, PerformanceMetrics,
    BudgetTester,
};

/// SLA targets from CUE specification
const SLA_RESPONSE_TIME_MS: u64 = 750;
const SLA_PAYLOAD_SIZE_BYTES: usize = 64 * 1024;
const SLA_CONCURRENT_REQUESTS: usize = 10;

/// Benchmark configuration
#[derive(Debug, Clone)]
struct BenchmarkConfig {
    sample_size: usize,
    measurement_time: Duration,
    warm_up_time: Duration,
    timeout: Duration,
}

impl Default for BenchmarkConfig {
    fn default() -> Self {
        Self {
            sample_size: 100,
            measurement_time: Duration::from_secs(10),
            warm_up_time: Duration::from_secs(3),
            timeout: Duration::from_secs(30),
        }
    }
}

/// Performance test suite runner
struct PerformanceTestSuite {
    runtime: Runtime,
    mock_server: Option<MockSpiServer>,
    test_repo: Option<TestRepo>,
    benchmarker: PerformanceBenchmarker,
}

impl PerformanceTestSuite {
    fn new() -> Result<Self> {
        init_test_tracing();
        
        let runtime = Runtime::new()?;
        
        Ok(Self {
            runtime,
            mock_server: None,
            test_repo: None,
            benchmarker: PerformanceBenchmarker::new(),
        })
    }

    async fn setup(&mut self) -> Result<()> {
        // Set up mock SPI server
        let mock_server = MockSpiServer::new().await?;
        
        // Register various response patterns for benchmarking
        self.register_benchmark_mocks(&mock_server).await?;
        
        // Create test repository with multiple languages
        let test_repo = TestRepo::new(vec![
            Language::Rust,
            Language::Python, 
            Language::JavaScript,
            Language::TypeScript,
            Language::Go,
        ])?;
        
        self.mock_server = Some(mock_server);
        self.test_repo = Some(test_repo);
        
        Ok(())
    }

    async fn register_benchmark_mocks(&self, server: &MockSpiServer) -> Result<()> {
        // Small response (under 1KB)
        server.register_search_mock(
            SearchMockPattern::new().with_query("small_query"),
            SpiSearchResponse {
                hits: vec![
                    common::SearchHit {
                        file: "src/main.rs".to_string(),
                        line: 10,
                        col: 1,
                        score: 0.95,
                        snippet: Some("fn main() {".to_string()),
                        ..Default::default()
                    }
                ],
                total: 1,
                ..Default::default()
            },
        ).await?;

        // Medium response (around 8KB)
        let medium_hits: Vec<_> = (0..50).map(|i| common::SearchHit {
            file: format!("src/module_{}.rs", i),
            line: 10 + i as u32,
            col: 1,
            score: 0.9 - (i as f64 * 0.01),
            snippet: Some(format!("pub fn function_{}() {{ /* implementation {} */ }}", i, "x".repeat(50))),
            context_before: Some(format!("/// Documentation for function {}", i)),
            context_after: Some(format!("    // Function {} body with substantial content", i)),
            why: Some(format!("Pattern match in function {}", i)),
            lang: Some("rust".to_string()),
            symbol_kind: Some("function".to_string()),
            ast_path: Some(format!("SourceFile.ItemList.Item[{}].Function", i)),
            pattern_type: Some("identifier".to_string()),
            symbol_name: Some(format!("function_{}", i)),
            signature: Some(format!("pub fn function_{}() -> Result<(), Error>", i)),
            reference: Some(format!("rust:test:src/module_{}.rs:{}:1", i, 10 + i)),
            source_hash: Some(format!("hash_{:08x}", i)),
        }).collect();

        server.register_search_mock(
            SearchMockPattern::new().with_query("medium_query"),
            SpiSearchResponse {
                hits: medium_hits,
                total: 50,
                latency_ms: common::LatencyBreakdown {
                    total: 150,
                    stage_a: 50,
                    stage_b: 70,
                    stage_c: 30,
                },
                refs: (0..50).map(|i| format!("rust:test:src/module_{}.rs:{}:1", i, 10 + i)).collect(),
            },
        ).await?;

        // Large response (near 64KB limit)
        let large_content = "x".repeat(1000); // 1KB of content per hit
        let large_hits: Vec<_> = (0..60).map(|i| common::SearchHit {
            file: format!("src/large_module_{}.rs", i),
            line: 100 + i as u32,
            col: 1,
            score: 0.85,
            snippet: Some(format!("Large function content: {}", large_content)),
            context_before: Some(large_content.clone()),
            context_after: Some(large_content.clone()),
            why: Some(format!("Match in large file {}", i)),
            lang: Some("rust".to_string()),
            symbol_kind: Some("function".to_string()),
            ast_path: Some(format!("SourceFile.ItemList.Item[{}].Function", i)),
            pattern_type: Some("identifier".to_string()),
            symbol_name: Some(format!("large_function_{}", i)),
            signature: Some(format!("pub fn large_function_{}() -> Result<LargeStruct, Error>", i)),
            reference: Some(format!("rust:test:src/large_module_{}.rs:{}:1", i, 100 + i)),
            source_hash: Some(format!("large_hash_{:08x}", i)),
        }).collect();

        server.register_search_mock(
            SearchMockPattern::new().with_query("large_query"),
            SpiSearchResponse {
                hits: large_hits,
                total: 60,
                latency_ms: common::LatencyBreakdown {
                    total: 300,
                    stage_a: 100,
                    stage_b: 150,
                    stage_c: 50,
                },
                refs: (0..60).map(|i| format!("rust:test:src/large_module_{}.rs:{}:1", i, 100 + i)).collect(),
            },
        ).await?;

        // Timeout scenario for stress testing
        server.register_timeout_mock(1000).await?;

        Ok(())
    }

    fn benchmark_tool_response_time(
        &mut self, 
        c: &mut Criterion,
        tool_name: &str,
    ) {
        if self.mock_server.is_none() {
            warn!("Mock server not set up, skipping benchmark for {}", tool_name);
            return;
        }

        let mock_server = self.mock_server.as_ref().unwrap();
        let test_repo = self.test_repo.as_ref().unwrap();
        
        let mut group = c.benchmark_group(format!("{}_response_time", tool_name));
        group.measurement_time(Duration::from_secs(10));
        group.sample_size(50);

        // Test different payload sizes
        for query in &["small_query", "medium_query", "large_query"] {
            group.bench_with_input(
                BenchmarkId::new(tool_name, query),
                query,
                |b, &query| {
                    b.to_async(&self.runtime).iter(|| async {
                        let start = Instant::now();
                        
                        let output = Command::new(tool_name)
                            .args(&[
                                "--spi-url", &mock_server.base_url,
                                "--format", "jsonl",
                                "--budget-ms", "5000",
                                "--quiet",
                                query
                            ])
                            .current_dir(test_repo.path())
                            .output()
                            .await;

                        let duration = start.elapsed();

                        // Validate SLA compliance within benchmark
                        if let Ok(output) = output {
                            let output_size = output.stdout.len();
                            
                            if duration.as_millis() > SLA_RESPONSE_TIME_MS as u128 {
                                warn!("SLA violation: {}ms > {}ms for {} with {}", 
                                      duration.as_millis(), SLA_RESPONSE_TIME_MS, tool_name, query);
                            }

                            if output_size > SLA_PAYLOAD_SIZE_BYTES {
                                warn!("Payload SLA violation: {} bytes > {} bytes for {} with {}", 
                                      output_size, SLA_PAYLOAD_SIZE_BYTES, tool_name, query);
                            }
                        }

                        duration
                    });
                }
            );
        }

        group.finish();
    }

    fn benchmark_tool_throughput(
        &mut self,
        c: &mut Criterion,
        tool_name: &str,
    ) {
        if self.mock_server.is_none() {
            warn!("Mock server not set up, skipping throughput benchmark for {}", tool_name);
            return;
        }

        let mock_server = self.mock_server.as_ref().unwrap();
        let test_repo = self.test_repo.as_ref().unwrap();
        
        let mut group = c.benchmark_group(format!("{}_throughput", tool_name));
        group.measurement_time(Duration::from_secs(15));
        group.sample_size(20);

        // Test concurrent request handling
        for &concurrent_requests in &[1, 5, 10, 20] {
            group.throughput(Throughput::Elements(concurrent_requests));
            
            group.bench_with_input(
                BenchmarkId::new(tool_name, concurrent_requests),
                &concurrent_requests,
                |b, &concurrent_requests| {
                    b.to_async(&self.runtime).iter(|| async {
                        let start = Instant::now();
                        
                        // Launch concurrent requests
                        let mut handles = Vec::new();
                        for i in 0..concurrent_requests {
                            let server_url = mock_server.base_url.clone();
                            let repo_path = test_repo.path().to_path_buf();
                            let tool = tool_name.to_string();
                            
                            let handle = tokio::spawn(async move {
                                Command::new(tool)
                                    .args(&[
                                        "--spi-url", &server_url,
                                        "--format", "jsonl", 
                                        "--budget-ms", "2000",
                                        "--quiet",
                                        "medium_query"
                                    ])
                                    .current_dir(repo_path)
                                    .output()
                                    .await
                            });
                            
                            handles.push(handle);
                        }

                        // Wait for all requests to complete
                        let mut successful_requests = 0;
                        let mut total_output_size = 0;
                        
                        for handle in handles {
                            if let Ok(Ok(output)) = handle.await {
                                if output.status.success() {
                                    successful_requests += 1;
                                    total_output_size += output.stdout.len();
                                }
                            }
                        }

                        let duration = start.elapsed();
                        
                        // Log throughput metrics
                        if successful_requests > 0 {
                            let requests_per_second = successful_requests as f64 / duration.as_secs_f64();
                            info!("{} throughput: {:.2} req/s ({} concurrent)", 
                                  tool_name, requests_per_second, concurrent_requests);
                        }

                        duration
                    });
                }
            );
        }

        group.finish();
    }

    fn benchmark_cross_language_performance(
        &mut self,
        c: &mut Criterion,
        tool_name: &str,
    ) {
        if self.mock_server.is_none() {
            return;
        }

        let mock_server = self.mock_server.as_ref().unwrap();
        
        let mut group = c.benchmark_group(format!("{}_cross_language", tool_name));
        group.measurement_time(Duration::from_secs(8));
        group.sample_size(30);

        // Test performance across different languages
        let languages = vec![
            Language::Rust,
            Language::Python,
            Language::JavaScript, 
            Language::TypeScript,
            Language::Go,
        ];

        for language in languages {
            let test_repo = match TestRepo::new(vec![language.clone()]) {
                Ok(repo) => repo,
                Err(_) => continue,
            };

            group.bench_with_input(
                BenchmarkId::new(tool_name, format!("{:?}", language)),
                &language,
                |b, _language| {
                    b.to_async(&self.runtime).iter(|| async {
                        let start = Instant::now();
                        
                        let output = Command::new(tool_name)
                            .args(&[
                                "--spi-url", &mock_server.base_url,
                                "--format", "jsonl",
                                "--budget-ms", "3000", 
                                "--quiet",
                                "function"
                            ])
                            .current_dir(test_repo.path())
                            .output()
                            .await;

                        let duration = start.elapsed();

                        // Track language-specific performance characteristics
                        if let Ok(output) = output {
                            if output.status.success() {
                                let output_size = output.stdout.len();
                                info!("{} with {:?}: {}ms, {} bytes", 
                                      tool_name, _language, duration.as_millis(), output_size);
                            }
                        }

                        duration
                    });
                }
            );
        }

        group.finish();
    }

    fn benchmark_memory_usage(
        &mut self,
        c: &mut Criterion, 
        tool_name: &str,
    ) {
        if self.mock_server.is_none() {
            return;
        }

        let mock_server = self.mock_server.as_ref().unwrap();
        let test_repo = self.test_repo.as_ref().unwrap();
        
        let mut group = c.benchmark_group(format!("{}_memory", tool_name));
        group.measurement_time(Duration::from_secs(5));
        group.sample_size(20);

        // Test memory usage with different query sizes
        for query in &["small_query", "medium_query", "large_query"] {
            group.bench_with_input(
                BenchmarkId::new(tool_name, query),
                query,
                |b, &query| {
                    b.to_async(&self.runtime).iter(|| async {
                        // Get initial memory baseline (approximation)
                        let initial_memory = get_process_memory().unwrap_or(0);
                        
                        let start = Instant::now();
                        
                        let output = Command::new(tool_name)
                            .args(&[
                                "--spi-url", &mock_server.base_url,
                                "--format", "jsonl",
                                "--budget-ms", "3000",
                                "--quiet", 
                                query
                            ])
                            .current_dir(test_repo.path())
                            .output()
                            .await;

                        let duration = start.elapsed();
                        let final_memory = get_process_memory().unwrap_or(0);
                        
                        if let Ok(output) = output {
                            let memory_delta = final_memory.saturating_sub(initial_memory);
                            
                            info!("{} memory usage with {}: {} KB delta", 
                                  tool_name, query, memory_delta / 1024);
                        }

                        duration
                    });
                }
            );
        }

        group.finish();
    }
}

// Helper function to get approximate process memory usage
fn get_process_memory() -> Result<u64> {
    // This is a simplified implementation
    // In production, you'd use more sophisticated memory profiling
    #[cfg(target_os = "linux")]
    {
        let status = std::fs::read_to_string("/proc/self/status")?;
        for line in status.lines() {
            if line.starts_with("VmRSS:") {
                if let Some(kb_str) = line.split_whitespace().nth(1) {
                    if let Ok(kb) = kb_str.parse::<u64>() {
                        return Ok(kb * 1024); // Convert to bytes
                    }
                }
            }
        }
    }
    
    Ok(0) // Fallback for non-Linux systems
}

/// Benchmark all primary lens tools
fn benchmark_all_tools(c: &mut Criterion) {
    let mut suite = match PerformanceTestSuite::new() {
        Ok(suite) => suite,
        Err(e) => {
            warn!("Failed to create performance test suite: {}", e);
            return;
        }
    };

    // Set up test environment
    if let Err(e) = suite.runtime.block_on(suite.setup()) {
        warn!("Failed to set up test environment: {}", e);
        return;
    }

    let tools_to_benchmark = &[
        "sripgrep",   // Primary search tool
        "scontext",   // Context extraction
        "simpact",    // Impact analysis
        "sgraph",     // Graph analysis
    ];

    for &tool_name in tools_to_benchmark {
        info!("Running performance benchmarks for {}", tool_name);
        
        // Response time benchmarks (most critical)
        suite.benchmark_tool_response_time(c, tool_name);
        
        // Throughput benchmarks
        suite.benchmark_tool_throughput(c, tool_name);
        
        // Cross-language performance
        suite.benchmark_cross_language_performance(c, tool_name);
        
        // Memory usage benchmarks
        suite.benchmark_memory_usage(c, tool_name);
    }
}

/// Benchmark SPI client performance specifically
fn benchmark_spi_client(c: &mut Criterion) {
    let mut suite = match PerformanceTestSuite::new() {
        Ok(suite) => suite,
        Err(e) => {
            warn!("Failed to create SPI benchmark suite: {}", e);
            return;
        }
    };

    if let Err(e) = suite.runtime.block_on(suite.setup()) {
        warn!("Failed to set up SPI test environment: {}", e);
        return;
    }

    let mut group = c.benchmark_group("spi_client");
    group.measurement_time(Duration::from_secs(10));
    group.sample_size(100);

    if let Some(mock_server) = &suite.mock_server {
        // Test raw SPI client performance without tool overhead
        group.bench_function("direct_spi_call", |b| {
            b.to_async(&suite.runtime).iter(|| async {
                let client = lens_cli_sdk::LensClient::new(mock_server.base_url.clone(), 5000);
                
                let request = lens_cli_sdk::SpiSearchRequest {
                    repo_sha: "main".to_string(),
                    q: "medium_query".to_string(),
                    mode: lens_cli_sdk::SearchMode::Hybrid,
                    fuzzy: 1,
                    k: 20,
                    timeout_ms: Some(3000),
                    scopes: None,
                    constraints: None,
                    budget_ms: Some(3000),
                    context_tokens: Some(2048),
                    r#return: Some(lens_cli_sdk::SpiReturnOptions {
                        ast_path: Some(true),
                        neighbors: Some(false),
                        why: Some(true),
                    }),
                };

                client.spi_search(&request).await
            });
        });

        // Test different search modes
        for mode in &["lex", "struct", "hybrid"] {
            group.bench_with_input(
                BenchmarkId::new("spi_search_mode", mode),
                mode,
                |b, &mode| {
                    b.to_async(&suite.runtime).iter(|| async {
                        let client = lens_cli_sdk::LensClient::new(mock_server.base_url.clone(), 5000);
                        
                        let search_mode = match mode {
                            "lex" => lens_cli_sdk::SearchMode::Lex,
                            "struct" => lens_cli_sdk::SearchMode::Struct,
                            "hybrid" => lens_cli_sdk::SearchMode::Hybrid,
                            _ => lens_cli_sdk::SearchMode::Hybrid,
                        };

                        let request = lens_cli_sdk::SpiSearchRequest {
                            repo_sha: "main".to_string(),
                            q: "medium_query".to_string(),
                            mode: search_mode,
                            fuzzy: 1,
                            k: 20,
                            timeout_ms: Some(3000),
                            scopes: None,
                            constraints: None,
                            budget_ms: Some(3000),
                            context_tokens: Some(2048),
                            r#return: Some(lens_cli_sdk::SpiReturnOptions {
                                ast_path: Some(true),
                                neighbors: Some(false),
                                why: Some(true),
                            }),
                        };

                        client.spi_search(&request).await
                    });
                }
            );
        }
    }

    group.finish();
}

/// Stress test to validate graceful degradation under load
fn benchmark_stress_test(c: &mut Criterion) {
    let mut suite = match PerformanceTestSuite::new() {
        Ok(suite) => suite,
        Err(e) => {
            warn!("Failed to create stress test suite: {}", e);
            return;
        }
    };

    if let Err(e) = suite.runtime.block_on(suite.setup()) {
        warn!("Failed to set up stress test environment: {}", e);
        return;
    }

    let mut group = c.benchmark_group("stress_test");
    group.measurement_time(Duration::from_secs(20));
    group.sample_size(10);

    if let Some(mock_server) = &suite.mock_server {
        if let Some(test_repo) = &suite.test_repo {
            // Test with high concurrent load
            for &concurrent_load in &[20, 50, 100] {
                group.bench_with_input(
                    BenchmarkId::new("concurrent_stress", concurrent_load),
                    &concurrent_load,
                    |b, &load| {
                        b.to_async(&suite.runtime).iter(|| async {
                            let start = Instant::now();
                            
                            let mut handles = Vec::new();
                            for i in 0..load {
                                let server_url = mock_server.base_url.clone();
                                let repo_path = test_repo.path().to_path_buf();
                                
                                let handle = tokio::spawn(async move {
                                    let query = if i % 3 == 0 { 
                                        "large_query" 
                                    } else { 
                                        "medium_query" 
                                    };
                                    
                                    Command::new("sripgrep")
                                        .args(&[
                                            "--spi-url", &server_url,
                                            "--format", "jsonl",
                                            "--budget-ms", "1000", // Aggressive budget
                                            "--quiet",
                                            query
                                        ])
                                        .current_dir(repo_path)
                                        .output()
                                        .await
                                });
                                
                                handles.push(handle);
                            }

                            // Wait for all to complete
                            let mut successful = 0;
                            let mut failed = 0;
                            let mut timeouts = 0;

                            for handle in handles {
                                match handle.await {
                                    Ok(Ok(output)) => {
                                        if output.status.success() {
                                            successful += 1;
                                        } else {
                                            let stderr = String::from_utf8_lossy(&output.stderr);
                                            if stderr.contains("timeout") || stderr.contains("budget") {
                                                timeouts += 1;
                                            } else {
                                                failed += 1;
                                            }
                                        }
                                    }
                                    _ => failed += 1,
                                }
                            }

                            let duration = start.elapsed();
                            let success_rate = successful as f64 / load as f64 * 100.0;
                            
                            info!("Stress test ({}): {:.1}% success, {} timeouts, {}ms total", 
                                  load, success_rate, timeouts, duration.as_millis());
                            
                            // Expect graceful degradation, not complete failure
                            if success_rate < 50.0 && timeouts < (load / 2) {
                                warn!("Poor stress test performance: {:.1}% success rate", success_rate);
                            }

                            duration
                        });
                    }
                );
            }
        }
    }

    group.finish();
}

/// Memory leak detection benchmark
fn benchmark_memory_stability(c: &mut Criterion) {
    let mut suite = match PerformanceTestSuite::new() {
        Ok(suite) => suite,
        Err(e) => {
            warn!("Failed to create memory stability suite: {}", e);
            return;
        }
    };

    if let Err(e) = suite.runtime.block_on(suite.setup()) {
        warn!("Failed to set up memory stability test: {}", e);
        return;
    }

    let mut group = c.benchmark_group("memory_stability");
    group.measurement_time(Duration::from_secs(30));
    group.sample_size(5);

    if let Some(mock_server) = &suite.mock_server {
        if let Some(test_repo) = &suite.test_repo {
            group.bench_function("repeated_operations", |b| {
                b.to_async(&suite.runtime).iter(|| async {
                    let initial_memory = get_process_memory().unwrap_or(0);
                    
                    // Perform many operations to detect memory leaks
                    for i in 0..100 {
                        let query = match i % 3 {
                            0 => "small_query",
                            1 => "medium_query", 
                            2 => "large_query",
                            _ => unreachable!(),
                        };

                        let _ = Command::new("sripgrep")
                            .args(&[
                                "--spi-url", &mock_server.base_url,
                                "--format", "jsonl",
                                "--budget-ms", "1000",
                                "--quiet",
                                query
                            ])
                            .current_dir(test_repo.path())
                            .output()
                            .await;
                    }

                    let final_memory = get_process_memory().unwrap_or(0);
                    let memory_growth = final_memory.saturating_sub(initial_memory);
                    
                    // Log memory growth for monitoring
                    info!("Memory growth after 100 operations: {} KB", memory_growth / 1024);
                    
                    // Significant memory growth might indicate a leak
                    if memory_growth > 50 * 1024 * 1024 { // 50MB threshold
                        warn!("Potential memory leak detected: {} KB growth", memory_growth / 1024);
                    }

                    memory_growth
                });
            });
        }
    }

    group.finish();
}

criterion_group!(
    name = benches;
    config = Criterion::default()
        .measurement_time(Duration::from_secs(10))
        .sample_size(50)
        .warm_up_time(Duration::from_secs(3));
    targets = 
        benchmark_all_tools,
        benchmark_spi_client,
        benchmark_stress_test,
        benchmark_memory_stability
);

criterion_main!(benches);

#[cfg(test)]
mod benchmark_validation_tests {
    use super::*;

    #[tokio::test]
    async fn test_benchmark_suite_setup() -> Result<()> {
        let mut suite = PerformanceTestSuite::new()?;
        suite.setup().await?;
        
        assert!(suite.mock_server.is_some());
        assert!(suite.test_repo.is_some());
        
        Ok(())
    }

    #[tokio::test]
    async fn test_sla_compliance_validation() -> Result<()> {
        let mut suite = PerformanceTestSuite::new()?;
        suite.setup().await?;
        
        let budget_tester = BudgetTester::new();
        
        // Test that our SLA constants match the budget tester
        assert_eq!(budget_tester.max_response_time_ms, SLA_RESPONSE_TIME_MS);
        assert_eq!(budget_tester.max_payload_size_bytes as usize, SLA_PAYLOAD_SIZE_BYTES);
        
        Ok(())
    }

    #[test]
    fn test_performance_metrics_calculation() {
        let durations = vec![100.0, 150.0, 200.0, 120.0, 180.0];
        let sizes = vec![1024.0, 2048.0, 1536.0, 1200.0, 1800.0];
        
        let metrics = PerformanceMetrics::from_samples(&durations, &sizes);
        
        assert!(metrics.avg_duration_ms > 0.0);
        assert!(metrics.p95_duration_ms >= metrics.avg_duration_ms);
        assert!(metrics.p99_duration_ms >= metrics.p95_duration_ms);
        assert!(metrics.avg_output_size_bytes > 0.0);
        assert!(metrics.max_output_size_bytes >= metrics.avg_output_size_bytes);
    }

    #[tokio::test]
    async fn test_mock_server_benchmark_responses() -> Result<()> {
        let mut suite = PerformanceTestSuite::new()?;
        suite.setup().await?;
        
        if let Some(mock_server) = &suite.mock_server {
            // Test that mock server responds to benchmark queries
            let client = reqwest::Client::new();
            
            let request = serde_json::json!({
                "repo_sha": "main",
                "q": "small_query",
                "mode": "hybrid",
                "k": 10,
                "budget_ms": 1000
            });

            let response = client
                .post(&format!("{}/search", mock_server.base_url))
                .json(&request)
                .send()
                .await?;

            assert!(response.status().is_success());
            
            let response_body: serde_json::Value = response.json().await?;
            assert!(response_body.get("hits").is_some());
        }
        
        Ok(())
    }
}