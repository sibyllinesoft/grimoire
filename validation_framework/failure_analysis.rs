//! # Failure Analysis System for Algorithm Evaluation and Performance Tuning
//!
//! This module provides a comprehensive system for collecting, analyzing, and annotating
//! cases where Grimoire tools underperform compared to baseline tools. It's designed
//! to support both core team optimization and upstream research in semantic search,
//! AST analysis, and code understanding algorithms.
//!
//! ## Key Features
//!
//! - **Comprehensive Failure Case Collection**: Automatic detection of performance gaps
//! - **Rich Annotation Schema**: Detailed metadata for research and optimization
//! - **Researcher-Friendly Formats**: Machine-readable datasets for ML/analysis tools
//! - **Automated Analysis Tools**: Pattern detection and root cause identification
//! - **CI/CD Integration**: Continuous failure monitoring and alerting

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tracing::{info, warn, debug, error};
use tokio::fs;
use uuid::Uuid;

use crate::{ValidationReport, DatasetValidationResult, TestCaseResult, BaselineComparison};
use crate::baselines::{BaselineTool, BaselineManager};
use crate::statistics::StatisticalAnalyzer;

/// Comprehensive failure analysis system
pub struct FailureAnalysisSystem {
    config: FailureAnalysisConfig,
    failure_store: FailureDataStore,
    annotator: FailureAnnotator,
    pattern_detector: PatternDetector,
    root_cause_analyzer: RootCauseAnalyzer,
    export_manager: DatasetExportManager,
}

/// Configuration for failure analysis system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FailureAnalysisConfig {
    /// Path to store failure case data
    pub failure_store_path: PathBuf,
    /// Path to export researcher datasets
    pub export_path: PathBuf,
    /// Minimum performance gap to classify as failure (ratio)
    pub performance_gap_threshold: f64,
    /// Minimum accuracy difference to classify as failure
    pub accuracy_gap_threshold: f64,
    /// Maximum number of failure cases to store per tool
    pub max_failure_cases_per_tool: usize,
    /// Enable detailed profiling data collection
    pub enable_profiling: bool,
    /// Enable automatic root cause hypothesis generation
    pub enable_auto_hypothesis: bool,
    /// Tools to profile against (baseline comparisons)
    pub baseline_tools: Vec<String>,
    /// Target Grimoire tools for analysis
    pub target_tools: Vec<String>,
}

impl Default for FailureAnalysisConfig {
    fn default() -> Self {
        Self {
            failure_store_path: PathBuf::from("validation_framework/failure_analysis"),
            export_path: PathBuf::from("validation_framework/datasets"),
            performance_gap_threshold: 2.0, // 2x slower than baseline
            accuracy_gap_threshold: 0.15,   // 15% accuracy difference
            max_failure_cases_per_tool: 10000,
            enable_profiling: true,
            enable_auto_hypothesis: true,
            baseline_tools: vec![
                "ripgrep".to_string(),
                "ag".to_string(),
                "tree-sitter".to_string(),
                "grep".to_string(),
            ],
            target_tools: vec![
                "sripgrep".to_string(),
                "scontext".to_string(),
                "spatch".to_string(),
                "simpact".to_string(),
                "sgraph".to_string(),
            ],
        }
    }
}

impl FailureAnalysisSystem {
    /// Create a new failure analysis system
    pub async fn new(config: FailureAnalysisConfig) -> Result<Self> {
        // Ensure directories exist
        fs::create_dir_all(&config.failure_store_path).await?;
        fs::create_dir_all(&config.export_path).await?;

        let failure_store = FailureDataStore::new(&config.failure_store_path).await?;
        let annotator = FailureAnnotator::new(config.clone());
        let pattern_detector = PatternDetector::new();
        let root_cause_analyzer = RootCauseAnalyzer::new(config.enable_auto_hypothesis);
        let export_manager = DatasetExportManager::new(&config.export_path);

        Ok(Self {
            config,
            failure_store,
            annotator,
            pattern_detector,
            root_cause_analyzer,
            export_manager,
        })
    }

