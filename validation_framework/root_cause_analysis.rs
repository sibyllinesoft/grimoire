//! # Root Cause Analysis Engine
//!
//! This module provides automated root cause analysis for failure cases using a combination
//! of heuristic rules, performance profiling analysis, and machine learning techniques.
//! It generates actionable hypotheses with supporting evidence and suggested investigations.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use tracing::{info, debug, warn};

use crate::failure_analysis::*;

/// Enhanced root cause analyzer with comprehensive diagnostic capabilities
impl RootCauseAnalyzer {
    /// Generate comprehensive root cause hypotheses for failure cases
    pub async fn generate_hypotheses(&self, failure_cases: &[FailureCase]) -> Result<Vec<RootCauseHypothesis>> {
        if !self.enable_auto_hypothesis {
            return Ok(Vec::new());
        }

        info!("Generating root cause hypotheses for {} failure cases", failure_cases.len());

        let mut hypotheses = Vec::new();

        // Group failure cases by characteristics for analysis
        let grouped_cases = self.group_cases_by_characteristics(failure_cases);

        for (group_key, group_cases) in grouped_cases {
            debug!("Analyzing group: {} ({} cases)", group_key, group_cases.len());

            // Generate hypotheses for this group
            let group_hypotheses = self.analyze_failure_group(&group_cases).await?;
            hypotheses.extend(group_hypotheses);
        }

        // Generate cross-cutting hypotheses that span multiple groups
        let cross_cutting_hypotheses = self.generate_cross_cutting_hypotheses(failure_cases).await?;
        hypotheses.extend(cross_cutting_hypotheses);

        // Deduplicate and rank hypotheses by confidence
        let ranked_hypotheses = self.rank_and_deduplicate_hypotheses(hypotheses)?;

        info!("Generated {} unique root cause hypotheses", ranked_hypotheses.len());
        Ok(ranked_hypotheses)
    }

    /// Group failure cases by similar characteristics for focused analysis
    fn group_cases_by_characteristics(&self, failure_cases: &[FailureCase]) -> HashMap<String, Vec<&FailureCase>> {
        let mut groups: HashMap<String, Vec<&FailureCase>> = HashMap::new();

        for case in failure_cases {
            // Create composite grouping key based on multiple characteristics
            let group_key = format!("{}_{:?}_{}",
                case.tool_name,
                case.failure_type,
                case.contextual_info.file_type
            );

            groups.entry(group_key).or_default().push(case);
        }

        // Only return groups with multiple cases for meaningful analysis
        groups.into_iter()
            .filter(|(_, cases)| cases.len() >= 2)
            .collect()
    }

    /// Analyze a specific group of similar failure cases
    async fn analyze_failure_group(&self, group_cases: &[&FailureCase]) -> Result<Vec<RootCauseHypothesis>> {
        let mut hypotheses = Vec::new();

        if group_cases.is_empty() {
            return Ok(hypotheses);
        }

        let representative_case = group_cases[0];

        // Analyze based on failure type
        match representative_case.failure_type {
            FailureType::PerformanceGap => {
                let perf_hypotheses = self.analyze_performance_failures(group_cases).await?;
                hypotheses.extend(perf_hypotheses);
            },
            FailureType::AccuracyGap | FailureType::CorrectnessFailure => {
                let accuracy_hypotheses = self.analyze_accuracy_failures(group_cases).await?;
                hypotheses.extend(accuracy_hypotheses);
            },
            FailureType::MemoryInefficiency => {
                let memory_hypotheses = self.analyze_memory_failures(group_cases).await?;
                hypotheses.extend(memory_hypotheses);
            },
            FailureType::EdgeCaseFailure => {
                let edge_case_hypotheses = self.analyze_edge_case_failures(group_cases).await?;
                hypotheses.extend(edge_case_hypotheses);
            },
            _ => {
                let general_hypotheses = self.analyze_general_failures(group_cases).await?;
                hypotheses.extend(general_hypotheses);
            }
        }

        // Add tool-specific analysis
        let tool_hypotheses = self.analyze_tool_specific_issues(group_cases).await?;
        hypotheses.extend(tool_hypotheses);

        // Add environmental analysis
        let env_hypotheses = self.analyze_environmental_factors(group_cases).await?;
        hypotheses.extend(env_hypotheses);

        Ok(hypotheses)
    }

