//! # Pattern Detection and Root Cause Analysis
//!
//! This module provides sophisticated pattern detection and automated root cause analysis
//! for failure cases. It uses statistical analysis, machine learning techniques, and
//! heuristic rules to identify systematic issues and generate actionable hypotheses.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, BTreeMap};
use std::time::{SystemTime, Duration};
use tracing::{info, debug, warn};

use crate::failure_analysis::*;

/// Enhanced pattern detector with advanced analytics
impl PatternDetector {
    /// Analyze failure patterns with comprehensive statistical and ML techniques
    pub async fn analyze_patterns(&self, failure_cases: &[FailureCase]) -> Result<PatternAnalysis> {
        info!("Analyzing patterns in {} failure cases", failure_cases.len());

        if failure_cases.is_empty() {
            return Ok(PatternAnalysis {
                detected_patterns: vec![],
                pattern_correlations: HashMap::new(),
                temporal_trends: vec![],
            });
        }

        let mut detected_patterns = Vec::new();

        // 1. Performance bottleneck patterns
        let perf_patterns = self.detect_performance_patterns(failure_cases).await?;
        detected_patterns.extend(perf_patterns);

        // 2. Accuracy regression patterns
        let accuracy_patterns = self.detect_accuracy_patterns(failure_cases).await?;
        detected_patterns.extend(accuracy_patterns);

        // 3. Memory inefficiency patterns
        let memory_patterns = self.detect_memory_patterns(failure_cases).await?;
        detected_patterns.extend(memory_patterns);

        // 4. Tool-specific patterns
        let tool_patterns = self.detect_tool_specific_patterns(failure_cases).await?;
        detected_patterns.extend(tool_patterns);

        // 5. Environmental and contextual patterns
        let context_patterns = self.detect_contextual_patterns(failure_cases).await?;
        detected_patterns.extend(context_patterns);

        // 6. Edge case clustering patterns
        let edge_case_patterns = self.detect_edge_case_patterns(failure_cases).await?;
        detected_patterns.extend(edge_case_patterns);

        // Calculate pattern correlations
        let pattern_correlations = self.calculate_pattern_correlations(&detected_patterns, failure_cases).await?;

        // Analyze temporal trends
        let temporal_trends = self.analyze_temporal_trends(failure_cases).await?;

        Ok(PatternAnalysis {
            detected_patterns,
            pattern_correlations,
            temporal_trends,
        })
    }

    /// Detect performance bottleneck patterns
    async fn detect_performance_patterns(&self, failure_cases: &[FailureCase]) -> Result<Vec<FailurePattern>> {
        let mut patterns = Vec::new();

        // Group by tool and analyze performance characteristics
        let mut tool_performance: HashMap<String, Vec<&FailureCase>> = HashMap::new();
        for case in failure_cases {
            if matches!(case.failure_type, FailureType::PerformanceGap) {
                tool_performance.entry(case.tool_name.clone()).or_default().push(case);
            }
        }

        for (tool_name, tool_cases) in tool_performance {
            if tool_cases.len() < 3 {
                continue; // Need sufficient samples
            }

            // Analyze performance ratios
            let performance_ratios: Vec<f64> = tool_cases.iter()
                .map(|case| case.performance_metrics.performance_ratio)
                .collect();

            let mean_ratio = performance_ratios.iter().sum::<f64>() / performance_ratios.len() as f64;
            let variance = performance_ratios.iter()
                .map(|x| (x - mean_ratio).powi(2))
                .sum::<f64>() / performance_ratios.len() as f64;
            let std_dev = variance.sqrt();

            // Detect consistent performance bottlenecks
            if mean_ratio > 2.5 && std_dev < mean_ratio * 0.3 {
                // Consistently slow performance
                let pattern = FailurePattern {
                    pattern_id: format!("perf_bottleneck_{}", tool_name.replace('-', "_")),
                    pattern_type: FailurePatternType::PerformanceBottleneck,
                    occurrence_count: tool_cases.len(),
                    average_severity: mean_ratio,
                    confidence_score: self.calculate_confidence(tool_cases.len(), std_dev / mean_ratio),
                    related_failure_ids: tool_cases.iter().map(|case| case.id.clone()).collect(),
                    pattern_description: format!(
                        "Tool {} shows consistent performance degradation: {:.2}x ± {:.2}x slower than baselines",
                        tool_name, mean_ratio, std_dev
                    ),
                };
                patterns.push(pattern);
            }

            // Detect query complexity correlation
            let complexity_correlation = self.calculate_complexity_performance_correlation(tool_cases)?;
            if complexity_correlation.abs() > 0.7 {
                let pattern = FailurePattern {
                    pattern_id: format!("complexity_perf_correlation_{}", tool_name.replace('-', "_")),
                    pattern_type: FailurePatternType::PerformanceBottleneck,
                    occurrence_count: tool_cases.len(),
                    average_severity: complexity_correlation.abs(),
                    confidence_score: self.calculate_confidence(tool_cases.len(), 1.0 - complexity_correlation.abs()),
                    related_failure_ids: tool_cases.iter().map(|case| case.id.clone()).collect(),
                    pattern_description: format!(
                        "Tool {} performance strongly correlates with query complexity (r = {:.3})",
                        tool_name, complexity_correlation
                    ),
                };
                patterns.push(pattern);
            }
        }

        // Cross-tool performance pattern analysis
        let cross_tool_pattern = self.analyze_cross_tool_performance_patterns(failure_cases).await?;
        if let Some(pattern) = cross_tool_pattern {
            patterns.push(pattern);
        }

        Ok(patterns)
    }