    /// Analyze validation report and collect failure cases
    pub async fn analyze_validation_report(&mut self, report: &ValidationReport) -> Result<FailureAnalysisReport> {
        info!("Analyzing validation report for tool: {}", report.tool_name);

        let mut failure_cases = Vec::new();
        let mut analysis_metrics = AnalysisMetrics::default();

        // 1. Analyze dataset performance gaps
        for dataset_result in &report.dataset_results {
            let dataset_failures = self.analyze_dataset_performance_gaps(
                &report.tool_name,
                dataset_result,
                &report.baseline_comparisons,
            ).await?;
            
            failure_cases.extend(dataset_failures);
            analysis_metrics.datasets_analyzed += 1;
        }

        // 2. Analyze baseline comparison failures
        for baseline_comparison in &report.baseline_comparisons {
            let baseline_failures = self.analyze_baseline_comparison_failures(
                &report.tool_name,
                baseline_comparison,
                report,
            ).await?;
            
            failure_cases.extend(baseline_failures);
            analysis_metrics.baseline_comparisons_analyzed += 1;
        }

        // 3. Detect patterns and root causes
        let pattern_analysis = self.pattern_detector.analyze_patterns(&failure_cases).await?;
        let root_cause_hypotheses = self.root_cause_analyzer.generate_hypotheses(&failure_cases).await?;

        // 4. Store failure cases with rich annotations
        for mut failure_case in &mut failure_cases {
            self.annotator.annotate_failure_case(failure_case).await?;
            self.failure_store.store_failure_case(failure_case).await?;
        }

        analysis_metrics.failure_cases_collected = failure_cases.len();
        analysis_metrics.patterns_detected = pattern_analysis.detected_patterns.len();
        analysis_metrics.root_cause_hypotheses = root_cause_hypotheses.len();

        let report = FailureAnalysisReport {
            tool_name: report.tool_name.clone(),
            analysis_timestamp: SystemTime::now(),
            failure_cases,
            pattern_analysis,
            root_cause_hypotheses,
            analysis_metrics,
            recommended_optimizations: self.generate_optimization_recommendations(&pattern_analysis).await?,
        };

        // Export dataset for researchers
        self.export_manager.export_failure_dataset(&report).await?;

        Ok(report)
    }

    /// Analyze performance gaps in dataset results
    async fn analyze_dataset_performance_gaps(
        &self,
        tool_name: &str,
        dataset_result: &DatasetValidationResult,
        baseline_comparisons: &[BaselineComparison],
    ) -> Result<Vec<FailureCase>> {
        let mut failure_cases = Vec::new();

        // Find relevant baseline comparisons
        let relevant_baselines: HashMap<String, &BaselineComparison> = baseline_comparisons
            .iter()
            .map(|bc| (bc.baseline_tool_name.clone(), bc))
            .collect();

        // Analyze individual test cases for failures
        for test_result in &dataset_result.individual_results {
            // Check for performance failures
            let performance_failures = self.detect_performance_failures(
                tool_name,
                &dataset_result.dataset_name,
                test_result,
                &relevant_baselines,
            ).await?;
            
            failure_cases.extend(performance_failures);

            // Check for accuracy failures
            if test_result.quality_score < 0.5 {
                let accuracy_failure = self.create_accuracy_failure_case(
                    tool_name,
                    &dataset_result.dataset_name,
                    test_result,
                    &relevant_baselines,
                ).await?;
                
                failure_cases.push(accuracy_failure);
            }
        }

        Ok(failure_cases)
    }