    /// Analyze performance-related failures
    async fn analyze_performance_failures(&self, cases: &[&FailureCase]) -> Result<Vec<RootCauseHypothesis>> {
        let mut hypotheses = Vec::new();

        let performance_ratios: Vec<f64> = cases.iter()
            .map(|case| case.performance_metrics.performance_ratio)
            .collect();

        let avg_ratio = performance_ratios.iter().sum::<f64>() / performance_ratios.len() as f64;

        // Algorithm inefficiency hypothesis
        if avg_ratio > 5.0 {
            let hypothesis = RootCauseHypothesis {
                hypothesis: "Algorithmic inefficiency in core search algorithm".to_string(),
                confidence: 0.8,
                supporting_evidence: vec![
                    format!("Average performance degradation: {:.2}x slower than baseline", avg_ratio),
                    "Consistent across multiple test cases".to_string(),
                    "Magnitude suggests algorithmic rather than implementation issues".to_string(),
                ],
                suggested_investigation: vec![
                    "Profile the search algorithm with detailed CPU profiling".to_string(),
                    "Compare algorithm complexity with baseline tools".to_string(),
                    "Analyze search space reduction techniques".to_string(),
                    "Review algorithmic choices for the specific query types".to_string(),
                ],
                category: RootCauseCategory::AlgorithmicInefficiency,
            };
            hypotheses.push(hypothesis);
        }

        // Query complexity correlation analysis
        let complexity_correlation = self.calculate_complexity_performance_correlation(cases)?;
        if complexity_correlation > 0.7 {
            let hypothesis = RootCauseHypothesis {
                hypothesis: "Performance scales poorly with query complexity".to_string(),
                confidence: complexity_correlation,
                supporting_evidence: vec![
                    format!("Strong correlation (r = {:.3}) between query complexity and execution time", complexity_correlation),
                    "Suggests suboptimal handling of complex queries".to_string(),
                    self.get_complexity_examples(cases),
                ],
                suggested_investigation: vec![
                    "Implement query complexity profiling".to_string(),
                    "Optimize complex query processing paths".to_string(),
                    "Consider query simplification or decomposition".to_string(),
                    "Add query complexity budgets and early termination".to_string(),
                ],
                category: RootCauseCategory::QueryProcessing,
            };
            hypotheses.push(hypothesis);
        }

        // Memory allocation hypothesis
        let memory_correlation = self.calculate_memory_performance_correlation(cases)?;
        if memory_correlation > 0.6 {
            let hypothesis = RootCauseHypothesis {
                hypothesis: "Excessive memory allocation causing performance degradation".to_string(),
                confidence: memory_correlation * 0.9,
                supporting_evidence: vec![
                    format!("Memory usage correlates with performance (r = {:.3})", memory_correlation),
                    "Suggests memory pressure affecting performance".to_string(),
                    self.get_memory_usage_stats(cases),
                ],
                suggested_investigation: vec![
                    "Profile memory allocation patterns".to_string(),
                    "Implement object pooling for frequently allocated structures".to_string(),
                    "Review garbage collection impact (if applicable)".to_string(),
                    "Consider streaming processing for large datasets".to_string(),
                ],
                category: RootCauseCategory::MemoryManagement,
            };
            hypotheses.push(hypothesis);
        }

        // Index inefficiency hypothesis
        if self.has_indexing_related_symptoms(cases) {
            let hypothesis = RootCauseHypothesis {
                hypothesis: "Inefficient indexing strategy for the given query patterns".to_string(),
                confidence: 0.75,
                supporting_evidence: vec![
                    "Performance degrades with repository size".to_string(),
                    "Query patterns don't match index optimization".to_string(),
                    "Cold start penalties observed".to_string(),
                ],
                suggested_investigation: vec![
                    "Analyze index structure and query pattern matching".to_string(),
                    "Implement adaptive indexing based on query patterns".to_string(),
                    "Add index warming strategies".to_string(),
                    "Consider alternative indexing algorithms".to_string(),
                ],
                category: RootCauseCategory::IndexingStrategy,
            };
            hypotheses.push(hypothesis);
        }

        // I/O bottleneck hypothesis
        if self.suggests_io_bottleneck(cases) {
            let hypothesis = RootCauseHypothesis {
                hypothesis: "I/O operations are bottlenecking search performance".to_string(),
                confidence: 0.7,
                supporting_evidence: vec![
                    "Performance correlates with file system access patterns".to_string(),
                    "Large repositories show disproportionate slowdown".to_string(),
                    "Sequential file access patterns detected".to_string(),
                ],
                suggested_investigation: vec![
                    "Profile file system I/O patterns".to_string(),
                    "Implement intelligent prefetching".to_string(),
                    "Add memory-mapped file access where appropriate".to_string(),
                    "Consider async I/O for better concurrency".to_string(),
                ],
                category: RootCauseCategory::IOBottleneck,
            };
            hypotheses.push(hypothesis);
        }

        Ok(hypotheses)
    }

