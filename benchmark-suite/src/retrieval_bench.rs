//! Retrieval benchmark implementation
//! 
//! Implements REQ-bench-retrieval: ≥1k tasks across 5 langs, gold spans from symbol defs/PR hunks
//! Metrics: Recall@K, MRR, nDCG, latency

use anyhow::{Result, Context};
use serde::{Serialize, Deserialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Instant, Duration};
use tracing::{debug, info, warn};
use crate::baselines::{BaselineRunner, RetrievalTask, BaselineResult};

/// Configuration for retrieval benchmarks
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalBenchConfig {
    /// Languages to benchmark
    pub target_languages: Vec<String>,
    
    /// Minimum tasks per language
    pub min_tasks_per_language: usize,
    
    /// K values for Recall@K evaluation
    pub recall_k_values: Vec<usize>,
    
    /// Budget in milliseconds per query
    pub budget_ms: u64,
    
    /// Lens SPI service URL
    pub spi_url: String,
    
    /// Ground truth data directory
    pub ground_truth_dir: PathBuf,
    
    /// Output directory for results
    pub output_dir: PathBuf,
}

/// A single retrieval benchmark task
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalBenchTask {
    /// Unique task identifier
    pub id: String,
    
    /// Programming language
    pub language: String,
    
    /// Repository context
    pub repo: RepoContext,
    
    /// Query to search for
    pub query: QuerySpec,
    
    /// Ground truth relevant spans
    pub gold_spans: Vec<GoldSpan>,
    
    /// Target search scope
    pub search_scope: SearchScope,
    
    /// Expected difficulty level
    pub difficulty: DifficultyLevel,
    
    /// Task metadata
    pub metadata: TaskMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepoContext {
    pub repo_url: String,
    pub commit_sha: String,
    pub repo_size_kb: u64,
    pub file_count: usize,
    pub language_breakdown: HashMap<String, usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuerySpec {
    /// Natural language query
    pub natural_query: String,
    
    /// Symbol name being searched for
    pub symbol_name: Option<String>,
    
    /// Symbol type (function, class, variable, etc.)
    pub symbol_type: Option<String>,
    
    /// Code snippet for similarity search
    pub code_snippet: Option<String>,
    
    /// Query intent (definition, usage, similar)
    pub intent: QueryIntent,
    
    /// Query complexity level
    pub complexity: QueryComplexity,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum QueryIntent {
    FindDefinition,
    FindUsages,
    FindSimilar,
    FindRelated,
    FindTests,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum QueryComplexity {
    Simple,      // Exact symbol match
    Moderate,    // Fuzzy or semantic similarity
    Complex,     // Cross-reference or contextual
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoldSpan {
    /// File path relative to repo root
    pub file_path: String,
    
    /// Line range (1-indexed, inclusive)
    pub line_start: u32,
    pub line_end: u32,
    
    /// Column range (1-indexed, inclusive) 
    pub col_start: Option<u32>,
    pub col_end: Option<u32>,
    
    /// Relevance score (0.0 - 1.0)
    pub relevance: f64,
    
    /// Lens URI for this span
    pub lens_uri: String,
    
    /// Source hash for verification
    pub source_hash: String,
    
    /// Span type
    pub span_type: SpanType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SpanType {
    Definition,
    Usage,
    Test,
    Documentation,
    Related,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchScope {
    /// Include patterns
    pub include_patterns: Vec<String>,
    
    /// Exclude patterns  
    pub exclude_patterns: Vec<String>,
    
    /// Maximum files to search
    pub max_files: Option<usize>,
    
    /// Maximum lines to search
    pub max_lines: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DifficultyLevel {
    Easy,       // Common symbols, exact matches
    Medium,     // Less common, may need fuzzy matching
    Hard,       // Rare symbols, complex context
    Expert,     // Cross-language, complex semantics
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskMetadata {
    pub created_from: String,     // PR, commit, or manual
    pub source_commit: String,
    pub extraction_method: String,
    pub quality_score: f64,
    pub tags: Vec<String>,
}

/// Result of running retrieval benchmarks
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalBenchResult {
    /// Task that was executed
    pub task: RetrievalBenchTask,
    
    /// Results from lens tools
    pub lens_results: LensRetrievalResult,
    
    /// Results from baseline tools
    pub baseline_results: HashMap<String, BaselineResult>,
    
    /// Computed metrics
    pub metrics: RetrievalMetrics,
    
    /// Execution timing
    pub timing: BenchmarkTiming,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LensRetrievalResult {
    pub tool: String,
    pub success: bool,
    pub spans_found: Vec<ReturnedSpan>,
    pub execution_time_ms: u64,
    pub memory_usage_mb: Option<u64>,
    pub error: Option<String>,
    pub spi_requests: u32,
    pub tokens_consumed: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReturnedSpan {
    pub file_path: String,
    pub line_start: u32,
    pub line_end: u32,
    pub col_start: Option<u32>,
    pub col_end: Option<u32>,
    pub confidence: f64,
    pub snippet: String,
    pub lens_uri: Option<String>,
    pub rank: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalMetrics {
    /// Recall at various K values
    pub recall_at_k: HashMap<usize, f64>,
    
    /// Mean Reciprocal Rank
    pub mrr: f64,
    
    /// Normalized Discounted Cumulative Gain
    pub ndcg: f64,
    
    /// Precision at various K values
    pub precision_at_k: HashMap<usize, f64>,
    
    /// F1 score
    pub f1_score: f64,
    
    /// Average precision
    pub average_precision: f64,
    
    /// Total relevant items found
    pub relevant_found: usize,
    
    /// Total relevant items available
    pub relevant_total: usize,
    
    /// Latency percentiles
    pub latency_p50_ms: f64,
    pub latency_p95_ms: f64,
    pub latency_p99_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkTiming {
    pub total_time_ms: u64,
    pub lens_time_ms: u64,
    pub baseline_time_ms: u64,
    pub evaluation_time_ms: u64,
}

/// Main retrieval benchmark runner
pub struct RetrievalBenchRunner {
    config: RetrievalBenchConfig,
    baseline_runner: BaselineRunner,
}

impl RetrievalBenchRunner {
    pub fn new(config: RetrievalBenchConfig, baseline_runner: BaselineRunner) -> Self {
        Self {
            config,
            baseline_runner,
        }
    }
    
    /// Load retrieval benchmark tasks from data directory
    pub async fn load_tasks(&self, split: &str) -> Result<Vec<RetrievalBenchTask>> {
        info!("Loading retrieval tasks for split: {}", split);
        
        let mut tasks = Vec::new();
        let tasks_dir = self.config.ground_truth_dir.join("retrieval").join(split);
        
        if !tasks_dir.exists() {
            warn!("Tasks directory does not exist: {:?}", tasks_dir);
            return Ok(tasks);
        }
        
        // Load tasks from JSONL files organized by language
        for lang in &self.config.target_languages {
            let lang_file = tasks_dir.join(format!("{}.jsonl", lang));
            if lang_file.exists() {
                let content = tokio::fs::read_to_string(&lang_file).await?;
                let mut lang_tasks = 0;
                
                for line in content.lines() {
                    if line.trim().is_empty() {
                        continue;
                    }
                    
                    match serde_json::from_str::<RetrievalBenchTask>(line) {
                        Ok(task) => {
                            tasks.push(task);
                            lang_tasks += 1;
                        }
                        Err(e) => {
                            warn!("Failed to parse task from line: {}", e);
                        }
                    }
                }
                
                info!("Loaded {} {} tasks", lang_tasks, lang);
                
                if lang_tasks < self.config.min_tasks_per_language {
                    warn!("Only {} tasks for {}, minimum is {}", 
                          lang_tasks, lang, self.config.min_tasks_per_language);
                }
            } else {
                warn!("No tasks file found for language: {}", lang);
            }
        }
        
        info!("Total retrieval tasks loaded: {}", tasks.len());
        Ok(tasks)
    }
    
    /// Run a single retrieval benchmark task
    pub async fn run_task(&self, task: &RetrievalBenchTask) -> Result<RetrievalBenchResult> {
        let start_time = Instant::now();
        debug!("Running retrieval task: {}", task.id);
        
        // Execute lens tool
        let lens_start = Instant::now();
        let lens_result = self.run_sripgrep(task).await?;
        let lens_time = lens_start.elapsed().as_millis() as u64;
        
        // Execute baseline tools
        let baseline_start = Instant::now();
        let baseline_results = self.run_baselines(task).await?;
        let baseline_time = baseline_start.elapsed().as_millis() as u64;
        
        // Compute evaluation metrics
        let eval_start = Instant::now();
        let metrics = self.compute_metrics(task, &lens_result, &baseline_results).await?;
        let eval_time = eval_start.elapsed().as_millis() as u64;
        
        let total_time = start_time.elapsed().as_millis() as u64;
        
        Ok(RetrievalBenchResult {
            task: task.clone(),
            lens_results: lens_result,
            baseline_results,
            metrics,
            timing: BenchmarkTiming {
                total_time_ms: total_time,
                lens_time_ms: lens_time,
                baseline_time_ms: baseline_time,
                evaluation_time_ms: eval_time,
            },
        })
    }
    
    /// Execute sripgrep for retrieval task
    async fn run_sripgrep(&self, task: &RetrievalBenchTask) -> Result<LensRetrievalResult> {
        debug!("Running sripgrep for task: {}", task.id);
        
        let start = Instant::now();
        
        // Build sripgrep command based on query
        let query_args = self.build_sripgrep_query(&task.query)?;
        let scope_args = self.build_search_scope(&task.search_scope)?;
        
        // Execute sripgrep via lens-cli-sdk
        let client = lens_cli_sdk::client::LensClient::new(
            self.config.spi_url.clone(),
            self.config.budget_ms,
        )?;
        
        let search_request = lens_cli_sdk::types::SearchRequest {
            query: task.query.natural_query.clone(),
            symbol_name: task.query.symbol_name.clone(),
            symbol_type: task.query.symbol_type.clone(),
            code_snippet: task.query.code_snippet.clone(),
            scope: scope_args,
            max_results: 50, // Configurable
            mode: "hybrid".to_string(), // AST + semantic + fuzzy
        };
        
        let mut spans_found = Vec::new();
        let mut spi_requests = 0;
        let mut tokens_consumed = None;
        let mut error = None;
        
        match client.search(&search_request).await {
            Ok(response) => {
                spi_requests = 1;
                tokens_consumed = response.tokens_consumed;
                
                for (rank, span) in response.spans.iter().enumerate() {
                    spans_found.push(ReturnedSpan {
                        file_path: span.file_path.clone(),
                        line_start: span.line_start,
                        line_end: span.line_end,
                        col_start: span.col_start,
                        col_end: span.col_end,
                        confidence: span.confidence,
                        snippet: span.snippet.clone(),
                        lens_uri: span.lens_uri.clone(),
                        rank,
                    });
                }
            }
            Err(e) => {
                error = Some(format!("sripgrep failed: {}", e));
            }
        }
        
        let execution_time = start.elapsed().as_millis() as u64;
        
        Ok(LensRetrievalResult {
            tool: "sripgrep".to_string(),
            success: error.is_none(),
            spans_found,
            execution_time_ms: execution_time,
            memory_usage_mb: None, // Would need external monitoring
            error,
            spi_requests,
            tokens_consumed,
        })
    }
    
    /// Build sripgrep query arguments from query spec
    fn build_sripgrep_query(&self, query: &QuerySpec) -> Result<Vec<String>> {
        let mut args = Vec::new();
        
        // Add natural query
        args.push(query.natural_query.clone());
        
        // Add symbol-specific arguments
        if let Some(symbol) = &query.symbol_name {
            args.push(format!("--symbol={}", symbol));
        }
        
        if let Some(symbol_type) = &query.symbol_type {
            args.push(format!("--type={}", symbol_type));
        }
        
        // Add intent-specific flags
        match query.intent {
            QueryIntent::FindDefinition => args.push("--definitions".to_string()),
            QueryIntent::FindUsages => args.push("--usages".to_string()),
            QueryIntent::FindSimilar => args.push("--similar".to_string()),
            QueryIntent::FindRelated => args.push("--related".to_string()),
            QueryIntent::FindTests => args.push("--tests".to_string()),
        }
        
        // Add complexity-based parameters
        match query.complexity {
            QueryComplexity::Simple => args.push("--exact".to_string()),
            QueryComplexity::Moderate => args.push("--fuzzy".to_string()),
            QueryComplexity::Complex => args.push("--semantic".to_string()),
        }
        
        Ok(args)
    }
    
    /// Build search scope arguments
    fn build_search_scope(&self, scope: &SearchScope) -> Result<Vec<String>> {
        let mut args = Vec::new();
        
        for pattern in &scope.include_patterns {
            args.push(format!("--include={}", pattern));
        }
        
        for pattern in &scope.exclude_patterns {
            args.push(format!("--exclude={}", pattern));
        }
        
        if let Some(max_files) = scope.max_files {
            args.push(format!("--max-files={}", max_files));
        }
        
        if let Some(max_lines) = scope.max_lines {
            args.push(format!("--max-lines={}", max_lines));
        }
        
        Ok(args)
    }
    
    /// Run baseline tools for comparison
    async fn run_baselines(&self, task: &RetrievalBenchTask) -> Result<HashMap<String, BaselineResult>> {
        let mut results = HashMap::new();
        
        // Convert to baseline task format
        let baseline_task = RetrievalTask {
            id: task.id.clone(),
            query: task.query.natural_query.clone(),
            target_paths: self.build_target_paths(task)?,
            expected_matches: None,
        };
        
        // Run ripgrep baseline
        if let Ok(result) = self.baseline_runner.run_ripgrep(&baseline_task).await {
            results.insert("ripgrep".to_string(), result);
        }
        
        // Run trivial string matching baseline
        if let Ok(result) = self.baseline_runner.run_trivial_baseline(&baseline_task).await {
            results.insert("trivial-string-match".to_string(), result);
        }
        
        Ok(results)
    }
    
    /// Build target file paths from task context
    fn build_target_paths(&self, task: &RetrievalBenchTask) -> Result<Vec<PathBuf>> {
        let mut paths = Vec::new();
        
        // This would typically be derived from the repository context
        // For now, simulate based on the gold spans
        for gold_span in &task.gold_spans {
            let path = PathBuf::from(&gold_span.file_path);
            if !paths.contains(&path) {
                paths.push(path);
            }
        }
        
        if paths.is_empty() {
            // Fallback to searching common source directories
            paths.push(PathBuf::from("src"));
            paths.push(PathBuf::from("lib"));
        }
        
        Ok(paths)
    }
    
    /// Compute evaluation metrics
    async fn compute_metrics(
        &self,
        task: &RetrievalBenchTask,
        lens_result: &LensRetrievalResult,
        _baseline_results: &HashMap<String, BaselineResult>,
    ) -> Result<RetrievalMetrics> {
        
        let gold_spans = &task.gold_spans;
        let returned_spans = &lens_result.spans_found;
        
        // Build relevance judgments
        let mut relevant_items = HashSet::new();
        for span in gold_spans {
            relevant_items.insert(format!("{}:{}:{}", span.file_path, span.line_start, span.line_end));
        }
        
        let mut retrieved_items = Vec::new();
        for span in returned_spans {
            retrieved_items.push(format!("{}:{}:{}", span.file_path, span.line_start, span.line_end));
        }
        
        // Compute Recall@K for various K values
        let mut recall_at_k = HashMap::new();
        let mut precision_at_k = HashMap::new();
        
        for &k in &self.config.recall_k_values {
            let top_k = retrieved_items.iter().take(k);
            let relevant_in_top_k: HashSet<_> = top_k.filter(|item| relevant_items.contains(*item)).collect();
            
            let recall = relevant_in_top_k.len() as f64 / relevant_items.len().max(1) as f64;
            let precision = relevant_in_top_k.len() as f64 / k.min(retrieved_items.len()).max(1) as f64;
            
            recall_at_k.insert(k, recall);
            precision_at_k.insert(k, precision);
        }
        
        // Compute MRR (Mean Reciprocal Rank)
        let mut mrr = 0.0;
        for (rank, item) in retrieved_items.iter().enumerate() {
            if relevant_items.contains(item) {
                mrr = 1.0 / (rank + 1) as f64;
                break;
            }
        }
        
        // Compute nDCG (Normalized Discounted Cumulative Gain)
        let mut dcg = 0.0;
        for (rank, item) in retrieved_items.iter().enumerate() {
            if relevant_items.contains(item) {
                let relevance = gold_spans.iter()
                    .find(|span| format!("{}:{}:{}", span.file_path, span.line_start, span.line_end) == *item)
                    .map(|span| span.relevance)
                    .unwrap_or(1.0);
                    
                dcg += relevance / (rank + 2) as f64;
            }
        }
        
        // Ideal DCG (all relevant items ranked at top)
        let mut ideal_dcg = 0.0;
        let mut sorted_relevances: Vec<_> = gold_spans.iter().map(|span| span.relevance).collect();
        sorted_relevances.sort_by(|a, b| b.partial_cmp(a).unwrap());
        for (rank, relevance) in sorted_relevances.iter().enumerate() {
            ideal_dcg += relevance / (rank + 2) as f64;
        }
        
        let ndcg = if ideal_dcg > 0.0 { dcg / ideal_dcg } else { 0.0 };
        
        // Overall precision and recall
        let relevant_found = retrieved_items.iter()
            .filter(|item| relevant_items.contains(*item))
            .count();
        let precision = relevant_found as f64 / retrieved_items.len().max(1) as f64;
        let recall = relevant_found as f64 / relevant_items.len().max(1) as f64;
        let f1_score = if precision + recall > 0.0 {
            2.0 * precision * recall / (precision + recall)
        } else {
            0.0
        };
        
        // Average precision (area under precision-recall curve)
        let mut average_precision = 0.0;
        let mut relevant_count = 0;
        for (rank, item) in retrieved_items.iter().enumerate() {
            if relevant_items.contains(item) {
                relevant_count += 1;
                let precision_at_rank = relevant_count as f64 / (rank + 1) as f64;
                average_precision += precision_at_rank;
            }
        }
        if relevant_items.len() > 0 {
            average_precision /= relevant_items.len() as f64;
        }
        
        // Latency metrics (simplified - would need multiple runs)
        let latency = lens_result.execution_time_ms as f64;
        
        Ok(RetrievalMetrics {
            recall_at_k,
            mrr,
            ndcg,
            precision_at_k,
            f1_score,
            average_precision,
            relevant_found,
            relevant_total: relevant_items.len(),
            latency_p50_ms: latency,
            latency_p95_ms: latency,
            latency_p99_ms: latency,
        })
    }
    
    /// Generate summary statistics across all tasks
    pub fn generate_summary(results: &[RetrievalBenchResult]) -> RetrievalSummary {
        let mut recall_sums: HashMap<usize, f64> = HashMap::new();
        let mut precision_sums: HashMap<usize, f64> = HashMap::new();
        let mut mrr_sum = 0.0;
        let mut ndcg_sum = 0.0;
        let mut f1_sum = 0.0;
        let mut latency_samples = Vec::new();
        
        let mut by_language: HashMap<String, Vec<f64>> = HashMap::new();
        let mut by_difficulty: HashMap<String, Vec<f64>> = HashMap::new();
        
        for result in results {
            // Aggregate metrics
            for (&k, &recall) in &result.metrics.recall_at_k {
                *recall_sums.entry(k).or_insert(0.0) += recall;
            }
            for (&k, &precision) in &result.metrics.precision_at_k {
                *precision_sums.entry(k).or_insert(0.0) += precision;
            }
            
            mrr_sum += result.metrics.mrr;
            ndcg_sum += result.metrics.ndcg;
            f1_sum += result.metrics.f1_score;
            latency_samples.push(result.metrics.latency_p50_ms);
            
            // Track by language
            by_language.entry(result.task.language.clone())
                .or_insert_with(Vec::new)
                .push(result.metrics.f1_score);
                
            // Track by difficulty
            let difficulty = format!("{:?}", result.task.difficulty);
            by_difficulty.entry(difficulty)
                .or_insert_with(Vec::new)
                .push(result.metrics.f1_score);
        }
        
        let count = results.len() as f64;
        
        // Average metrics
        let avg_recall_at_k: HashMap<usize, f64> = recall_sums.into_iter()
            .map(|(k, sum)| (k, sum / count))
            .collect();
        let avg_precision_at_k: HashMap<usize, f64> = precision_sums.into_iter()
            .map(|(k, sum)| (k, sum / count))
            .collect();
            
        latency_samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let latency_p50 = percentile(&latency_samples, 0.5);
        let latency_p95 = percentile(&latency_samples, 0.95);
        let latency_p99 = percentile(&latency_samples, 0.99);
        
        RetrievalSummary {
            total_tasks: results.len(),
            avg_recall_at_k,
            avg_precision_at_k,
            avg_mrr: mrr_sum / count,
            avg_ndcg: ndcg_sum / count,
            avg_f1: f1_sum / count,
            latency_p50_ms: latency_p50,
            latency_p95_ms: latency_p95,
            latency_p99_ms: latency_p99,
            by_language: by_language.into_iter()
                .map(|(lang, scores)| (lang, scores.iter().sum::<f64>() / scores.len() as f64))
                .collect(),
            by_difficulty: by_difficulty.into_iter()
                .map(|(diff, scores)| (diff, scores.iter().sum::<f64>() / scores.len() as f64))
                .collect(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalSummary {
    pub total_tasks: usize,
    pub avg_recall_at_k: HashMap<usize, f64>,
    pub avg_precision_at_k: HashMap<usize, f64>,
    pub avg_mrr: f64,
    pub avg_ndcg: f64,
    pub avg_f1: f64,
    pub latency_p50_ms: f64,
    pub latency_p95_ms: f64,
    pub latency_p99_ms: f64,
    pub by_language: HashMap<String, f64>,
    pub by_difficulty: HashMap<String, f64>,
}

// Helper function to calculate percentiles
fn percentile(sorted_values: &[f64], p: f64) -> f64 {
    if sorted_values.is_empty() {
        return 0.0;
    }
    
    let index = ((sorted_values.len() - 1) as f64 * p) as usize;
    sorted_values[index]
}

// Mock lens-cli-sdk for compilation (would be actual dependency)
mod lens_cli_sdk {
    pub mod client {
        use anyhow::Result;
        use serde::{Serialize, Deserialize};
        
        pub struct LensClient {
            _url: String,
            _budget: u64,
        }
        
        impl LensClient {
            pub fn new(url: String, budget: u64) -> Result<Self> {
                Ok(Self { _url: url, _budget: budget })
            }
            
            pub async fn search(&self, _request: &super::types::SearchRequest) -> Result<super::types::SearchResponse> {
                // Mock implementation
                Ok(super::types::SearchResponse {
                    spans: vec![],
                    tokens_consumed: Some(100),
                })
            }
        }
    }
    
    pub mod types {
        use serde::{Serialize, Deserialize};
        
        #[derive(Debug, Serialize, Deserialize)]
        pub struct SearchRequest {
            pub query: String,
            pub symbol_name: Option<String>,
            pub symbol_type: Option<String>,
            pub code_snippet: Option<String>,
            pub scope: Vec<String>,
            pub max_results: usize,
            pub mode: String,
        }
        
        #[derive(Debug, Serialize, Deserialize)]
        pub struct SearchResponse {
            pub spans: Vec<SearchSpan>,
            pub tokens_consumed: Option<u64>,
        }
        
        #[derive(Debug, Serialize, Deserialize)]
        pub struct SearchSpan {
            pub file_path: String,
            pub line_start: u32,
            pub line_end: u32,
            pub col_start: Option<u32>,
            pub col_end: Option<u32>,
            pub confidence: f64,
            pub snippet: String,
            pub lens_uri: Option<String>,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::baselines::BaselineConfig;
    
    #[tokio::test]
    async fn test_retrieval_metrics_computation() {
        let config = RetrievalBenchConfig {
            target_languages: vec!["rust".to_string()],
            min_tasks_per_language: 1,
            recall_k_values: vec![1, 5, 10],
            budget_ms: 1000,
            spi_url: "http://localhost:7700".to_string(),
            ground_truth_dir: PathBuf::from("test_data"),
            output_dir: PathBuf::from("test_output"),
        };
        
        let baseline_runner = BaselineRunner::new(BaselineConfig::default());
        let runner = RetrievalBenchRunner::new(config, baseline_runner);
        
        // Mock task with gold spans
        let task = RetrievalBenchTask {
            id: "test-1".to_string(),
            language: "rust".to_string(),
            repo: RepoContext {
                repo_url: "test".to_string(),
                commit_sha: "abc123".to_string(),
                repo_size_kb: 1000,
                file_count: 10,
                language_breakdown: HashMap::new(),
            },
            query: QuerySpec {
                natural_query: "find main function".to_string(),
                symbol_name: Some("main".to_string()),
                symbol_type: Some("function".to_string()),
                code_snippet: None,
                intent: QueryIntent::FindDefinition,
                complexity: QueryComplexity::Simple,
            },
            gold_spans: vec![
                GoldSpan {
                    file_path: "src/main.rs".to_string(),
                    line_start: 10,
                    line_end: 15,
                    col_start: Some(1),
                    col_end: Some(10),
                    relevance: 1.0,
                    lens_uri: "lens://repo/src/main.rs#10:15".to_string(),
                    source_hash: "abc123".to_string(),
                    span_type: SpanType::Definition,
                }
            ],
            search_scope: SearchScope {
                include_patterns: vec!["*.rs".to_string()],
                exclude_patterns: vec![],
                max_files: Some(100),
                max_lines: Some(10000),
            },
            difficulty: DifficultyLevel::Easy,
            metadata: TaskMetadata {
                created_from: "test".to_string(),
                source_commit: "abc123".to_string(),
                extraction_method: "manual".to_string(),
                quality_score: 1.0,
                tags: vec!["test".to_string()],
            },
        };
        
        // Mock lens result
        let lens_result = LensRetrievalResult {
            tool: "sripgrep".to_string(),
            success: true,
            spans_found: vec![
                ReturnedSpan {
                    file_path: "src/main.rs".to_string(),
                    line_start: 10,
                    line_end: 15,
                    col_start: Some(1),
                    col_end: Some(10),
                    confidence: 0.95,
                    snippet: "fn main() {".to_string(),
                    lens_uri: Some("lens://repo/src/main.rs#10:15".to_string()),
                    rank: 0,
                }
            ],
            execution_time_ms: 50,
            memory_usage_mb: Some(10),
            error: None,
            spi_requests: 1,
            tokens_consumed: Some(100),
        };
        
        let metrics = runner.compute_metrics(&task, &lens_result, &HashMap::new()).await.unwrap();
        
        // Should have perfect recall and precision since we found the exact match
        assert_eq!(metrics.recall_at_k[&1], 1.0);
        assert_eq!(metrics.precision_at_k[&1], 1.0);
        assert_eq!(metrics.mrr, 1.0);  // First result was relevant
        assert_eq!(metrics.f1_score, 1.0);
    }
}