    /// Detect performance failures compared to baselines
    async fn detect_performance_failures(
        &self,
        tool_name: &str,
        dataset_name: &str,
        test_result: &TestCaseResult,
        baselines: &HashMap<String, &BaselineComparison>,
    ) -> Result<Vec<FailureCase>> {
        let mut failures = Vec::new();

        for (baseline_name, baseline_comparison) in baselines {
            // Estimate baseline performance for this specific test case
            let estimated_baseline_time = self.estimate_baseline_performance(
                baseline_comparison,
                test_result,
            ).await?;

            let performance_ratio = test_result.execution_time.as_millis() as f64 
                / estimated_baseline_time.as_millis() as f64;

            // Check if performance gap exceeds threshold
            if performance_ratio > self.config.performance_gap_threshold {
                let failure_case = FailureCase {
                    id: Uuid::new_v4().to_string(),
                    tool_name: tool_name.to_string(),
                    failure_type: FailureType::PerformanceGap,
                    timestamp: SystemTime::now(),
                    dataset_name: dataset_name.to_string(),
                    test_case_id: test_result.test_case_id.clone(),
                    baseline_tool: Some(baseline_name.clone()),
                    performance_metrics: PerformanceMetrics {
                        grimoire_execution_time: test_result.execution_time,
                        baseline_execution_time: estimated_baseline_time,
                        performance_ratio,
                        memory_usage: test_result.memory_usage,
                        quality_score: test_result.quality_score,
                    },
                    contextual_info: ContextualInformation {
                        query_complexity: self.analyze_query_complexity(&test_result.test_case_id).await?,
                        file_type: self.extract_file_type(&test_result.test_case_id).await?,
                        repository_characteristics: self.analyze_repository_characteristics(dataset_name).await?,
                        ast_complexity: self.calculate_ast_complexity(&test_result.test_case_id).await?,
                    },
                    failure_symptoms: vec![
                        format!("Execution time {}ms vs baseline {}ms", 
                            test_result.execution_time.as_millis(),
                            estimated_baseline_time.as_millis()),
                        format!("Performance ratio: {:.2}x slower than {}", 
                            performance_ratio, baseline_name),
                    ],
                    reproduction_info: ReproductionInformation {
                        command_line: format!("{} {}", tool_name, test_result.test_case_id),
                        working_directory: PathBuf::from("."), // Would be populated from test case
                        environment_variables: HashMap::new(),
                        input_files: vec![], // Would be populated from test case
                        expected_output: None,
                        actual_output: Some(test_result.output_sample.clone()),
                    },
                    annotations: FailureAnnotations::default(), // Will be populated by annotator
                };

                failures.push(failure_case);
            }
        }

        Ok(failures)
    }

    /// Generate optimization recommendations based on pattern analysis
    async fn generate_optimization_recommendations(
        &self,
        pattern_analysis: &PatternAnalysis,
    ) -> Result<Vec<OptimizationRecommendation>> {
        let mut recommendations = Vec::new();

        for pattern in &pattern_analysis.detected_patterns {
            match &pattern.pattern_type {
                FailurePatternType::PerformanceBottleneck => {
                    recommendations.push(OptimizationRecommendation {
                        priority: RecommendationPriority::High,
                        category: OptimizationCategory::Performance,
                        title: "Performance Bottleneck Detected".to_string(),
                        description: format!("Pattern analysis shows {} occurrences of performance bottlenecks", pattern.occurrence_count),
                        suggested_actions: vec![
                            "Profile critical code paths with detailed CPU profiling".to_string(),
                            "Implement caching for frequently accessed operations".to_string(),
                            "Consider algorithmic optimizations for hot paths".to_string(),
                        ],
                        estimated_impact: ImpactEstimate {
                            performance_improvement: Some(pattern.average_severity * 0.5), // 50% of gap
                            accuracy_improvement: None,
                            development_effort: DevelopmentEffort::Medium,
                        },
                        related_failure_cases: pattern.related_failure_ids.clone(),
                    });
                },
                FailurePatternType::AccuracyRegression => {
                    recommendations.push(OptimizationRecommendation {
                        priority: RecommendationPriority::High,
                        category: OptimizationCategory::Accuracy,
                        title: "Accuracy Regression Pattern".to_string(),
                        description: format!("Systematic accuracy issues detected in {} cases", pattern.occurrence_count),
                        suggested_actions: vec![
                            "Review semantic search ranking algorithms".to_string(),
                            "Validate training data quality and coverage".to_string(),
                            "Implement additional accuracy validation checkpoints".to_string(),
                        ],
                        estimated_impact: ImpactEstimate {
                            performance_improvement: None,
                            accuracy_improvement: Some(pattern.average_severity * 0.3), // 30% of gap
                            development_effort: DevelopmentEffort::High,
                        },
                        related_failure_cases: pattern.related_failure_ids.clone(),
                    });
                },
                FailurePatternType::MemoryInefficiency => {
                    recommendations.push(OptimizationRecommendation {
                        priority: RecommendationPriority::Medium,
                        category: OptimizationCategory::ResourceUsage,
                        title: "Memory Usage Optimization".to_string(),
                        description: format!("Memory inefficiencies detected in {} patterns", pattern.occurrence_count),
                        suggested_actions: vec![
                            "Implement memory pooling for frequently allocated objects".to_string(),
                            "Review data structure choices for memory efficiency".to_string(),
                            "Add memory usage monitoring and limits".to_string(),
                        ],
                        estimated_impact: ImpactEstimate {
                            performance_improvement: Some(0.2), // 20% improvement
                            accuracy_improvement: None,
                            development_effort: DevelopmentEffort::Medium,
                        },
                        related_failure_cases: pattern.related_failure_ids.clone(),
                    });
                },
                _ => {
                    // Handle other pattern types
                }
            }
        }

        // Sort by priority and estimated impact
        recommendations.sort_by(|a, b| {
            use std::cmp::Ordering;
            
            match a.priority.cmp(&b.priority) {
                Ordering::Equal => {
                    let a_impact = a.estimated_impact.performance_improvement
                        .or(a.estimated_impact.accuracy_improvement)
                        .unwrap_or(0.0);
                    let b_impact = b.estimated_impact.performance_improvement
                        .or(b.estimated_impact.accuracy_improvement)
                        .unwrap_or(0.0);
                    b_impact.partial_cmp(&a_impact).unwrap_or(Ordering::Equal)
                },
                other => other,
            }
        });

        Ok(recommendations)
    }