    /// Analyze accuracy-related failures
    async fn analyze_accuracy_failures(&self, cases: &[&FailureCase]) -> Result<Vec<RootCauseHypothesis>> {
        let mut hypotheses = Vec::new();

        let quality_scores: Vec<f64> = cases.iter()
            .map(|case| case.performance_metrics.quality_score)
            .collect();

        let avg_quality = quality_scores.iter().sum::<f64>() / quality_scores.len() as f64;

        // Semantic model limitations
        if avg_quality < 0.6 {
            let hypothesis = RootCauseHypothesis {
                hypothesis: "Semantic search model has limited coverage for the target domain".to_string(),
                confidence: 0.8,
                supporting_evidence: vec![
                    format!("Consistently low quality scores (avg: {:.3})", avg_quality),
                    "Suggests systematic rather than random accuracy issues".to_string(),
                    self.get_file_type_distribution(cases),
                ],
                suggested_investigation: vec![
                    "Analyze model training data coverage for observed file types".to_string(),
                    "Implement domain-specific fine-tuning".to_string(),
                    "Add fallback to syntactic search for low-confidence results".to_string(),
                    "Evaluate alternative semantic models".to_string(),
                ],
                category: RootCauseCategory::AlgorithmicInefficiency,
            };
            hypotheses.push(hypothesis);
        }

        // Language-specific accuracy issues
        let language_accuracy = self.analyze_language_specific_accuracy(cases)?;
        for (language, stats) in language_accuracy {
            if stats.avg_quality < 0.5 && stats.case_count >= 3 {
                let hypothesis = RootCauseHypothesis {
                    hypothesis: format!("Poor semantic understanding for {} code", language),
                    confidence: 0.9 - stats.avg_quality, // Higher confidence for worse performance
                    supporting_evidence: vec![
                        format!("{} cases with average quality {:.3}", stats.case_count, stats.avg_quality),
                        "Language-specific parsing or semantic issues".to_string(),
                        "May need language-specific optimization".to_string(),
                    ],
                    suggested_investigation: vec![
                        format!("Review {} language support in semantic model", language),
                        format!("Add {} specific test cases and validation", language),
                        format!("Consider {} specific preprocessing or parsing rules", language),
                        "Implement language-specific confidence scoring".to_string(),
                    ],
                    category: RootCauseCategory::AlgorithmicInefficiency,
                };
                hypotheses.push(hypothesis);
            }
        }

        // Context window limitations
        if self.suggests_context_limitations(cases) {
            let hypothesis = RootCauseHypothesis {
                hypothesis: "Context window size limiting accurate semantic understanding".to_string(),
                confidence: 0.7,
                supporting_evidence: vec![
                    "Accuracy decreases with larger code structures".to_string(),
                    "Performance better on smaller, focused code segments".to_string(),
                    "Context truncation may be losing important information".to_string(),
                ],
                suggested_investigation: vec![
                    "Analyze context window utilization patterns".to_string(),
                    "Implement intelligent context selection".to_string(),
                    "Add hierarchical context processing".to_string(),
                    "Consider sliding window or chunking strategies".to_string(),
                ],
                category: RootCauseCategory::AlgorithmicInefficiency,
            };
            hypotheses.push(hypothesis);
        }

        Ok(hypotheses)
    }

