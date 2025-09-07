//! Statistical validation framework with peer-review ready methodology
//!
//! This module implements rigorous statistical analysis for validation results,
//! including confidence intervals, significance testing, effect size calculations,
//! and bootstrap resampling methods. All methods follow established statistical
//! best practices suitable for academic publication.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use tracing::{info, warn, debug};

/// Statistical analyzer for validation results
pub struct StatisticalAnalyzer {
    config: super::ValidationConfig,
    rng: ChaCha8Rng,
}

impl StatisticalAnalyzer {
    pub fn new(config: super::ValidationConfig) -> Self {
        let rng = ChaCha8Rng::seed_from_u64(config.random_seed);
        Self { config, rng }
    }

    /// Analyze validation results with comprehensive statistical methods
    pub fn analyze_results(&mut self, results: &[super::DatasetValidationResult]) -> Result<StatisticalSummary> {
        info!("Starting comprehensive statistical analysis of validation results");

        // Extract performance metrics across all datasets
        let all_metrics = self.extract_all_metrics(results)?;
        
        // Calculate overall statistics with confidence intervals
        let performance_stats = self.calculate_performance_statistics(&all_metrics)?;
        
        // Run significance tests
        let significance_tests = self.run_significance_tests(&all_metrics)?;
        
        // Calculate effect sizes
        let effect_sizes = self.calculate_effect_sizes(&all_metrics)?;
        
        // Calculate overall success rate with confidence interval
        let (success_rate, success_ci) = self.calculate_success_rate_with_ci(results)?;

        Ok(StatisticalSummary {
            overall_success_rate: success_rate,
            success_rate_confidence_interval: success_ci,
            performance_metrics: performance_stats,
            significance_tests,
            effect_sizes,
        })
    }

    /// Extract all performance metrics for statistical analysis
    fn extract_all_metrics(&self, results: &[super::DatasetValidationResult]) -> Result<PerformanceMetrics> {
        let mut response_times = Vec::new();
        let mut quality_scores = Vec::new();
        let mut memory_usage = Vec::new();
        let mut success_flags = Vec::new();

        for dataset_result in results {
            for test_result in &dataset_result.individual_results {
                response_times.push(test_result.execution_time.as_millis() as f64);
                quality_scores.push(test_result.quality_score);
                memory_usage.push(test_result.memory_usage as f64 / 1_048_576.0); // Convert to MB
                success_flags.push(if test_result.success { 1.0 } else { 0.0 });
            }
        }

        // Validate minimum sample size
        if response_times.len() < self.config.min_sample_size {
            anyhow::bail!(
                "Insufficient sample size: {} < required minimum {}",
                response_times.len(),
                self.config.min_sample_size
            );
        }

        Ok(PerformanceMetrics {
            response_times,
            quality_scores,
            memory_usage,
            success_flags,
        })
    }

    /// Calculate performance statistics with confidence intervals
    fn calculate_performance_statistics(&mut self, metrics: &PerformanceMetrics) -> Result<PerformanceStatistics> {
        Ok(PerformanceStatistics {
            response_time_ms: self.calculate_statistic_with_ci(&metrics.response_times)?,
            quality_score: self.calculate_statistic_with_ci(&metrics.quality_scores)?,
            memory_usage_mb: self.calculate_statistic_with_ci(&metrics.memory_usage)?,
            throughput_qps: self.calculate_throughput_with_ci(&metrics.response_times)?,
        })
    }

    /// Calculate a statistic with confidence interval using bootstrap resampling
    fn calculate_statistic_with_ci(&mut self, data: &[f64]) -> Result<StatisticWithCI> {
        if data.is_empty() {
            anyhow::bail!("Cannot calculate statistics for empty dataset");
        }

        // Basic statistics
        let mean = self.mean(data);
        let std_dev = self.standard_deviation(data, mean);
        let percentile_95 = self.percentile(data, 0.95);
        let percentile_99 = self.percentile(data, 0.99);

        // Bootstrap confidence interval
        let ci = self.bootstrap_confidence_interval(data, |sample| self.mean(sample))?;

        Ok(StatisticWithCI {
            mean,
            std_dev,
            confidence_interval: ci,
            sample_size: data.len(),
            percentile_95,
            percentile_99,
        })
    }