    /// Export comprehensive failure dataset for researchers
    pub async fn export_research_dataset(
        &self,
        dataset_name: &str,
        filters: Option<DatasetFilters>,
    ) -> Result<ResearchDatasetExport> {
        self.export_manager.export_research_dataset(
            dataset_name,
            &self.failure_store,
            filters,
        ).await
    }

    // Helper methods for analysis
    async fn estimate_baseline_performance(
        &self,
        baseline_comparison: &BaselineComparison,
        test_result: &TestCaseResult,
    ) -> Result<Duration> {
        // Use baseline performance ratio to estimate individual test case performance
        let estimated_ms = test_result.execution_time.as_millis() as f64 
            / baseline_comparison.performance_ratio_mean;
        Ok(Duration::from_millis(estimated_ms as u64))
    }

    async fn analyze_query_complexity(&self, test_case_id: &str) -> Result<QueryComplexity> {
        // Analyze the query characteristics
        // This would be implemented based on the specific test case format
        Ok(QueryComplexity {
            tokens: 0,
            operators: 0,
            nesting_depth: 0,
            complexity_score: 0.0,
        })
    }

    async fn extract_file_type(&self, test_case_id: &str) -> Result<String> {
        // Extract file type from test case
        Ok("unknown".to_string()) // Placeholder implementation
    }

    async fn analyze_repository_characteristics(&self, dataset_name: &str) -> Result<RepositoryCharacteristics> {
        // Analyze the repository characteristics
        Ok(RepositoryCharacteristics {
            size_loc: 0,
            language_distribution: HashMap::new(),
            complexity_metrics: HashMap::new(),
        })
    }

    async fn calculate_ast_complexity(&self, test_case_id: &str) -> Result<ASTComplexity> {
        // Calculate AST complexity metrics
        Ok(ASTComplexity {
            node_count: 0,
            max_depth: 0,
            cyclomatic_complexity: 0.0,
        })
    }

    async fn create_accuracy_failure_case(
        &self,
        tool_name: &str,
        dataset_name: &str,
        test_result: &TestCaseResult,
        baselines: &HashMap<String, &BaselineComparison>,
    ) -> Result<FailureCase> {
        // Create accuracy failure case
        Ok(FailureCase {
            id: Uuid::new_v4().to_string(),
            tool_name: tool_name.to_string(),
            failure_type: FailureType::AccuracyGap,
            timestamp: SystemTime::now(),
            dataset_name: dataset_name.to_string(),
            test_case_id: test_result.test_case_id.clone(),
            baseline_tool: None, // Accuracy failure not specific to one baseline
            performance_metrics: PerformanceMetrics {
                grimoire_execution_time: test_result.execution_time,
                baseline_execution_time: Duration::from_millis(0), // N/A for accuracy
                performance_ratio: 1.0,
                memory_usage: test_result.memory_usage,
                quality_score: test_result.quality_score,
            },
            contextual_info: ContextualInformation {
                query_complexity: self.analyze_query_complexity(&test_result.test_case_id).await?,
                file_type: self.extract_file_type(&test_result.test_case_id).await?,
                repository_characteristics: self.analyze_repository_characteristics(dataset_name).await?,
                ast_complexity: self.calculate_ast_complexity(&test_result.test_case_id).await?,
            },
            failure_symptoms: vec![
                format!("Low quality score: {:.2}", test_result.quality_score),
                "Results do not match expected accuracy threshold".to_string(),
            ],
            reproduction_info: ReproductionInformation {
                command_line: format!("{} {}", tool_name, test_result.test_case_id),
                working_directory: PathBuf::from("."),
                environment_variables: HashMap::new(),
                input_files: vec![],
                expected_output: None,
                actual_output: Some(test_result.output_sample.clone()),
            },
            annotations: FailureAnnotations::default(),
        })
    }

