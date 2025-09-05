//! Integration benchmarks for the grimoire lens toolkit
//!
//! This benchmark suite measures real-world performance characteristics
//! of the lens tools working together in integrated workflows.

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use std::time::Duration;
use tokio::process::Command;
use tokio::runtime::Runtime;

mod common;
use common::{
    MockSpiServer, SearchMockPattern, SpiSearchResponse, TestRepo, Language,
    PerformanceBenchmarker, BudgetTester, init_test_tracing,
};

/// Integration benchmark suite
struct IntegrationBenchmarks {
    runtime: Runtime,
    mock_server: Option<MockSpiServer>,
    test_repos: Vec<(Language, TestRepo)>,
    benchmarker: PerformanceBenchmarker,
}

impl IntegrationBenchmarks {
    fn new() -> Self {
        init_test_tracing();
        
        Self {
            runtime: Runtime::new().expect("Failed to create async runtime"),
            mock_server: None,
            test_repos: Vec::new(),
            benchmarker: PerformanceBenchmarker::new(),
        }
    }

    async fn setup(&mut self) -> anyhow::Result<()> {
        // Set up mock SPI server
        let mock_server = MockSpiServer::new().await?;
        self.register_mock_responses(&mock_server).await?;
        self.mock_server = Some(mock_server);

        // Create test repositories for different languages
        let languages = vec![
            Language::Rust,
            Language::Python,
            Language::JavaScript,
            Language::TypeScript,
        ];

        for language in languages {
            let test_repo = TestRepo::new(vec![language.clone()])?;
            self.test_repos.push((language, test_repo));
        }

        Ok(())
    }

    async fn register_mock_responses(&self, server: &MockSpiServer) -> anyhow::Result<()> {
        // Register various response patterns for realistic benchmarking
        
        // Fast response (< 100ms simulation)
        server.register_search_mock(
            SearchMockPattern::new().with_query("fast_query"),
            SpiSearchResponse {
                hits: vec![common::SearchHit {
                    file: "src/main.rs".to_string(),
                    line: 10,
                    col: 1,
                    score: 0.95,
                    snippet: Some("fn main() {".to_string()),
                    reference: Some("rust:main:src/main.rs:10:1".to_string()),
                    ..Default::default()
                }],
                total: 1,
                latency_ms: common::LatencyBreakdown {
                    total: 50,
                    stage_a: 15,
                    stage_b: 25,
                    stage_c: 10,
                },
                refs: vec!["rust:main:src/main.rs:10:1".to_string()],
            },
        ).await?;

        // Medium response (200-400ms simulation)
        let medium_hits: Vec<_> = (0..10).map(|i| common::SearchHit {
            file: format!("src/module_{}.rs", i),
            line: 10 + i as u32,
            col: 1,
            score: 0.9 - (i as f64 * 0.05),
            snippet: Some(format!("pub fn function_{}() {{", i)),
            reference: Some(format!("rust:main:src/module_{}.rs:{}:1", i, 10 + i)),
            ..Default::default()
        }).collect();

        server.register_search_mock(
            SearchMockPattern::new().with_query("medium_query"),
            SpiSearchResponse {
                hits: medium_hits,
                total: 10,
                latency_ms: common::LatencyBreakdown {
                    total: 300,
                    stage_a: 80,
                    stage_b: 150,
                    stage_c: 70,
                },
                refs: (0..10).map(|i| format!("rust:main:src/module_{}.rs:{}:1", i, 10 + i)).collect(),
            },
        ).await?;

        // Slow response (500-700ms simulation)
        let slow_hits: Vec<_> = (0..25).map(|i| common::SearchHit {
            file: format!("src/large_{}.rs", i),
            line: 20 + i as u32,
            col: 1,
            score: 0.85,
            snippet: Some(format!("Complex function {} with many parameters", i)),
            context_before: Some("/// Comprehensive documentation".to_string()),
            context_after: Some("    // Implementation details".to_string()),
            reference: Some(format!("rust:main:src/large_{}.rs:{}:1", i, 20 + i)),
            ..Default::default()
        }).collect();

        server.register_search_mock(
            SearchMockPattern::new().with_query("slow_query"),
            SpiSearchResponse {
                hits: slow_hits,
                total: 25,
                latency_ms: common::LatencyBreakdown {
                    total: 600,
                    stage_a: 150,
                    stage_b: 300,
                    stage_c: 150,
                },
                refs: (0..25).map(|i| format!("rust:main:src/large_{}.rs:{}:1", i, 20 + i)).collect(),
            },
        ).await?;

        Ok(())
    }