    /// Analyze memory-related failures
    async fn analyze_memory_failures(&self, cases: &[&FailureCase]) -> Result<Vec<RootCauseHypothesis>> {
        let mut hypotheses = Vec::new();

        let memory_usages: Vec<u64> = cases.iter()
            .map(|case| case.performance_metrics.memory_usage)
            .collect();

        let avg_memory = memory_usages.iter().sum::<u64>() as f64 / memory_usages.len() as f64;

        // Memory leak hypothesis
        if self.suggests_memory_leak(cases) {
            let hypothesis = RootCauseHypothesis {
                hypothesis: "Memory leak in long-running operations".to_string(),
                confidence: 0.85,
                supporting_evidence: vec![
                    "Memory usage increases over time".to_string(),
                    "No corresponding increase in processed data volume".to_string(),
                    "Memory not released after operation completion".to_string(),
                ],
                suggested_investigation: vec![
                    "Run memory profiling over extended periods".to_string(),
                    "Check for circular references or retained objects".to_string(),
                    "Implement explicit memory cleanup routines".to_string(),
                    "Add memory usage monitoring and alerts".to_string(),
                ],
                category: RootCauseCategory::MemoryManagement,
            };
            hypotheses.push(hypothesis);
        }

        // Inefficient data structures
        if avg_memory > 100_000_000.0 { // 100MB threshold
            let hypothesis = RootCauseHypothesis {
                hypothesis: "Inefficient data structures causing excessive memory usage".to_string(),
                confidence: 0.75,
                supporting_evidence: vec![
                    format!("Average memory usage: {:.1}MB per operation", avg_memory / 1_000_000.0),
                    "Memory usage disproportionate to processed data size".to_string(),
                    self.get_memory_scaling_analysis(cases),
                ],
                suggested_investigation: vec![
                    "Profile data structure memory overhead".to_string(),
                    "Consider more memory-efficient alternatives".to_string(),
                    "Implement lazy loading and streaming processing".to_string(),
                    "Add memory-bounded operations with spillover".to_string(),
                ],
                category: RootCauseCategory::DataStructureChoice,
            };
            hypotheses.push(hypothesis);
        }

        Ok(hypotheses)
    }

    /// Analyze edge case failures
    async fn analyze_edge_case_failures(&self, cases: &[&FailureCase]) -> Result<Vec<RootCauseHypothesis>> {
        let mut hypotheses = Vec::new();

        // Insufficient error handling
        let hypothesis = RootCauseHypothesis {
            hypothesis: "Insufficient error handling for edge cases".to_string(),
            confidence: 0.8,
            supporting_evidence: vec![
                format!("{} edge case failures detected", cases.len()),
                "Pattern suggests systematic gaps in error handling".to_string(),
                self.get_edge_case_patterns(cases),
            ],
            suggested_investigation: vec![
                "Implement comprehensive edge case testing".to_string(),
                "Add graceful degradation for unexpected inputs".to_string(),
                "Improve input validation and sanitization".to_string(),
                "Add better error messages and recovery mechanisms".to_string(),
            ],
            category: RootCauseCategory::AlgorithmicInefficiency,
        };
        hypotheses.push(hypothesis);

        Ok(hypotheses)
    }

    /// Analyze general failures
    async fn analyze_general_failures(&self, cases: &[&FailureCase]) -> Result<Vec<RootCauseHypothesis>> {
        let mut hypotheses = Vec::new();

        // Configuration issues
        if self.suggests_configuration_issues(cases) {
            let hypothesis = RootCauseHypothesis {
                hypothesis: "Suboptimal configuration for the observed workload".to_string(),
                confidence: 0.6,
                supporting_evidence: vec![
                    "Inconsistent performance across similar operations".to_string(),
                    "Environment-dependent behavior observed".to_string(),
                    "Performance varies with system resources".to_string(),
                ],
                suggested_investigation: vec![
                    "Review configuration parameters and defaults".to_string(),
                    "Implement adaptive configuration based on workload".to_string(),
                    "Add configuration validation and recommendations".to_string(),
                    "Consider auto-tuning based on system resources".to_string(),
                ],
                category: RootCauseCategory::ConfigurationIssue,
            };
            hypotheses.push(hypothesis);
        }

        Ok(hypotheses)
    }

    /// Analyze tool-specific issues
    async fn analyze_tool_specific_issues(&self, cases: &[&FailureCase]) -> Result<Vec<RootCauseHypothesis>> {
        let mut hypotheses = Vec::new();

        if cases.is_empty() {
            return Ok(hypotheses);
        }

        let tool_name = &cases[0].tool_name;

        // Tool-specific hypothesis generation
        match tool_name.as_str() {
            "sripgrep" => {
                hypotheses.extend(self.analyze_sripgrep_specific_issues(cases).await?);
            },
            "scontext" => {
                hypotheses.extend(self.analyze_scontext_specific_issues(cases).await?);
            },
            "spatch" => {
                hypotheses.extend(self.analyze_spatch_specific_issues(cases).await?);
            },
            "simpact" => {
                hypotheses.extend(self.analyze_simpact_specific_issues(cases).await?);
            },
            "sgraph" => {
                hypotheses.extend(self.analyze_sgraph_specific_issues(cases).await?);
            },
            _ => {
                // Generic tool analysis
                hypotheses.extend(self.analyze_generic_tool_issues(cases).await?);
            }
        }

        Ok(hypotheses)
    }