    /// Calculate throughput statistics (inverse of response time)
    fn calculate_throughput_with_ci(&mut self, response_times_ms: &[f64]) -> Result<StatisticWithCI> {
        // Convert response times to throughput (requests per second)
        let throughput: Vec<f64> = response_times_ms
            .iter()
            .map(|&rt_ms| if rt_ms > 0.0 { 1000.0 / rt_ms } else { 0.0 })
            .collect();

        self.calculate_statistic_with_ci(&throughput)
    }

    /// Bootstrap confidence interval calculation
    fn bootstrap_confidence_interval<F>(&mut self, data: &[f64], statistic_fn: F) -> Result<(f64, f64)>
    where
        F: Fn(&[f64]) -> f64,
    {
        let mut bootstrap_statistics = Vec::new();
        
        for _ in 0..self.config.bootstrap_iterations {
            let bootstrap_sample = self.bootstrap_resample(data);
            let statistic = statistic_fn(&bootstrap_sample);
            bootstrap_statistics.push(statistic);
        }

        bootstrap_statistics.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let alpha = 1.0 - self.config.confidence_level;
        let lower_idx = (bootstrap_statistics.len() as f64 * alpha / 2.0) as usize;
        let upper_idx = (bootstrap_statistics.len() as f64 * (1.0 - alpha / 2.0)) as usize;

        let lower_bound = bootstrap_statistics.get(lower_idx).copied().unwrap_or(0.0);
        let upper_bound = bootstrap_statistics.get(upper_idx.min(bootstrap_statistics.len() - 1)).copied().unwrap_or(0.0);

        Ok((lower_bound, upper_bound))
    }

    /// Bootstrap resample with replacement
    fn bootstrap_resample(&mut self, data: &[f64]) -> Vec<f64> {
        let mut sample = Vec::with_capacity(data.len());
        for _ in 0..data.len() {
            let idx = self.rng.gen_range(0..data.len());
            sample.push(data[idx]);
        }
        sample
    }

    /// Calculate success rate with confidence interval
    fn calculate_success_rate_with_ci(&mut self, results: &[super::DatasetValidationResult]) -> Result<(f64, (f64, f64))> {
        let mut total_cases = 0;
        let mut successful_cases = 0;

        for result in results {
            total_cases += result.total_test_cases;
            successful_cases += result.successful_cases;
        }

        if total_cases == 0 {
            return Ok((0.0, (0.0, 0.0)));
        }

        let success_rate = successful_cases as f64 / total_cases as f64;

        // Wilson score interval (better than normal approximation for proportions)
        let confidence_interval = self.wilson_score_interval(successful_cases, total_cases)?;

        Ok((success_rate, confidence_interval))
    }

    /// Wilson score confidence interval for proportions
    fn wilson_score_interval(&self, successes: usize, total: usize) -> Result<(f64, f64)> {
        if total == 0 {
            return Ok((0.0, 0.0));
        }

        let p = successes as f64 / total as f64;
        let n = total as f64;
        
        // Critical value for the given confidence level (assuming normal distribution)
        let z = self.normal_critical_value(self.config.confidence_level);
        
        let denominator = 1.0 + (z * z) / n;
        let center = (p + (z * z) / (2.0 * n)) / denominator;
        let margin = (z / denominator) * ((p * (1.0 - p) / n) + (z * z) / (4.0 * n * n)).sqrt();

        Ok((center - margin, center + margin))
    }

    /// Get critical value from normal distribution
    fn normal_critical_value(&self, confidence_level: f64) -> f64 {
        // Approximate critical values for common confidence levels
        match confidence_level {
            x if (x - 0.90).abs() < 0.01 => 1.645,  // 90% CI
            x if (x - 0.95).abs() < 0.01 => 1.960,  // 95% CI
            x if (x - 0.99).abs() < 0.01 => 2.576,  // 99% CI
            _ => 1.960, // Default to 95% CI
        }
    }