    fn benchmark_workflow_integration(&mut self, c: &mut Criterion) {
        if self.mock_server.is_none() || self.test_repos.is_empty() {
            return;
        }

        let mock_server = self.mock_server.as_ref().unwrap();
        let (_, test_repo) = &self.test_repos[0]; // Use Rust repo for workflow testing

        let mut group = c.benchmark_group("workflow_integration");
        group.measurement_time(Duration::from_secs(15));
        group.sample_size(20);

        // Benchmark: Search → Context → Impact workflow
        group.bench_function("search_context_impact", |b| {
            b.to_async(&self.runtime).iter(|| async {
                let server_url = &mock_server.base_url;
                let repo_path = test_repo.path();

                // Step 1: Search
                let search_output = Command::new("sripgrep")
                    .args(&[
                        "--spi-url", server_url,
                        "--format", "jsonl",
                        "--budget-ms", "2000",
                        "--quiet",
                        "medium_query"
                    ])
                    .current_dir(repo_path)
                    .output()
                    .await
                    .expect("sripgrep failed");

                // Extract reference from search output
                let stdout = String::from_utf8_lossy(&search_output.stdout);
                let mut reference = None;
                
                for line in stdout.lines() {
                    if line.trim().is_empty() {
                        continue;
                    }
                    
                    if let Ok(json) = serde_json::from_str::<serde_json::Value>(line) {
                        if json.get("type") == Some(&serde_json::Value::String("result".to_string())) {
                            if let Some(ref_str) = json.get("ref").and_then(|r| r.as_str()) {
                                reference = Some(ref_str.to_string());
                                break;
                            }
                        }
                    }
                }

                // Step 2: Context (if we found a reference)
                if let Some(ref_str) = reference {
                    let _context_output = Command::new("scontext")
                        .args(&[
                            "--spi-url", server_url,
                            "--format", "jsonl",
                            "--budget-ms", "1500",
                            "--quiet",
                            &ref_str
                        ])
                        .current_dir(repo_path)
                        .output()
                        .await
                        .expect("scontext failed");

                    // Step 3: Impact analysis
                    let _impact_output = Command::new("simpact")
                        .args(&[
                            "--spi-url", server_url,
                            "--format", "jsonl", 
                            "--budget-ms", "1500",
                            "--quiet",
                            &ref_str
                        ])
                        .current_dir(repo_path)
                        .output()
                        .await
                        .expect("simpact failed");
                }
            });
        });

        // Benchmark: Parallel tool execution
        group.bench_function("parallel_tool_execution", |b| {
            b.to_async(&self.runtime).iter(|| async {
                let server_url = &mock_server.base_url;
                let repo_path = test_repo.path();

                // Execute multiple tools in parallel
                let search_handle = tokio::spawn({
                    let server_url = server_url.clone();
                    let repo_path = repo_path.to_path_buf();
                    async move {
                        Command::new("sripgrep")
                            .args(&[
                                "--spi-url", &server_url,
                                "--format", "jsonl",
                                "--budget-ms", "1000",
                                "--quiet",
                                "fast_query"
                            ])
                            .current_dir(repo_path)
                            .output()
                            .await
                    }
                });

                let context_handle = tokio::spawn({
                    let server_url = server_url.clone();
                    let repo_path = repo_path.to_path_buf();
                    async move {
                        Command::new("scontext")
                            .args(&[
                                "--spi-url", &server_url,
                                "--format", "jsonl",
                                "--budget-ms", "1000",
                                "--quiet",
                                "rust:main:src/main.rs:10:1"
                            ])
                            .current_dir(repo_path)
                            .output()
                            .await
                    }
                });

                let graph_handle = tokio::spawn({
                    let server_url = server_url.clone();
                    let repo_path = repo_path.to_path_buf();
                    async move {
                        Command::new("sgraph")
                            .args(&[
                                "--spi-url", &server_url,
                                "--format", "jsonl",
                                "--budget-ms", "1000",
                                "--quiet",
                                "main.rs"
                            ])
                            .current_dir(repo_path)
                            .output()
                            .await
                    }
                });

                // Wait for all to complete
                let (_search, _context, _graph) = tokio::join!(
                    search_handle,
                    context_handle,
                    graph_handle
                );
            });
        });

        group.finish();
    }