    /// Detect accuracy regression patterns
    async fn detect_accuracy_patterns(&self, failure_cases: &[FailureCase]) -> Result<Vec<FailurePattern>> {
        let mut patterns = Vec::new();

        let accuracy_cases: Vec<&FailureCase> = failure_cases.iter()
            .filter(|case| matches!(case.failure_type, FailureType::AccuracyGap | FailureType::CorrectnessFailure))
            .collect();

        if accuracy_cases.len() < 5 {
            return Ok(patterns);
        }

        // Analyze quality score distribution
        let quality_scores: Vec<f64> = accuracy_cases.iter()
            .map(|case| case.performance_metrics.quality_score)
            .collect();

        let mean_quality = quality_scores.iter().sum::<f64>() / quality_scores.len() as f64;
        
        // Group by file type to detect file-type specific accuracy issues
        let mut file_type_accuracy: HashMap<String, Vec<f64>> = HashMap::new();
        for case in &accuracy_cases {
            file_type_accuracy.entry(case.contextual_info.file_type.clone())
                .or_default()
                .push(case.performance_metrics.quality_score);
        }

        for (file_type, scores) in file_type_accuracy {
            if scores.len() < 3 {
                continue;
            }

            let file_type_mean = scores.iter().sum::<f64>() / scores.len() as f64;
            
            // Detect significantly poor performance for specific file types
            if file_type_mean < 0.6 && scores.len() >= 5 {
                let pattern = FailurePattern {
                    pattern_id: format!("accuracy_regression_{}", file_type.replace('.', "_")),
                    pattern_type: FailurePatternType::AccuracyRegression,
                    occurrence_count: scores.len(),
                    average_severity: 1.0 - file_type_mean, // Severity is inverse of quality
                    confidence_score: self.calculate_confidence(scores.len(), 
                        scores.iter().map(|x| (x - file_type_mean).abs()).sum::<f64>() / scores.len() as f64),
                    related_failure_ids: accuracy_cases.iter()
                        .filter(|case| case.contextual_info.file_type == file_type)
                        .map(|case| case.id.clone())
                        .collect(),
                    pattern_description: format!(
                        "Systematic accuracy issues with {} files: average quality score {:.3}",
                        file_type, file_type_mean
                    ),
                };
                patterns.push(pattern);
            }
        }

        // Detect temporal accuracy degradation
        let temporal_accuracy_pattern = self.analyze_temporal_accuracy_degradation(&accuracy_cases).await?;
        if let Some(pattern) = temporal_accuracy_pattern {
            patterns.push(pattern);
        }

        Ok(patterns)
    }