    /// Run significance tests
    fn run_significance_tests(&mut self, metrics: &PerformanceMetrics) -> Result<Vec<SignificanceTest>> {
        let mut tests = Vec::new();

        // Test if success rate is significantly different from random (50%)
        let success_test = self.one_sample_proportion_test(&metrics.success_flags, 0.5)?;
        tests.push(SignificanceTest {
            test_name: "Success Rate vs Random".to_string(),
            test_type: TestType::OneSampleProportion,
            null_hypothesis: "Success rate equals 50% (random performance)".to_string(),
            alternative_hypothesis: "Success rate differs from 50%".to_string(),
            p_value: success_test.p_value,
            is_significant: success_test.p_value < self.config.alpha,
            effect_size: success_test.effect_size,
            sample_size: metrics.success_flags.len(),
        });

        // Test if quality scores are significantly above 0.5 (random quality)
        let quality_test = self.one_sample_t_test(&metrics.quality_scores, 0.5)?;
        tests.push(SignificanceTest {
            test_name: "Quality Score vs Random".to_string(),
            test_type: TestType::OneSampleT,
            null_hypothesis: "Mean quality score equals 0.5".to_string(),
            alternative_hypothesis: "Mean quality score differs from 0.5".to_string(),
            p_value: quality_test.p_value,
            is_significant: quality_test.p_value < self.config.alpha,
            effect_size: quality_test.effect_size,
            sample_size: metrics.quality_scores.len(),
        });

        Ok(tests)
    }

    /// One-sample proportion test
    fn one_sample_proportion_test(&self, data: &[f64], null_proportion: f64) -> Result<TestResult> {
        let n = data.len() as f64;
        let successes = data.iter().sum::<f64>();
        let p_hat = successes / n;

        // Check if normal approximation is appropriate
        let np = n * null_proportion;
        let n_1_p = n * (1.0 - null_proportion);
        
        if np < 5.0 || n_1_p < 5.0 {
            warn!("Normal approximation may not be appropriate for proportion test (np = {}, n(1-p) = {})", np, n_1_p);
        }

        // Calculate z-statistic
        let standard_error = (null_proportion * (1.0 - null_proportion) / n).sqrt();
        let z = (p_hat - null_proportion) / standard_error;

        // Two-tailed p-value (approximate)
        let p_value = 2.0 * (1.0 - self.standard_normal_cdf(z.abs()));

        // Effect size (Cohen's h for proportions)
        let effect_size = 2.0 * (p_hat.sqrt().asin() - null_proportion.sqrt().asin());

        Ok(TestResult {
            p_value,
            effect_size,
        })
    }

    /// One-sample t-test
    fn one_sample_t_test(&self, data: &[f64], null_mean: f64) -> Result<TestResult> {
        let n = data.len() as f64;
        let sample_mean = self.mean(data);
        let sample_std = self.standard_deviation(data, sample_mean);

        // Calculate t-statistic
        let t = (sample_mean - null_mean) / (sample_std / n.sqrt());

        // Degrees of freedom
        let df = n - 1.0;

        // Approximate p-value using normal distribution (for large samples)
        // For small samples, this would need a proper t-distribution implementation
        let p_value = if df >= 30.0 {
            2.0 * (1.0 - self.standard_normal_cdf(t.abs()))
        } else {
            warn!("Using normal approximation for t-test with df = {}", df);
            2.0 * (1.0 - self.standard_normal_cdf(t.abs()))
        };

        // Effect size (Cohen's d)
        let effect_size = (sample_mean - null_mean) / sample_std;

        Ok(TestResult {
            p_value,
            effect_size,
        })
    }