    fn benchmark_cross_language_performance(&mut self, c: &mut Criterion) {
        if self.mock_server.is_none() || self.test_repos.is_empty() {
            return;
        }

        let mock_server = self.mock_server.as_ref().unwrap();

        let mut group = c.benchmark_group("cross_language_performance");
        group.measurement_time(Duration::from_secs(12));
        group.sample_size(30);

        // Test sripgrep performance across different languages
        for (language, test_repo) in &self.test_repos {
            group.bench_with_input(
                BenchmarkId::new("sripgrep", format!("{:?}", language)),
                language,
                |b, _lang| {
                    b.to_async(&self.runtime).iter(|| async {
                        let _output = Command::new("sripgrep")
                            .args(&[
                                "--spi-url", &mock_server.base_url,
                                "--format", "jsonl",
                                "--budget-ms", "2000",
                                "--quiet",
                                "function"
                            ])
                            .current_dir(test_repo.path())
                            .output()
                            .await
                            .expect("sripgrep failed");
                    });
                }
            );
        }

        group.finish();
    }

    fn benchmark_concurrent_users(&mut self, c: &mut Criterion) {
        if self.mock_server.is_none() || self.test_repos.is_empty() {
            return;
        }

        let mock_server = self.mock_server.as_ref().unwrap();
        let (_, test_repo) = &self.test_repos[0];

        let mut group = c.benchmark_group("concurrent_users");
        group.measurement_time(Duration::from_secs(20));
        group.sample_size(10);

        // Test different concurrency levels
        for &concurrent_users in &[1, 5, 10, 20, 50] {
            group.throughput(Throughput::Elements(concurrent_users));
            
            group.bench_with_input(
                BenchmarkId::new("concurrent_sripgrep", concurrent_users),
                &concurrent_users,
                |b, &users| {
                    b.to_async(&self.runtime).iter(|| async {
                        let server_url = &mock_server.base_url;
                        let repo_path = test_repo.path();

                        // Spawn concurrent user sessions
                        let mut handles = Vec::new();
                        
                        for i in 0..users {
                            let server_url = server_url.clone();
                            let repo_path = repo_path.to_path_buf();
                            
                            let query = match i % 3 {
                                0 => "fast_query",
                                1 => "medium_query", 
                                2 => "slow_query",
                                _ => unreachable!(),
                            };

                            let handle = tokio::spawn(async move {
                                Command::new("sripgrep")
                                    .args(&[
                                        "--spi-url", &server_url,
                                        "--format", "jsonl",
                                        "--budget-ms", "3000",
                                        "--quiet",
                                        query
                                    ])
                                    .current_dir(repo_path)
                                    .output()
                                    .await
                            });

                            handles.push(handle);
                        }

                        // Wait for all users to complete
                        let results = futures::future::join_all(handles).await;
                        
                        // Count successful requests
                        let _successful = results
                            .into_iter()
                            .filter_map(|r| r.ok())
                            .filter(|output| output.as_ref().map(|o| o.status.success()).unwrap_or(false))
                            .count();
                    });
                }
            );
        }

        group.finish();
    }