    async fn analyze_baseline_comparison_failures(
        &self,
        tool_name: &str,
        baseline_comparison: &BaselineComparison,
        report: &ValidationReport,
    ) -> Result<Vec<FailureCase>> {
        let mut failure_cases = Vec::new();

        // Check for significant performance degradation
        if baseline_comparison.performance_ratio_mean > self.config.performance_gap_threshold {
            let failure_case = FailureCase {
                id: Uuid::new_v4().to_string(),
                tool_name: tool_name.to_string(),
                failure_type: FailureType::BaselineComparison,
                timestamp: SystemTime::now(),
                dataset_name: "baseline_comparison".to_string(),
                test_case_id: format!("baseline_{}", baseline_comparison.baseline_tool_name),
                baseline_tool: Some(baseline_comparison.baseline_tool_name.clone()),
                performance_metrics: PerformanceMetrics {
                    grimoire_execution_time: Duration::from_millis(0), // Aggregate metrics
                    baseline_execution_time: Duration::from_millis(0),
                    performance_ratio: baseline_comparison.performance_ratio_mean,
                    memory_usage: 0,
                    quality_score: 0.0, // Would need to be calculated from report
                },
                contextual_info: ContextualInformation {
                    query_complexity: QueryComplexity {
                        tokens: 0,
                        operators: 0,
                        nesting_depth: 0,
                        complexity_score: 0.0,
                    },
                    file_type: "mixed".to_string(),
                    repository_characteristics: RepositoryCharacteristics {
                        size_loc: 0,
                        language_distribution: HashMap::new(),
                        complexity_metrics: HashMap::new(),
                    },
                    ast_complexity: ASTComplexity {
                        node_count: 0,
                        max_depth: 0,
                        cyclomatic_complexity: 0.0,
                    },
                },
                failure_symptoms: vec![
                    format!("Performance ratio: {:.2}x slower than {}", 
                        baseline_comparison.performance_ratio_mean,
                        baseline_comparison.baseline_tool_name),
                    format!("Statistical significance: {}", 
                        baseline_comparison.statistical_significance),
                ],
                reproduction_info: ReproductionInformation {
                    command_line: format!("Baseline comparison: {} vs {}", 
                        tool_name, baseline_comparison.baseline_tool_name),
                    working_directory: PathBuf::from("."),
                    environment_variables: HashMap::new(),
                    input_files: vec![],
                    expected_output: None,
                    actual_output: None,
                },
                annotations: FailureAnnotations::default(),
            };

            failure_cases.push(failure_case);
        }

        Ok(failure_cases)
    }
}

/// Comprehensive failure case representation
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct FailureCase {
    /// Unique identifier for this failure case
    pub id: String,
    /// Tool that exhibited the failure
    pub tool_name: String,
    /// Type of failure detected
    pub failure_type: FailureType,
    /// Timestamp when failure was detected
    pub timestamp: SystemTime,
    /// Dataset where failure occurred
    pub dataset_name: String,
    /// Specific test case that failed
    pub test_case_id: String,
    /// Baseline tool for comparison (if applicable)
    pub baseline_tool: Option<String>,
    /// Performance metrics for the failure
    pub performance_metrics: PerformanceMetrics,
    /// Contextual information about the failure environment
    pub contextual_info: ContextualInformation,
    /// Observable symptoms of the failure
    pub failure_symptoms: Vec<String>,
    /// Information needed to reproduce the failure
    pub reproduction_info: ReproductionInformation,
    /// Rich annotations for research and optimization
    pub annotations: FailureAnnotations,
}

/// Types of failures that can be detected
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum FailureType {
    /// Performance significantly worse than baseline
    PerformanceGap,
    /// Accuracy significantly worse than expected
    AccuracyGap,
    /// Memory usage significantly higher than baseline
    MemoryInefficiency,
    /// Failure in baseline comparison testing
    BaselineComparison,
    /// Edge case not handled properly
    EdgeCaseFailure,
    /// Timeout or resource exhaustion
    ResourceExhaustion,
    /// Incorrect results compared to ground truth
    CorrectnessFailure,
}

/// Performance metrics for failure analysis
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PerformanceMetrics {
    pub grimoire_execution_time: Duration,
    pub baseline_execution_time: Duration,
    pub performance_ratio: f64,
    pub memory_usage: u64,
    pub quality_score: f64,
}