    /// Standard normal CDF approximation
    fn standard_normal_cdf(&self, x: f64) -> f64 {
        // Abramowitz and Stegun approximation
        let a1 = 0.254829592;
        let a2 = -0.284496736;
        let a3 = 1.421413741;
        let a4 = -1.453152027;
        let a5 = 1.061405429;
        let p = 0.3275911;

        let sign = if x < 0.0 { -1.0 } else { 1.0 };
        let x = x.abs();

        let t = 1.0 / (1.0 + p * x);
        let y = 1.0 - (((((a5 * t + a4) * t) + a3) * t + a2) * t + a1) * t * (-x * x / 2.0).exp();

        0.5 * (1.0 + sign * y)
    }

    /// Calculate effect sizes for practical significance
    fn calculate_effect_sizes(&self, metrics: &PerformanceMetrics) -> Result<Vec<EffectSize>> {
        let mut effect_sizes = Vec::new();

        // Cohen's d for quality scores vs. random (0.5)
        let quality_mean = self.mean(&metrics.quality_scores);
        let quality_std = self.standard_deviation(&metrics.quality_scores, quality_mean);
        let quality_cohens_d = (quality_mean - 0.5) / quality_std;

        effect_sizes.push(EffectSize {
            measure_name: "Quality Score vs Random".to_string(),
            effect_type: EffectSizeType::CohensD,
            value: quality_cohens_d,
            interpretation: self.interpret_cohens_d(quality_cohens_d),
            practical_significance: quality_cohens_d.abs() > 0.5, // Medium effect size threshold
        });

        // Cohen's h for success rate vs. random (50%)
        let success_rate = self.mean(&metrics.success_flags);
        let cohens_h = 2.0 * (success_rate.sqrt().asin() - 0.5_f64.sqrt().asin());

        effect_sizes.push(EffectSize {
            measure_name: "Success Rate vs Random".to_string(),
            effect_type: EffectSizeType::CohensH,
            value: cohens_h,
            interpretation: self.interpret_cohens_h(cohens_h),
            practical_significance: cohens_h.abs() > 0.5,
        });

        Ok(effect_sizes)
    }

    /// Interpret Cohen's d effect size
    fn interpret_cohens_d(&self, d: f64) -> String {
        let abs_d = d.abs();
        match abs_d {
            x if x < 0.2 => "Negligible effect",
            x if x < 0.5 => "Small effect", 
            x if x < 0.8 => "Medium effect",
            _ => "Large effect",
        }.to_string()
    }

    /// Interpret Cohen's h effect size  
    fn interpret_cohens_h(&self, h: f64) -> String {
        let abs_h = h.abs();
        match abs_h {
            x if x < 0.2 => "Negligible difference",
            x if x < 0.5 => "Small difference",
            x if x < 0.8 => "Medium difference", 
            _ => "Large difference",
        }.to_string()
    }

    /// Test statistical significance using permutation test
    pub fn test_significance(&mut self, data: &[f64]) -> Result<bool> {
        if data.is_empty() {
            return Ok(false);
        }

        // Simple one-sample test against zero
        let observed_mean = self.mean(data);
        let mut count_extreme = 0;

        // Permutation test: randomly flip signs
        for _ in 0..self.config.bootstrap_iterations {
            let mut permuted_data = Vec::new();
            for &value in data {
                let sign = if self.rng.gen_bool(0.5) { 1.0 } else { -1.0 };
                permuted_data.push(value * sign);
            }
            
            let permuted_mean = self.mean(&permuted_data);
            if permuted_mean.abs() >= observed_mean.abs() {
                count_extreme += 1;
            }
        }

        let p_value = count_extreme as f64 / self.config.bootstrap_iterations as f64;
        Ok(p_value < self.config.alpha)
    }

    // Basic statistical functions
    fn mean(&self, data: &[f64]) -> f64 {
        if data.is_empty() { 0.0 } else { data.iter().sum::<f64>() / data.len() as f64 }
    }