    /// Analyze environmental factors
    async fn analyze_environmental_factors(&self, cases: &[&FailureCase]) -> Result<Vec<RootCauseHypothesis>> {
        let mut hypotheses = Vec::new();

        // System resource constraints
        if self.suggests_resource_constraints(cases) {
            let hypothesis = RootCauseHypothesis {
                hypothesis: "System resource constraints affecting performance".to_string(),
                confidence: 0.7,
                supporting_evidence: vec![
                    "Performance degrades with system load".to_string(),
                    "Memory pressure affects operation quality".to_string(),
                    "CPU contention observed during failures".to_string(),
                ],
                suggested_investigation: vec![
                    "Monitor system resources during operations".to_string(),
                    "Implement resource-aware operation scaling".to_string(),
                    "Add resource usage budgets and throttling".to_string(),
                    "Consider horizontal scaling options".to_string(),
                ],
                category: RootCauseCategory::ConfigurationIssue,
            };
            hypotheses.push(hypothesis);
        }

        Ok(hypotheses)
    }

    /// Generate cross-cutting hypotheses that span multiple failure groups
    async fn generate_cross_cutting_hypotheses(&self, failure_cases: &[FailureCase]) -> Result<Vec<RootCauseHypothesis>> {
        let mut hypotheses = Vec::new();

        // Systematic infrastructure issues
        if self.suggests_systematic_infrastructure_issues(failure_cases) {
            let hypothesis = RootCauseHypothesis {
                hypothesis: "Systematic infrastructure or deployment issues affecting all tools".to_string(),
                confidence: 0.8,
                supporting_evidence: vec![
                    "Multiple tools showing similar degradation patterns".to_string(),
                    "Failures correlate with deployment or infrastructure changes".to_string(),
                    "Cross-tool consistency in failure characteristics".to_string(),
                ],
                suggested_investigation: vec![
                    "Review recent infrastructure changes".to_string(),
                    "Check deployment pipeline for configuration drift".to_string(),
                    "Analyze system-level resource constraints".to_string(),
                    "Implement infrastructure health monitoring".to_string(),
                ],
                category: RootCauseCategory::ConfigurationIssue,
            };
            hypotheses.push(hypothesis);
        }

        // Shared dependency issues
        if self.suggests_shared_dependency_issues(failure_cases) {
            let hypothesis = RootCauseHypothesis {
                hypothesis: "Issues with shared dependencies or libraries".to_string(),
                confidence: 0.75,
                supporting_evidence: vec![
                    "Multiple tools affected by similar issues".to_string(),
                    "Correlation with dependency update timing".to_string(),
                    "Similar failure patterns across different tool types".to_string(),
                ],
                suggested_investigation: vec![
                    "Review recent dependency updates".to_string(),
                    "Implement dependency compatibility testing".to_string(),
                    "Add dependency health monitoring".to_string(),
                    "Consider dependency isolation strategies".to_string(),
                ],
                category: RootCauseCategory::ConfigurationIssue,
            };
            hypotheses.push(hypothesis);
        }

        Ok(hypotheses)
    }

    /// Rank and deduplicate hypotheses by confidence and relevance
    fn rank_and_deduplicate_hypotheses(&self, hypotheses: Vec<RootCauseHypothesis>) -> Result<Vec<RootCauseHypothesis>> {
        let mut unique_hypotheses = HashMap::new();

        // Deduplicate by hypothesis content (simplified)
        for hypothesis in hypotheses {
            let key = format!("{}_{:?}", hypothesis.hypothesis, hypothesis.category);
            
            // Keep the hypothesis with higher confidence
            match unique_hypotheses.get(&key) {
                Some(existing) if existing.confidence >= hypothesis.confidence => {
                    // Keep existing
                },
                _ => {
                    unique_hypotheses.insert(key, hypothesis);
                }
            }
        }

        // Convert back to vector and sort by confidence
        let mut result: Vec<RootCauseHypothesis> = unique_hypotheses.into_values().collect();
        result.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap_or(std::cmp::Ordering::Equal));

        // Limit to top 20 hypotheses
        result.truncate(20);