/// Contextual information about failure environment
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ContextualInformation {
    pub query_complexity: QueryComplexity,
    pub file_type: String,
    pub repository_characteristics: RepositoryCharacteristics,
    pub ast_complexity: ASTComplexity,
}

/// Query complexity analysis
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct QueryComplexity {
    pub tokens: usize,
    pub operators: usize,
    pub nesting_depth: usize,
    pub complexity_score: f64,
}

/// Repository characteristics
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RepositoryCharacteristics {
    pub size_loc: usize,
    pub language_distribution: HashMap<String, f64>,
    pub complexity_metrics: HashMap<String, f64>,
}

/// AST complexity metrics
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ASTComplexity {
    pub node_count: usize,
    pub max_depth: usize,
    pub cyclomatic_complexity: f64,
}

/// Information needed to reproduce failure
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ReproductionInformation {
    pub command_line: String,
    pub working_directory: PathBuf,
    pub environment_variables: HashMap<String, String>,
    pub input_files: Vec<PathBuf>,
    pub expected_output: Option<String>,
    pub actual_output: Option<String>,
}

/// Rich annotations for research and optimization
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct FailureAnnotations {
    /// Root cause hypotheses
    pub root_cause_hypotheses: Vec<RootCauseHypothesis>,
    /// Performance profiling data
    pub profiling_data: Option<ProfilingData>,
    /// Algorithmic insights
    pub algorithmic_insights: Vec<AlgorithmicInsight>,
    /// Research-relevant tags
    pub research_tags: Vec<String>,
    /// Manual annotations from developers
    pub manual_annotations: Vec<ManualAnnotation>,
    /// Confidence scores for various aspects
    pub confidence_scores: HashMap<String, f64>,
}

/// Root cause hypothesis with supporting evidence
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RootCauseHypothesis {
    pub hypothesis: String,
    pub confidence: f64,
    pub supporting_evidence: Vec<String>,
    pub suggested_investigation: Vec<String>,
    pub category: RootCauseCategory,
}

/// Categories of root causes
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum RootCauseCategory {
    AlgorithmicInefficiency,
    DataStructureChoice,
    CachingStrategy,
    ConcurrencyIssue,
    IOBottleneck,
    MemoryManagement,
    QueryProcessing,
    IndexingStrategy,
    NetworkLatency,
    ConfigurationIssue,
}

/// Detailed profiling data
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ProfilingData {
    pub cpu_profile: Option<String>, // Path to CPU profile data
    pub memory_profile: Option<String>, // Path to memory profile data
    pub flame_graph: Option<String>, // Path to flame graph
    pub hot_spots: Vec<HotSpot>,
    pub call_graph_metrics: HashMap<String, f64>,
}

/// Hot spot in profiling data
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct HotSpot {
    pub function_name: String,
    pub file_path: String,
    pub line_number: usize,
    pub cpu_percentage: f64,
    pub call_count: u64,
    pub average_duration: Duration,
}

/// Algorithmic insight for research
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AlgorithmicInsight {
    pub insight_type: InsightType,
    pub description: String,
    pub potential_improvement: String,
    pub research_relevance: String,
    pub related_algorithms: Vec<String>,
}

/// Types of algorithmic insights
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum InsightType {
    ComplexityAnalysis,
    DataStructureOptimization,
    AlgorithmChoice,
    ParallelizationOpportunity,
    CacheOptimization,
    IndexingStrategy,
    SearchSpaceReduction,
    ApproximationOpportunity,
}

/// Manual annotation from developers
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ManualAnnotation {
    pub annotator: String,
    pub timestamp: SystemTime,
    pub category: String,
    pub content: String,
    pub priority: AnnotationPriority,
}

/// Priority levels for annotations
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum AnnotationPriority {
    Critical,
    High,
    Medium,
    Low,
    Informational,
}

/// Comprehensive analysis metrics
#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct AnalysisMetrics {
    pub datasets_analyzed: usize,
    pub baseline_comparisons_analyzed: usize,
    pub failure_cases_collected: usize,
    pub patterns_detected: usize,
    pub root_cause_hypotheses: usize,
}

/// Complete failure analysis report
#[derive(Debug, Serialize, Deserialize)]
pub struct FailureAnalysisReport {
    pub tool_name: String,
    pub analysis_timestamp: SystemTime,
    pub failure_cases: Vec<FailureCase>,
    pub pattern_analysis: PatternAnalysis,
    pub root_cause_hypotheses: Vec<RootCauseHypothesis>,
    pub analysis_metrics: AnalysisMetrics,
    pub recommended_optimizations: Vec<OptimizationRecommendation>,
}