    fn benchmark_end_to_end_scenarios(&mut self, c: &mut Criterion) {
        if self.mock_server.is_none() || self.test_repos.is_empty() {
            return;
        }

        let mock_server = self.mock_server.as_ref().unwrap();
        let (_, test_repo) = &self.test_repos[0];

        let mut group = c.benchmark_group("end_to_end_scenarios");
        group.measurement_time(Duration::from_secs(25));
        group.sample_size(15);

        // Scenario: Developer workflow - search, analyze, refactor
        group.bench_function("developer_workflow", |b| {
            b.to_async(&self.runtime).iter(|| async {
                let server_url = &mock_server.base_url;
                let repo_path = test_repo.path();

                // 1. Search for functions to refactor
                let search_output = Command::new("sripgrep")
                    .args(&[
                        "--spi-url", server_url,
                        "--format", "jsonl",
                        "--budget-ms", "2000",
                        "--quiet",
                        "medium_query"
                    ])
                    .current_dir(repo_path)
                    .output()
                    .await
                    .expect("Search failed");

                if search_output.status.success() {
                    // 2. Analyze code structure
                    let _graph_output = Command::new("sgraph")
                        .args(&[
                            "--spi-url", server_url,
                            "--format", "jsonl",
                            "--budget-ms", "2000",
                            "--quiet",
                            "main.rs"
                        ])
                        .current_dir(repo_path)
                        .output()
                        .await
                        .expect("Graph analysis failed");

                    // 3. Check impact of changes
                    let _impact_output = Command::new("simpact")
                        .args(&[
                            "--spi-url", server_url,
                            "--format", "jsonl",
                            "--budget-ms", "2000",
                            "--quiet",
                            "main.rs"
                        ])
                        .current_dir(repo_path)
                        .output()
                        .await
                        .expect("Impact analysis failed");
                }
            });
        });

        // Scenario: Code review workflow - analyze, document, qa
        group.bench_function("code_review_workflow", |b| {
            b.to_async(&self.runtime).iter(|| async {
                let server_url = &mock_server.base_url;
                let repo_path = test_repo.path();

                // 1. Generate documentation
                let _doc_output = Command::new("sdoc")
                    .args(&[
                        "--spi-url", server_url,
                        "--format", "jsonl",
                        "--budget-ms", "2000",
                        "--quiet",
                        "main.rs"
                    ])
                    .current_dir(repo_path)
                    .output()
                    .await
                    .expect("Documentation generation failed");

                // 2. Run QA checks
                let _qa_output = Command::new("sqa")
                    .args(&[
                        "--spi-url", server_url,
                        "--format", "jsonl",
                        "--budget-ms", "2000",
                        "--quiet",
                        "What does the main function do?"
                    ])
                    .current_dir(repo_path)
                    .output()
                    .await
                    .expect("QA failed");

                // 3. Health check
                let _health_output = Command::new("shealth")
                    .args(&[
                        "--spi-url", server_url,
                        "--format", "jsonl",
                        "--budget-ms", "1000",
                        "--quiet",
                        "main.rs"
                    ])
                    .current_dir(repo_path)
                    .output()
                    .await
                    .expect("Health check failed");
            });
        });

        group.finish();
    }

    fn benchmark_sla_compliance(&mut self, c: &mut Criterion) {
        if self.mock_server.is_none() || self.test_repos.is_empty() {
            return;
        }

        let mock_server = self.mock_server.as_ref().unwrap();
        let budget_tester = BudgetTester::new();

        let mut group = c.benchmark_group("sla_compliance");
        group.measurement_time(Duration::from_secs(30));
        group.sample_size(50);

        // Test that all operations complete within SLA bounds
        let tools = &["sripgrep", "scontext", "simpact"];
        let queries = &["fast_query", "medium_query"];

        for &tool in tools {
            for &query in queries {
                let test_name = format!("{}_{}", tool, query);
                let (_, test_repo) = &self.test_repos[0];

                group.bench_with_input(
                    BenchmarkId::new("sla_compliance", &test_name),
                    &test_name,
                    |b, _name| {
                        b.to_async(&self.runtime).iter(|| async {
                            let start_time = std::time::Instant::now();

                            let output = Command::new(tool)
                                .args(&[
                                    "--spi-url", &mock_server.base_url,
                                    "--format", "jsonl",
                                    "--budget-ms", "750", // SLA requirement
                                    "--quiet",
                                    query
                                ])
                                .current_dir(test_repo.path())
                                .output()
                                .await
                                .expect("Tool execution failed");

                            let duration = start_time.elapsed();
                            let output_size = output.stdout.len();

                            // Validate SLA compliance
                            let _is_compliant = budget_tester
                                .validate_execution(duration, output_size)
                                .is_ok();

                            duration
                        });
                    }
                );
            }
        }

        group.finish();
    }
}

/// Run all integration benchmarks
fn run_integration_benchmarks(c: &mut Criterion) {
    let mut benchmarks = IntegrationBenchmarks::new();
    
    if let Err(e) = benchmarks.runtime.block_on(benchmarks.setup()) {
        eprintln!("Failed to set up integration benchmarks: {}", e);
        return;
    }

    println!("Running workflow integration benchmarks...");
    benchmarks.benchmark_workflow_integration(c);
    
    println!("Running cross-language performance benchmarks...");
    benchmarks.benchmark_cross_language_performance(c);
    
    println!("Running concurrent users benchmarks...");
    benchmarks.benchmark_concurrent_users(c);
    
    println!("Running end-to-end scenario benchmarks...");
    benchmarks.benchmark_end_to_end_scenarios(c);
    
    println!("Running SLA compliance benchmarks...");
    benchmarks.benchmark_sla_compliance(c);
}

criterion_group!(
    name = integration_benches;
    config = Criterion::default()
        .measurement_time(Duration::from_secs(15))
        .sample_size(25)
        .warm_up_time(Duration::from_secs(5));
    targets = run_integration_benchmarks
);

criterion_main!(integration_benches);