    fn standard_deviation(&self, data: &[f64], mean: f64) -> f64 {
        if data.len() <= 1 {
            return 0.0;
        }
        
        let variance = data.iter()
            .map(|&x| (x - mean).powi(2))
            .sum::<f64>() / (data.len() - 1) as f64;
        
        variance.sqrt()
    }

    fn percentile(&self, data: &[f64], p: f64) -> f64 {
        if data.is_empty() {
            return 0.0;
        }
        
        let mut sorted_data = data.to_vec();
        sorted_data.sort_by(|a, b| a.partial_cmp(b).unwrap());
        
        let index = (p * (sorted_data.len() - 1) as f64).round() as usize;
        sorted_data[index.min(sorted_data.len() - 1)]
    }

    /// Calculate correlation between two datasets
    pub fn calculate_correlation(&self, data1: &[f64], data2: &[f64]) -> f64 {
        if data1.len() != data2.len() || data1.is_empty() {
            return 0.0;
        }

        let mean1 = self.mean(data1);
        let mean2 = self.mean(data2);

        let mut numerator = 0.0;
        let mut sum_sq1 = 0.0;
        let mut sum_sq2 = 0.0;

        for (x1, x2) in data1.iter().zip(data2.iter()) {
            let diff1 = x1 - mean1;
            let diff2 = x2 - mean2;
            
            numerator += diff1 * diff2;
            sum_sq1 += diff1.powi(2);
            sum_sq2 += diff2.powi(2);
        }

        let denominator = (sum_sq1 * sum_sq2).sqrt();
        if denominator == 0.0 {
            0.0
        } else {
            numerator / denominator
        }
    }
}

/// Performance metrics extracted for statistical analysis
pub struct PerformanceMetrics {
    pub response_times: Vec<f64>,
    pub quality_scores: Vec<f64>, 
    pub memory_usage: Vec<f64>,
    pub success_flags: Vec<f64>,
}

/// Result of a statistical test
pub struct TestResult {
    pub p_value: f64,
    pub effect_size: f64,
}

/// Statistical summary with all analyses
#[derive(Debug, Serialize, Deserialize)]
pub struct StatisticalSummary {
    pub overall_success_rate: f64,
    pub success_rate_confidence_interval: (f64, f64),
    pub performance_metrics: PerformanceStatistics,
    pub significance_tests: Vec<SignificanceTest>,
    pub effect_sizes: Vec<EffectSize>,
}

/// Performance statistics with confidence intervals
#[derive(Debug, Serialize, Deserialize)]
pub struct PerformanceStatistics {
    pub response_time_ms: StatisticWithCI,
    pub quality_score: StatisticWithCI,
    pub memory_usage_mb: StatisticWithCI,
    pub throughput_qps: StatisticWithCI,
}

/// A statistic with confidence interval
#[derive(Debug, Serialize, Deserialize)]
pub struct StatisticWithCI {
    pub mean: f64,
    pub std_dev: f64,
    pub confidence_interval: (f64, f64),
    pub sample_size: usize,
    pub percentile_95: f64,
    pub percentile_99: f64,
}

/// Statistical significance test result
#[derive(Debug, Serialize, Deserialize)]
pub struct SignificanceTest {
    pub test_name: String,
    pub test_type: TestType,
    pub null_hypothesis: String,
    pub alternative_hypothesis: String,
    pub p_value: f64,
    pub is_significant: bool,
    pub effect_size: f64,
    pub sample_size: usize,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum TestType {
    OneSampleT,
    TwoSampleT,
    OneSampleProportion,
    TwoSampleProportion,
    ChiSquare,
    Permutation,
}

/// Effect size calculation
#[derive(Debug, Serialize, Deserialize)]
pub struct EffectSize {
    pub measure_name: String,
    pub effect_type: EffectSizeType,
    pub value: f64,
    pub interpretation: String,
    pub practical_significance: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum EffectSizeType {
    CohensD,    // Standardized mean difference
    CohensH,    // Difference between proportions
    CramerV,    // Association in contingency tables
    Eta,        // Proportion of variance explained
}