/// Pattern analysis results
#[derive(Debug, Serialize, Deserialize)]
pub struct PatternAnalysis {
    pub detected_patterns: Vec<FailurePattern>,
    pub pattern_correlations: HashMap<String, f64>,
    pub temporal_trends: Vec<TemporalTrend>,
}

/// Detected failure pattern
#[derive(Debug, Serialize, Deserialize)]
pub struct FailurePattern {
    pub pattern_id: String,
    pub pattern_type: FailurePatternType,
    pub occurrence_count: usize,
    pub average_severity: f64,
    pub confidence_score: f64,
    pub related_failure_ids: Vec<String>,
    pub pattern_description: String,
}

/// Types of failure patterns
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum FailurePatternType {
    PerformanceBottleneck,
    AccuracyRegression,
    MemoryInefficiency,
    EdgeCaseCluster,
    BaselineComparisonFailure,
    ResourceExhaustionPattern,
}

/// Temporal trend in failures
#[derive(Debug, Serialize, Deserialize)]
pub struct TemporalTrend {
    pub pattern_type: FailurePatternType,
    pub time_series: Vec<(SystemTime, usize)>,
    pub trend_direction: TrendDirection,
    pub trend_strength: f64,
}

/// Direction of temporal trend
#[derive(Debug, Serialize, Deserialize)]
pub enum TrendDirection {
    Improving,
    Degrading,
    Stable,
    Volatile,
}

/// Optimization recommendation
#[derive(Debug, Serialize, Deserialize)]
pub struct OptimizationRecommendation {
    pub priority: RecommendationPriority,
    pub category: OptimizationCategory,
    pub title: String,
    pub description: String,
    pub suggested_actions: Vec<String>,
    pub estimated_impact: ImpactEstimate,
    pub related_failure_cases: Vec<String>,
}

/// Priority levels for recommendations
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum RecommendationPriority {
    Critical,
    High,
    Medium,
    Low,
}

/// Categories of optimizations
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum OptimizationCategory {
    Performance,
    Accuracy,
    ResourceUsage,
    Scalability,
    Maintainability,
    Testing,
}

/// Impact estimate for recommendations
#[derive(Debug, Serialize, Deserialize)]
pub struct ImpactEstimate {
    pub performance_improvement: Option<f64>,
    pub accuracy_improvement: Option<f64>,
    pub development_effort: DevelopmentEffort,
}

/// Development effort estimation
#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum DevelopmentEffort {
    Low,    // 1-2 days
    Medium, // 1-2 weeks
    High,   // 1-2 months
    Epic,   // Multi-month effort
}

// Forward declarations for additional components
pub struct FailureDataStore {
    storage_path: PathBuf,
}

pub struct FailureAnnotator {
    config: FailureAnalysisConfig,
}

pub struct PatternDetector {
    // Pattern detection state
}

pub struct RootCauseAnalyzer {
    enable_auto_hypothesis: bool,
}

pub struct DatasetExportManager {
    export_path: PathBuf,
}

/// Filters for dataset export
#[derive(Debug, Serialize, Deserialize)]
pub struct DatasetFilters {
    pub tool_names: Option<Vec<String>>,
    pub failure_types: Option<Vec<FailureType>>,
    pub date_range: Option<(SystemTime, SystemTime)>,
    pub min_severity: Option<f64>,
    pub dataset_names: Option<Vec<String>>,
}

/// Research dataset export
#[derive(Debug, Serialize, Deserialize)]
pub struct ResearchDatasetExport {
    pub dataset_name: String,
    pub export_timestamp: SystemTime,
    pub total_failure_cases: usize,
    pub export_format: ExportFormat,
    pub file_paths: Vec<PathBuf>,
    pub schema_version: String,
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Export formats for research datasets
#[derive(Debug, Serialize, Deserialize)]
pub enum ExportFormat {
    JsonLines,
    Json,
    Csv,
    Parquet,
    Arrow,
}

// Implementation stubs for the supporting components
impl FailureDataStore {
    pub async fn new(storage_path: &Path) -> Result<Self> {
        Ok(Self {
            storage_path: storage_path.to_path_buf(),
        })
    }