    /// Detect memory inefficiency patterns
    async fn detect_memory_patterns(&self, failure_cases: &[FailureCase]) -> Result<Vec<FailurePattern>> {
        let mut patterns = Vec::new();

        // Group cases by tool and analyze memory usage
        let mut tool_memory: HashMap<String, Vec<&FailureCase>> = HashMap::new();
        for case in failure_cases {
            tool_memory.entry(case.tool_name.clone()).or_default().push(case);
        }

        for (tool_name, tool_cases) in tool_memory {
            if tool_cases.len() < 5 {
                continue;
            }

            let memory_usages: Vec<u64> = tool_cases.iter()
                .map(|case| case.performance_metrics.memory_usage)
                .collect();

            let mean_memory = memory_usages.iter().sum::<u64>() as f64 / memory_usages.len() as f64;
            
            // Detect high memory usage correlation with repository size
            let repo_sizes: Vec<f64> = tool_cases.iter()
                .map(|case| case.contextual_info.repository_characteristics.size_loc as f64)
                .collect();

            let memory_repo_correlation = self.calculate_correlation(&memory_usages.iter().map(|&x| x as f64).collect::<Vec<_>>(), &repo_sizes)?;

            // Detect memory scaling issues
            if memory_repo_correlation > 0.8 && mean_memory > 100_000_000.0 { // 100MB threshold
                let pattern = FailurePattern {
                    pattern_id: format!("memory_scaling_{}", tool_name.replace('-', "_")),
                    pattern_type: FailurePatternType::MemoryInefficiency,
                    occurrence_count: tool_cases.len(),
                    average_severity: mean_memory / 1_000_000.0, // Convert to MB for severity
                    confidence_score: memory_repo_correlation,
                    related_failure_ids: tool_cases.iter().map(|case| case.id.clone()).collect(),
                    pattern_description: format!(
                        "Tool {} shows poor memory scaling with repository size (r = {:.3}), average usage {:.1}MB",
                        tool_name, memory_repo_correlation, mean_memory / 1_000_000.0
                    ),
                };
                patterns.push(pattern);
            }

            // Detect memory leaks (increasing memory usage over time)
            let memory_leak_pattern = self.detect_memory_leak_pattern(tool_cases).await?;
            if let Some(pattern) = memory_leak_pattern {
                patterns.push(pattern);
            }
        }

        Ok(patterns)
    }

    /// Detect tool-specific patterns
    async fn detect_tool_specific_patterns(&self, failure_cases: &[FailureCase]) -> Result<Vec<FailurePattern>> {
        let mut patterns = Vec::new();

        // Group by tool for analysis
        let mut tool_groups: HashMap<String, Vec<&FailureCase>> = HashMap::new();
        for case in failure_cases {
            tool_groups.entry(case.tool_name.clone()).or_default().push(case);
        }

        for (tool_name, tool_cases) in tool_groups {
            if tool_cases.len() < 3 {
                continue;
            }

            // Analyze failure type distribution for this tool
            let mut failure_type_counts: HashMap<FailureType, usize> = HashMap::new();
            for case in &tool_cases {
                *failure_type_counts.entry(case.failure_type.clone()).or_insert(0) += 1;
            }

            // Detect dominant failure types
            let total_failures = tool_cases.len();
            for (failure_type, count) in failure_type_counts {
                let proportion = count as f64 / total_failures as f64;
                
                if proportion > 0.7 && count >= 5 {
                    let pattern = FailurePattern {
                        pattern_id: format!("tool_dominant_failure_{}_{:?}", 
                            tool_name.replace('-', "_"), failure_type),
                        pattern_type: FailurePatternType::BaselineComparisonFailure,
                        occurrence_count: count,
                        average_severity: proportion,
                        confidence_score: self.calculate_confidence(count, 1.0 - proportion),
                        related_failure_ids: tool_cases.iter()
                            .filter(|case| case.failure_type == failure_type)
                            .map(|case| case.id.clone())
                            .collect(),
                        pattern_description: format!(
                            "Tool {} predominantly exhibits {:?} failures ({:.1}% of cases)",
                            tool_name, failure_type, proportion * 100.0
                        ),
                    };
                    patterns.push(pattern);
                }
            }

            // Tool-specific baseline comparison patterns
            let baseline_pattern = self.analyze_tool_baseline_patterns(&tool_name, tool_cases).await?;
            if let Some(pattern) = baseline_pattern {
                patterns.push(pattern);
            }
        }

        Ok(patterns)
    }