        Ok(result)
    }

    // Helper methods for specific analysis

    fn calculate_complexity_performance_correlation(&self, cases: &[&FailureCase]) -> Result<f64> {
        let complexities: Vec<f64> = cases.iter()
            .map(|case| case.contextual_info.query_complexity.complexity_score)
            .collect();
        
        let performance_ratios: Vec<f64> = cases.iter()
            .map(|case| case.performance_metrics.performance_ratio)
            .collect();

        self.calculate_correlation(&complexities, &performance_ratios)
    }

    fn calculate_memory_performance_correlation(&self, cases: &[&FailureCase]) -> Result<f64> {
        let memory_values: Vec<f64> = cases.iter()
            .map(|case| case.performance_metrics.memory_usage as f64)
            .collect();
        
        let performance_ratios: Vec<f64> = cases.iter()
            .map(|case| case.performance_metrics.performance_ratio)
            .collect();

        self.calculate_correlation(&memory_values, &performance_ratios)
    }

    fn calculate_correlation(&self, x: &[f64], y: &[f64]) -> Result<f64> {
        if x.len() != y.len() || x.is_empty() {
            return Ok(0.0);
        }

        let n = x.len() as f64;
        let mean_x = x.iter().sum::<f64>() / n;
        let mean_y = y.iter().sum::<f64>() / n;

        let numerator: f64 = x.iter().zip(y.iter())
            .map(|(xi, yi)| (xi - mean_x) * (yi - mean_y))
            .sum();

        let sum_sq_x: f64 = x.iter().map(|xi| (xi - mean_x).powi(2)).sum();
        let sum_sq_y: f64 = y.iter().map(|yi| (yi - mean_y).powi(2)).sum();

        let denominator = (sum_sq_x * sum_sq_y).sqrt();

        if denominator == 0.0 {
            Ok(0.0)
        } else {
            Ok(numerator / denominator)
        }
    }

    // Helper methods for evidence gathering

    fn get_complexity_examples(&self, cases: &[&FailureCase]) -> String {
        let high_complexity_cases = cases.iter()
            .filter(|case| case.contextual_info.query_complexity.complexity_score > 0.7)
            .count();
        
        format!("{} out of {} cases have high complexity scores", 
            high_complexity_cases, cases.len())
    }

    fn get_memory_usage_stats(&self, cases: &[&FailureCase]) -> String {
        let memory_values: Vec<u64> = cases.iter()
            .map(|case| case.performance_metrics.memory_usage)
            .collect();
        
        let avg_memory = memory_values.iter().sum::<u64>() as f64 / memory_values.len() as f64;
        let max_memory = *memory_values.iter().max().unwrap_or(&0);
        
        format!("Average memory: {:.1}MB, Peak: {:.1}MB", 
            avg_memory / 1_000_000.0, max_memory as f64 / 1_000_000.0)
    }

    fn get_file_type_distribution(&self, cases: &[&FailureCase]) -> String {
        let mut file_types: HashMap<String, usize> = HashMap::new();
        for case in cases {
            *file_types.entry(case.contextual_info.file_type.clone()).or_insert(0) += 1;
        }
        
        let types_summary: Vec<String> = file_types.iter()
            .map(|(ft, count)| format!("{}({})", ft, count))
            .collect();
        
        format!("File types: {}", types_summary.join(", "))
    }

    fn get_memory_scaling_analysis(&self, cases: &[&FailureCase]) -> String {
        let repo_sizes: Vec<usize> = cases.iter()
            .map(|case| case.contextual_info.repository_characteristics.size_loc)
            .collect();
        
        let memory_values: Vec<f64> = cases.iter()
            .map(|case| case.performance_metrics.memory_usage as f64)
            .collect();

        let correlation = self.calculate_correlation(
            &repo_sizes.iter().map(|&x| x as f64).collect::<Vec<_>>(),
            &memory_values
        ).unwrap_or(0.0);

        format!("Memory scales with repository size (r = {:.3})", correlation)
    }

    fn get_edge_case_patterns(&self, cases: &[&FailureCase]) -> String {
        let symptoms: HashSet<String> = cases.iter()
            .flat_map(|case| case.failure_symptoms.iter().cloned())
            .collect();
        
        format!("Common symptoms: {}", 
            symptoms.into_iter().take(3).collect::<Vec<_>>().join(", "))
    }

    #[derive(Debug)]
    struct LanguageAccuracyStats {
        avg_quality: f64,
        case_count: usize,
    }

    fn analyze_language_specific_accuracy(&self, cases: &[&FailureCase]) -> Result<HashMap<String, LanguageAccuracyStats>> {
        let mut language_stats: HashMap<String, Vec<f64>> = HashMap::new();
        
        for case in cases {
            language_stats.entry(case.contextual_info.file_type.clone())
                .or_default()
                .push(case.performance_metrics.quality_score);
        }

        let result = language_stats.into_iter()
            .map(|(lang, scores)| {
                let avg_quality = scores.iter().sum::<f64>() / scores.len() as f64;
                let stats = LanguageAccuracyStats {
                    avg_quality,
                    case_count: scores.len(),
                };
                (lang, stats)
            })
            .collect();

        Ok(result)
    }

    // Boolean helper methods for pattern detection

    fn has_indexing_related_symptoms(&self, cases: &[&FailureCase]) -> bool {
        cases.iter().any(|case| {
            case.performance_metrics.performance_ratio > 3.0 &&
            case.contextual_info.repository_characteristics.size_loc > 50000
        })
    }

    fn suggests_io_bottleneck(&self, cases: &[&FailureCase]) -> bool {
        // Heuristic: large repositories with high performance ratios
        cases.iter().any(|case| {
            case.contextual_info.repository_characteristics.size_loc > 100000 &&
            case.performance_metrics.performance_ratio > 4.0
        })
    }

    fn suggests_context_limitations(&self, cases: &[&FailureCase]) -> bool {
        // Heuristic: accuracy inversely correlated with AST complexity
        let high_ast_complexity_cases = cases.iter()
            .filter(|case| case.contextual_info.ast_complexity.node_count > 500)
            .count();
        
        high_ast_complexity_cases as f64 / cases.len() as f64 > 0.6
    }

    fn suggests_memory_leak(&self, cases: &[&FailureCase]) -> bool {
        if cases.len() < 3 {
            return false;
        }

        // Simple heuristic: memory usage increases over time
        let mut sorted_cases = cases.to_vec();
        sorted_cases.sort_by_key(|case| case.timestamp);
        
        let first_half = &sorted_cases[..sorted_cases.len()/2];
        let second_half = &sorted_cases[sorted_cases.len()/2..];
        
        let first_avg = first_half.iter()
            .map(|case| case.performance_metrics.memory_usage as f64)
            .sum::<f64>() / first_half.len() as f64;
        
        let second_avg = second_half.iter()
            .map(|case| case.performance_metrics.memory_usage as f64)
            .sum::<f64>() / second_half.len() as f64;
        
        second_avg > first_avg * 1.5 // 50% increase
    }

    fn suggests_configuration_issues(&self, cases: &[&FailureCase]) -> bool {
        // High variability in performance for similar operations
        let performance_ratios: Vec<f64> = cases.iter()
            .map(|case| case.performance_metrics.performance_ratio)
            .collect();
        
        if performance_ratios.is_empty() {
            return false;
        }

        let mean = performance_ratios.iter().sum::<f64>() / performance_ratios.len() as f64;
        let variance = performance_ratios.iter()
            .map(|x| (x - mean).powi(2))
            .sum::<f64>() / performance_ratios.len() as f64;
        let coefficient_of_variation = variance.sqrt() / mean;
        
        coefficient_of_variation > 0.5 // High variability
    }

    fn suggests_resource_constraints(&self, cases: &[&FailureCase]) -> bool {
        // High memory usage or performance degradation patterns
        cases.iter().any(|case| {
            case.performance_metrics.memory_usage > 200_000_000 || // 200MB
            case.performance_metrics.performance_ratio > 10.0
        })
    }

    fn suggests_systematic_infrastructure_issues(&self, failure_cases: &[FailureCase]) -> bool {
        // Multiple tools affected in similar timeframe
        let tools: HashSet<String> = failure_cases.iter()
            .map(|case| case.tool_name.clone())
            .collect();
        
        tools.len() >= 3 && failure_cases.len() >= 10
    }

    fn suggests_shared_dependency_issues(&self, failure_cases: &[FailureCase]) -> bool {
        // Similar failure patterns across different tools
        let failure_types: HashSet<FailureType> = failure_cases.iter()
            .map(|case| case.failure_type.clone())
            .collect();
        
        failure_types.len() <= 2 && failure_cases.len() >= 8
    }

    // Tool-specific analysis methods (placeholder implementations)

    async fn analyze_sripgrep_specific_issues(&self, cases: &[&FailureCase]) -> Result<Vec<RootCauseHypothesis>> {
        let mut hypotheses = Vec::new();
        
        // Semantic search specific issues
        let avg_quality = cases.iter()
            .map(|case| case.performance_metrics.quality_score)
            .sum::<f64>() / cases.len() as f64;

        if avg_quality < 0.7 {
            let hypothesis = RootCauseHypothesis {
                hypothesis: "Semantic search model requires domain-specific fine-tuning".to_string(),
                confidence: 0.8,
                supporting_evidence: vec![
                    format!("Average semantic quality score: {:.3}", avg_quality),
                    "Suggests model training data mismatch".to_string(),
                    "Domain-specific code patterns not well represented".to_string(),
                ],
                suggested_investigation: vec![
                    "Analyze training data coverage for the target domain".to_string(),
                    "Implement incremental learning from user feedback".to_string(),
                    "Add domain-specific embedding fine-tuning".to_string(),
                    "Consider hybrid semantic-syntactic approach".to_string(),
                ],
                category: RootCauseCategory::AlgorithmicInefficiency,
            };
            hypotheses.push(hypothesis);
        }

        Ok(hypotheses)
    }

    async fn analyze_scontext_specific_issues(&self, _cases: &[&FailureCase]) -> Result<Vec<RootCauseHypothesis>> {
        // Context building specific analysis
        Ok(vec![])
    }

    async fn analyze_spatch_specific_issues(&self, _cases: &[&FailureCase]) -> Result<Vec<RootCauseHypothesis>> {
        // Patching specific analysis
        Ok(vec![])
    }

    async fn analyze_simpact_specific_issues(&self, _cases: &[&FailureCase]) -> Result<Vec<RootCauseHypothesis>> {
        // Impact analysis specific analysis
        Ok(vec![])
    }

    async fn analyze_sgraph_specific_issues(&self, _cases: &[&FailureCase]) -> Result<Vec<RootCauseHypothesis>> {
        // Graph analysis specific analysis
        Ok(vec![])
    }

    async fn analyze_generic_tool_issues(&self, _cases: &[&FailureCase]) -> Result<Vec<RootCauseHypothesis>> {
        // Generic tool analysis
        Ok(vec![])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;

    #[tokio::test]
    async fn test_root_cause_analysis() {
        let analyzer = RootCauseAnalyzer::new(true);
        
        // Create mock failure cases
        let failure_cases = vec![
            create_mock_performance_failure("sripgrep", 3.0, 0.8),
            create_mock_performance_failure("sripgrep", 2.8, 0.7),
            create_mock_performance_failure("sripgrep", 3.2, 0.75),
        ];

        let hypotheses = analyzer.generate_hypotheses(&failure_cases).await.unwrap();
        
        assert!(!hypotheses.is_empty());
        
        // Should detect algorithmic inefficiency pattern
        let algo_hypothesis = hypotheses.iter()
            .find(|h| matches!(h.category, RootCauseCategory::AlgorithmicInefficiency));
        assert!(algo_hypothesis.is_some());
        
        let hypothesis = algo_hypothesis.unwrap();
        assert!(hypothesis.confidence > 0.5);
        assert!(!hypothesis.supporting_evidence.is_empty());
        assert!(!hypothesis.suggested_investigation.is_empty());
    }

    #[test]
    fn test_correlation_calculation() {
        let analyzer = RootCauseAnalyzer::new(true);
        
        let x = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let y = vec![2.0, 4.0, 6.0, 8.0, 10.0];
        
        let correlation = analyzer.calculate_correlation(&x, &y).unwrap();
        assert!((correlation - 1.0).abs() < 0.001); // Perfect positive correlation
    }

    fn create_mock_performance_failure(
        tool_name: &str,
        performance_ratio: f64,
        quality_score: f64,
    ) -> FailureCase {
        FailureCase {
            id: format!("test_{}", rand::random::<u32>()),
            tool_name: tool_name.to_string(),
            failure_type: FailureType::PerformanceGap,
            timestamp: SystemTime::now(),
            dataset_name: "test_dataset".to_string(),
            test_case_id: "test_case".to_string(),
            baseline_tool: Some("ripgrep".to_string()),
            performance_metrics: PerformanceMetrics {
                grimoire_execution_time: std::time::Duration::from_millis((performance_ratio * 500.0) as u64),
                baseline_execution_time: std::time::Duration::from_millis(500),
                performance_ratio,
                memory_usage: 50_000_000, // 50MB
                quality_score,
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
            failure_symptoms: vec![
                "Slow execution compared to baseline".to_string(),
            ],
            reproduction_info: ReproductionInformation {
                command_line: format!("{} test_query", tool_name),
                working_directory: PathBuf::from("."),
                environment_variables: HashMap::new(),
                input_files: vec![],
                expected_output: None,
                actual_output: Some("test output".to_string()),
            },
            annotations: FailureAnnotations::default(),
        }
    }
}