    pub async fn store_failure_case(&mut self, failure_case: &FailureCase) -> Result<()> {
        // Implementation would store the failure case to persistent storage
        Ok(())
    }
}

impl FailureAnnotator {
    pub fn new(config: FailureAnalysisConfig) -> Self {
        Self { config }
    }

    pub async fn annotate_failure_case(&self, failure_case: &mut FailureCase) -> Result<()> {
        // Implementation would add rich annotations to the failure case
        Ok(())
    }
}

impl PatternDetector {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn analyze_patterns(&self, failure_cases: &[FailureCase]) -> Result<PatternAnalysis> {
        // Implementation would detect patterns in failure cases
        Ok(PatternAnalysis {
            detected_patterns: vec![],
            pattern_correlations: HashMap::new(),
            temporal_trends: vec![],
        })
    }
}

impl RootCauseAnalyzer {
    pub fn new(enable_auto_hypothesis: bool) -> Self {
        Self { enable_auto_hypothesis }
    }

    pub async fn generate_hypotheses(&self, failure_cases: &[FailureCase]) -> Result<Vec<RootCauseHypothesis>> {
        // Implementation would generate root cause hypotheses
        Ok(vec![])
    }
}

impl DatasetExportManager {
    pub fn new(export_path: &Path) -> Self {
        Self {
            export_path: export_path.to_path_buf(),
        }
    }

    pub async fn export_failure_dataset(&self, report: &FailureAnalysisReport) -> Result<()> {
        // Implementation would export failure dataset for research
        Ok(())
    }

    pub async fn export_research_dataset(
        &self,
        dataset_name: &str,
        failure_store: &FailureDataStore,
        filters: Option<DatasetFilters>,
    ) -> Result<ResearchDatasetExport> {
        // Implementation would create research dataset export
        Ok(ResearchDatasetExport {
            dataset_name: dataset_name.to_string(),
            export_timestamp: SystemTime::now(),
            total_failure_cases: 0,
            export_format: ExportFormat::JsonLines,
            file_paths: vec![],
            schema_version: "1.0.0".to_string(),
            metadata: HashMap::new(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_failure_analysis_system_creation() {
        let temp_dir = TempDir::new().unwrap();
        let config = FailureAnalysisConfig {
            failure_store_path: temp_dir.path().join("failures"),
            export_path: temp_dir.path().join("exports"),
            ..Default::default()
        };

        let system = FailureAnalysisSystem::new(config).await;
        assert!(system.is_ok());
    }

    #[test]
    fn test_failure_case_serialization() {
        let failure_case = FailureCase {
            id: "test-123".to_string(),
            tool_name: "sripgrep".to_string(),
            failure_type: FailureType::PerformanceGap,
            timestamp: SystemTime::now(),
            dataset_name: "test_dataset".to_string(),
            test_case_id: "test_case_1".to_string(),
            baseline_tool: Some("ripgrep".to_string()),
            performance_metrics: PerformanceMetrics {
                grimoire_execution_time: Duration::from_millis(1000),
                baseline_execution_time: Duration::from_millis(500),
                performance_ratio: 2.0,
                memory_usage: 1024,
                quality_score: 0.8,
            },
            contextual_info: ContextualInformation {
                query_complexity: QueryComplexity {
                    tokens: 5,
                    operators: 2,
                    nesting_depth: 1,
                    complexity_score: 0.6,
                },
                file_type: "rust".to_string(),
                repository_characteristics: RepositoryCharacteristics {
                    size_loc: 10000,
                    language_distribution: HashMap::new(),
                    complexity_metrics: HashMap::new(),
                },
                ast_complexity: ASTComplexity {
                    node_count: 100,
                    max_depth: 5,
                    cyclomatic_complexity: 3.2,
                },
            },
            failure_symptoms: vec!["Slow execution".to_string()],
            reproduction_info: ReproductionInformation {
                command_line: "sripgrep test".to_string(),
                working_directory: PathBuf::from("."),
                environment_variables: HashMap::new(),
                input_files: vec![],
                expected_output: None,
                actual_output: Some("test output".to_string()),
            },
            annotations: FailureAnnotations::default(),
        };

        let serialized = serde_json::to_string(&failure_case).unwrap();
        let deserialized: FailureCase = serde_json::from_str(&serialized).unwrap();
        
        assert_eq!(failure_case.id, deserialized.id);
        assert_eq!(failure_case.tool_name, deserialized.tool_name);
        assert_eq!(failure_case.failure_type, deserialized.failure_type);
    }
}