    /// Detect contextual patterns (repository characteristics, query types, etc.)
    async fn detect_contextual_patterns(&self, failure_cases: &[FailureCase]) -> Result<Vec<FailurePattern>> {
        let mut patterns = Vec::new();

        // Group by contextual factors
        
        // 1. Repository size patterns
        let size_pattern = self.analyze_repository_size_patterns(failure_cases).await?;
        if let Some(pattern) = size_pattern {
            patterns.push(pattern);
        }

        // 2. AST complexity patterns
        let ast_pattern = self.analyze_ast_complexity_patterns(failure_cases).await?;
        if let Some(pattern) = ast_pattern {
            patterns.push(pattern);
        }

        // 3. Query complexity patterns
        let query_pattern = self.analyze_query_complexity_patterns(failure_cases).await?;
        if let Some(pattern) = query_pattern {
            patterns.push(pattern);
        }

        // 4. Language-specific patterns
        let language_patterns = self.analyze_language_specific_patterns(failure_cases).await?;
        patterns.extend(language_patterns);

        Ok(patterns)
    }

    /// Detect edge case clustering patterns
    async fn detect_edge_case_patterns(&self, failure_cases: &[FailureCase]) -> Result<Vec<FailurePattern>> {
        let mut patterns = Vec::new();

        // Look for clusters of failures with similar characteristics
        let edge_case_failures: Vec<&FailureCase> = failure_cases.iter()
            .filter(|case| matches!(case.failure_type, FailureType::EdgeCaseFailure))
            .collect();

        if edge_case_failures.len() < 3 {
            return Ok(patterns);
        }

        // Cluster by similar contextual characteristics
        let clusters = self.cluster_similar_failures(&edge_case_failures).await?;

        for (cluster_id, cluster_cases) in clusters.iter().enumerate() {
            if cluster_cases.len() >= 3 {
                // Calculate cluster characteristics
                let avg_performance_ratio = cluster_cases.iter()
                    .map(|case| case.performance_metrics.performance_ratio)
                    .sum::<f64>() / cluster_cases.len() as f64;

                let pattern = FailurePattern {
                    pattern_id: format!("edge_case_cluster_{}", cluster_id),
                    pattern_type: FailurePatternType::EdgeCaseCluster,
                    occurrence_count: cluster_cases.len(),
                    average_severity: avg_performance_ratio,
                    confidence_score: self.calculate_cluster_confidence(cluster_cases),
                    related_failure_ids: cluster_cases.iter().map(|case| case.id.clone()).collect(),
                    pattern_description: format!(
                        "Edge case cluster with {} similar failures, average degradation {:.2}x",
                        cluster_cases.len(), avg_performance_ratio
                    ),
                };
                patterns.push(pattern);
            }
        }

        Ok(patterns)
    }

    /// Calculate pattern correlations
    async fn calculate_pattern_correlations(
        &self,
        patterns: &[FailurePattern],
        failure_cases: &[FailureCase],
    ) -> Result<HashMap<String, f64>> {
        let mut correlations = HashMap::new();

        // Create pattern co-occurrence matrix
        let mut pattern_case_matrix: HashMap<String, HashSet<String>> = HashMap::new();
        for pattern in patterns {
            pattern_case_matrix.insert(pattern.pattern_id.clone(), 
                pattern.related_failure_ids.iter().cloned().collect());
        }

        // Calculate pairwise correlations
        for (i, pattern1) in patterns.iter().enumerate() {
            for pattern2 in patterns.iter().skip(i + 1) {
                let cases1 = &pattern_case_matrix[&pattern1.pattern_id];
                let cases2 = &pattern_case_matrix[&pattern2.pattern_id];
                
                let intersection = cases1.intersection(cases2).count() as f64;
                let union = cases1.union(cases2).count() as f64;
                
                let jaccard_similarity = if union > 0.0 { intersection / union } else { 0.0 };
                
                let correlation_key = format!("{}_{}", pattern1.pattern_id, pattern2.pattern_id);
                correlations.insert(correlation_key, jaccard_similarity);
            }
        }

        Ok(correlations)
    }

    /// Analyze temporal trends in failures
    async fn analyze_temporal_trends(&self, failure_cases: &[FailureCase]) -> Result<Vec<TemporalTrend>> {
        let mut trends = Vec::new();

        // Group failures by type and create time series
        let mut failure_type_timeseries: HashMap<FailureType, BTreeMap<SystemTime, usize>> = HashMap::new();

        for case in failure_cases {
            // Round timestamp to nearest hour for aggregation
            let rounded_time = self.round_to_hour(case.timestamp);
            *failure_type_timeseries
                .entry(case.failure_type.clone())
                .or_default()
                .entry(rounded_time)
                .or_insert(0) += 1;
        }

        // Analyze trends for each failure type
        for (failure_type, timeseries) in failure_type_timeseries {
            if timeseries.len() < 3 {
                continue; // Need at least 3 time points
            }

            let time_series: Vec<(SystemTime, usize)> = timeseries.into_iter().collect();
            let trend_direction = self.calculate_trend_direction(&time_series);
            let trend_strength = self.calculate_trend_strength(&time_series);

            let trend = TemporalTrend {
                pattern_type: match failure_type {
                    FailureType::PerformanceGap => FailurePatternType::PerformanceBottleneck,
                    FailureType::AccuracyGap => FailurePatternType::AccuracyRegression,
                    FailureType::MemoryInefficiency => FailurePatternType::MemoryInefficiency,
                    _ => FailurePatternType::BaselineComparisonFailure,
                },
                time_series,
                trend_direction,
                trend_strength,
            };

            trends.push(trend);
        }

        Ok(trends)
    }

    // Helper methods for pattern analysis

    fn calculate_confidence(&self, sample_size: usize, variability: f64) -> f64 {
        // Higher confidence for larger samples and lower variability
        let size_factor = (sample_size as f64).ln() / 10.0; // Log scaling
        let variability_factor = 1.0 - variability.min(1.0); // Lower variability = higher confidence
        (size_factor + variability_factor).min(1.0).max(0.0)
    }

    fn calculate_complexity_performance_correlation(&self, cases: &[&FailureCase]) -> Result<f64> {
        let complexities: Vec<f64> = cases.iter()
            .map(|case| case.contextual_info.query_complexity.complexity_score)
            .collect();
        
        let performance_ratios: Vec<f64> = cases.iter()
            .map(|case| case.performance_metrics.performance_ratio)
            .collect();

        self.calculate_correlation(&complexities, &performance_ratios)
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

    async fn analyze_cross_tool_performance_patterns(&self, failure_cases: &[FailureCase]) -> Result<Option<FailurePattern>> {
        // Look for patterns that affect multiple tools similarly
        let perf_cases: Vec<&FailureCase> = failure_cases.iter()
            .filter(|case| matches!(case.failure_type, FailureType::PerformanceGap))
            .collect();

        if perf_cases.len() < 10 {
            return Ok(None);
        }

        // Check if all tools have similar degradation patterns
        let mut tool_degradations: HashMap<String, Vec<f64>> = HashMap::new();
        for case in perf_cases {
            tool_degradations.entry(case.tool_name.clone())
                .or_default()
                .push(case.performance_metrics.performance_ratio);
        }

        let tool_means: HashMap<String, f64> = tool_degradations.iter()
            .map(|(tool, ratios)| {
                let mean = ratios.iter().sum::<f64>() / ratios.len() as f64;
                (tool.clone(), mean)
            })
            .collect();

        // Check if all tools show similar degradation (within 20% of each other)
        let mean_degradations: Vec<f64> = tool_means.values().cloned().collect();
        let overall_mean = mean_degradations.iter().sum::<f64>() / mean_degradations.len() as f64;
        let max_deviation = mean_degradations.iter()
            .map(|&x| (x - overall_mean).abs() / overall_mean)
            .fold(0.0, f64::max);

        if max_deviation < 0.2 && overall_mean > 2.0 && tool_means.len() >= 3 {
            // All tools show similar degradation - likely systemic issue
            return Ok(Some(FailurePattern {
                pattern_id: "systemic_performance_degradation".to_string(),
                pattern_type: FailurePatternType::PerformanceBottleneck,
                occurrence_count: perf_cases.len(),
                average_severity: overall_mean,
                confidence_score: 1.0 - max_deviation,
                related_failure_ids: perf_cases.iter().map(|case| case.id.clone()).collect(),
                pattern_description: format!(
                    "Systemic performance degradation affecting {} tools (avg {:.2}x slower)",
                    tool_means.len(), overall_mean
                ),
            }));
        }

        Ok(None)
    }

    async fn analyze_temporal_accuracy_degradation(&self, cases: &[&FailureCase]) -> Result<Option<FailurePattern>> {
        if cases.len() < 5 {
            return Ok(None);
        }

        // Sort cases by timestamp
        let mut sorted_cases = cases.clone();
        sorted_cases.sort_by_key(|case| case.timestamp);

        // Calculate moving average of quality scores
        let quality_scores: Vec<f64> = sorted_cases.iter()
            .map(|case| case.performance_metrics.quality_score)
            .collect();

        // Simple linear trend detection
        let n = quality_scores.len() as f64;
        let sum_x: f64 = (0..quality_scores.len()).map(|i| i as f64).sum();
        let sum_y: f64 = quality_scores.iter().sum();
        let sum_xy: f64 = quality_scores.iter().enumerate()
            .map(|(i, &y)| i as f64 * y)
            .sum();
        let sum_x2: f64 = (0..quality_scores.len()).map(|i| (i as f64).powi(2)).sum();

        let slope = (n * sum_xy - sum_x * sum_y) / (n * sum_x2 - sum_x * sum_x);

        if slope < -0.05 { // Decreasing trend
            return Ok(Some(FailurePattern {
                pattern_id: "temporal_accuracy_degradation".to_string(),
                pattern_type: FailurePatternType::AccuracyRegression,
                occurrence_count: cases.len(),
                average_severity: -slope,
                confidence_score: slope.abs().min(1.0),
                related_failure_ids: cases.iter().map(|case| case.id.clone()).collect(),
                pattern_description: format!(
                    "Accuracy degrading over time: slope = {:.4} quality points per case",
                    slope
                ),
            }));
        }

        Ok(None)
    }

    async fn detect_memory_leak_pattern(&self, tool_cases: &[&FailureCase]) -> Result<Option<FailurePattern>> {
        if tool_cases.len() < 5 {
            return Ok(None);
        }

        // Sort by timestamp
        let mut sorted_cases = tool_cases.clone();
        sorted_cases.sort_by_key(|case| case.timestamp);

        // Check for increasing memory usage trend
        let memory_values: Vec<f64> = sorted_cases.iter()
            .map(|case| case.performance_metrics.memory_usage as f64)
            .collect();

        // Calculate correlation with time (position in sequence)
        let time_sequence: Vec<f64> = (0..memory_values.len()).map(|i| i as f64).collect();
        let correlation = self.calculate_correlation(&time_sequence, &memory_values)?;

        if correlation > 0.7 { // Strong positive correlation with time
            let tool_name = &sorted_cases[0].tool_name;
            return Ok(Some(FailurePattern {
                pattern_id: format!("memory_leak_{}", tool_name.replace('-', "_")),
                pattern_type: FailurePatternType::MemoryInefficiency,
                occurrence_count: tool_cases.len(),
                average_severity: correlation,
                confidence_score: correlation,
                related_failure_ids: tool_cases.iter().map(|case| case.id.clone()).collect(),
                pattern_description: format!(
                    "Potential memory leak in {}: memory usage increases over time (r = {:.3})",
                    tool_name, correlation
                ),
            }));
        }

        Ok(None)
    }

    async fn analyze_tool_baseline_patterns(&self, tool_name: &str, tool_cases: &[&FailureCase]) -> Result<Option<FailurePattern>> {
        // Analyze which baselines this tool consistently underperforms against
        let mut baseline_failures: HashMap<String, usize> = HashMap::new();
        let mut total_comparisons = 0;

        for case in tool_cases {
            if let Some(baseline) = &case.baseline_tool {
                *baseline_failures.entry(baseline.clone()).or_insert(0) += 1;
                total_comparisons += 1;
            }
        }

        if total_comparisons < 3 {
            return Ok(None);
        }

        // Find the most problematic baseline
        let (worst_baseline, failure_count) = baseline_failures.iter()
            .max_by_key(|(_, &count)| count)
            .map(|(baseline, &count)| (baseline.clone(), count))
            .unwrap_or_default();

        let failure_rate = failure_count as f64 / total_comparisons as f64;

        if failure_rate > 0.6 && failure_count >= 3 {
            return Ok(Some(FailurePattern {
                pattern_id: format!("baseline_specific_{}_{}", 
                    tool_name.replace('-', "_"), 
                    worst_baseline.replace('-', "_")),
                pattern_type: FailurePatternType::BaselineComparisonFailure,
                occurrence_count: failure_count,
                average_severity: failure_rate,
                confidence_score: self.calculate_confidence(failure_count, 1.0 - failure_rate),
                related_failure_ids: tool_cases.iter()
                    .filter(|case| case.baseline_tool.as_ref() == Some(&worst_baseline))
                    .map(|case| case.id.clone())
                    .collect(),
                pattern_description: format!(
                    "Tool {} consistently underperforms against {} ({:.1}% failure rate)",
                    tool_name, worst_baseline, failure_rate * 100.0
                ),
            }));
        }

        Ok(None)
    }

    // Placeholder implementations for additional pattern analysis methods
    async fn analyze_repository_size_patterns(&self, _failure_cases: &[FailureCase]) -> Result<Option<FailurePattern>> {
        // Implementation would analyze correlation between repo size and failures
        Ok(None)
    }

    async fn analyze_ast_complexity_patterns(&self, _failure_cases: &[FailureCase]) -> Result<Option<FailurePattern>> {
        // Implementation would analyze AST complexity correlation with failures
        Ok(None)
    }

    async fn analyze_query_complexity_patterns(&self, _failure_cases: &[FailureCase]) -> Result<Option<FailurePattern>> {
        // Implementation would analyze query complexity patterns
        Ok(None)
    }

    async fn analyze_language_specific_patterns(&self, _failure_cases: &[FailureCase]) -> Result<Vec<FailurePattern>> {
        // Implementation would analyze language-specific failure patterns
        Ok(vec![])
    }

    async fn cluster_similar_failures(&self, _failures: &[&FailureCase]) -> Result<Vec<Vec<&FailureCase>>> {
        // Implementation would cluster failures by similarity
        Ok(vec![])
    }

    fn calculate_cluster_confidence(&self, _cluster_cases: &[&FailureCase]) -> f64 {
        // Implementation would calculate confidence score for clusters
        0.8
    }

    fn round_to_hour(&self, timestamp: SystemTime) -> SystemTime {
        let duration = timestamp.duration_since(SystemTime::UNIX_EPOCH).unwrap_or_default();
        let hours = duration.as_secs() / 3600;
        SystemTime::UNIX_EPOCH + Duration::from_secs(hours * 3600)
    }

    fn calculate_trend_direction(&self, time_series: &[(SystemTime, usize)]) -> TrendDirection {
        if time_series.len() < 2 {
            return TrendDirection::Stable;
        }

        let first_half_avg = time_series[..time_series.len()/2].iter()
            .map(|(_, count)| *count as f64)
            .sum::<f64>() / (time_series.len()/2) as f64;

        let second_half_avg = time_series[time_series.len()/2..].iter()
            .map(|(_, count)| *count as f64)
            .sum::<f64>() / (time_series.len() - time_series.len()/2) as f64;

        let change_ratio = (second_half_avg - first_half_avg) / first_half_avg.max(1.0);

        if change_ratio > 0.2 {
            TrendDirection::Degrading
        } else if change_ratio < -0.2 {
            TrendDirection::Improving
        } else if change_ratio.abs() < 0.1 {
            TrendDirection::Stable
        } else {
            TrendDirection::Volatile
        }
    }

    fn calculate_trend_strength(&self, time_series: &[(SystemTime, usize)]) -> f64 {
        if time_series.len() < 3 {
            return 0.0;
        }

        // Calculate coefficient of variation as a measure of trend strength
        let values: Vec<f64> = time_series.iter().map(|(_, count)| *count as f64).collect();
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let variance = values.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / values.len() as f64;
        let std_dev = variance.sqrt();

        if mean == 0.0 {
            0.0
        } else {
            (std_dev / mean).min(1.0) // Normalize to 0-1 range
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_pattern_detection() {
        let pattern_detector = PatternDetector::new();
        
        // Create mock failure cases for testing
        let failure_cases = vec![
            create_mock_failure_case("sripgrep", FailureType::PerformanceGap, 3.0, 0.8),
            create_mock_failure_case("sripgrep", FailureType::PerformanceGap, 2.8, 0.7),
            create_mock_failure_case("sripgrep", FailureType::PerformanceGap, 3.2, 0.75),
            create_mock_failure_case("scontext", FailureType::AccuracyGap, 1.5, 0.4),
            create_mock_failure_case("scontext", FailureType::AccuracyGap, 1.3, 0.45),
        ];

        let analysis = pattern_detector.analyze_patterns(&failure_cases).await.unwrap();
        
        assert!(analysis.detected_patterns.len() > 0);
        
        // Check for performance bottleneck pattern
        let perf_pattern = analysis.detected_patterns.iter()
            .find(|p| matches!(p.pattern_type, FailurePatternType::PerformanceBottleneck));
        assert!(perf_pattern.is_some());
    }

    #[test]
    fn test_correlation_calculation() {
        let pattern_detector = PatternDetector::new();
        
        let x = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let y = vec![2.0, 4.0, 6.0, 8.0, 10.0];
        
        let correlation = pattern_detector.calculate_correlation(&x, &y).unwrap();
        assert!((correlation - 1.0).abs() < 0.001); // Perfect positive correlation
        
        let y_negative = vec![10.0, 8.0, 6.0, 4.0, 2.0];
        let correlation_neg = pattern_detector.calculate_correlation(&x, &y_negative).unwrap();
        assert!((correlation_neg + 1.0).abs() < 0.001); // Perfect negative correlation
    }

    fn create_mock_failure_case(
        tool_name: &str,
        failure_type: FailureType,
        performance_ratio: f64,
        quality_score: f64,
    ) -> FailureCase {
        FailureCase {
            id: format!("test_{}", rand::random::<u32>()),
            tool_name: tool_name.to_string(),
            failure_type,
            timestamp: SystemTime::now(),
            dataset_name: "test_dataset".to_string(),
            test_case_id: "test_case".to_string(),
            baseline_tool: Some("ripgrep".to_string()),
            performance_metrics: PerformanceMetrics {
                grimoire_execution_time: Duration::from_millis((performance_ratio * 500.0) as u64),
                baseline_execution_time: Duration::from_millis(500),
                performance_ratio,
                memory_usage: 1024,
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
            failure_symptoms: vec![],
            reproduction_info: ReproductionInformation {
                command_line: "".to_string(),
                working_directory: std::path::PathBuf::new(),
                environment_variables: HashMap::new(),
                input_files: vec![],
                expected_output: None,
                actual_output: None,
            },
            annotations: FailureAnnotations::default(),
        }
    }
}