//! Comprehensive validation example demonstrating the scientific validation framework
//!
//! This example shows how to:
//! 1. Replace mock data with real-world datasets
//! 2. Implement statistical validation with confidence intervals
//! 3. Add reproducibility controls with fixed seeds
//! 4. Create ground truth validation against baseline tools
//! 5. Generate publication-ready validation reports

use anyhow::Result;
use std::path::PathBuf;
use tracing::{info, warn, Level};
use validation_framework::{
    ValidationFrameworkBuilder, ValidationReportAnalyzer,
    ValidationInsights, QualityMetrics
};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .init();

    info!("Starting comprehensive scientific validation");

    // Create validation framework with scientific configuration
    let mut framework = ValidationFrameworkBuilder::new()
        .with_seed(42) // Fixed seed for reproducibility
        .with_min_sample_size(100) // Statistically significant sample size
        .with_confidence_level(0.95) // 95% confidence intervals
        .with_timeout(std::time::Duration::from_secs(300)) // 5 minute timeout per validation
        .with_paths(
            PathBuf::from("validation_framework/ground_truth"),
            PathBuf::from("validation_framework/results")
        )
        .build()?;

    // Tool to validate (replace with actual tool name)
    let tool_name = "sripgrep";

    info!("Validating tool: {}", tool_name);

    // Run comprehensive validation
    let validation_report = framework.run_validation(tool_name).await?;

    // Analyze results
    let insights = ValidationReportAnalyzer::analyze_report(&validation_report);

    // Print comprehensive results
    print_validation_summary(&validation_report, &insights);

    // Generate detailed academic report
    generate_academic_report(&validation_report, &insights).await?;

    // Check publication readiness
    check_publication_readiness(&insights);

    Ok(())
}

/// Print validation summary to console
fn print_validation_summary(report: &validation_framework::ValidationReport, insights: &ValidationInsights) {
    println!("\n🔬 SCIENTIFIC VALIDATION REPORT");
    println!("================================");
    
    println!("\n📊 STATISTICAL SUMMARY");
    println!("Tool: {}", report.tool_name);
    println!("Validation Date: {}", report.validation_timestamp.format("%Y-%m-%d %H:%M:%S UTC"));
    println!("Total Validation Time: {:?}", report.total_validation_time);
    
    // Success rate with confidence interval
    let success_rate = report.statistical_summary.overall_success_rate;
    let ci = report.statistical_summary.success_rate_confidence_interval;
    println!("Success Rate: {:.1}% (95% CI: {:.1}% - {:.1}%)", 
        success_rate * 100.0, ci.0 * 100.0, ci.1 * 100.0);
    
    // Performance metrics
    let perf = &report.statistical_summary.performance_metrics;
    println!("\n⚡ PERFORMANCE METRICS");
    println!("Response Time: {:.0}ms ± {:.0}ms (95% CI: {:.0}ms - {:.0}ms)",
        perf.response_time_ms.mean,
        perf.response_time_ms.std_dev,
        perf.response_time_ms.confidence_interval.0,
        perf.response_time_ms.confidence_interval.1
    );
    println!("P95 Response Time: {:.0}ms", perf.response_time_ms.percentile_95);
    println!("P99 Response Time: {:.0}ms", perf.response_time_ms.percentile_99);
    
    println!("Quality Score: {:.2} ± {:.2} (95% CI: {:.2} - {:.2})",
        perf.quality_score.mean,
        perf.quality_score.std_dev,
        perf.quality_score.confidence_interval.0,
        perf.quality_score.confidence_interval.1
    );
    
    // Dataset results
    println!("\n📚 DATASET VALIDATION RESULTS");
    for dataset_result in &report.dataset_results {
        println!("Dataset: {} - Success Rate: {:.1}% ({}/{} test cases)",
            dataset_result.dataset_name,
            dataset_result.success_rate * 100.0,
            dataset_result.successful_cases,
            dataset_result.total_test_cases
        );
    }
    
    // Statistical significance tests
    println!("\n🧮 STATISTICAL SIGNIFICANCE TESTS");
    for test in &report.statistical_summary.significance_tests {
        let significance = if test.is_significant { "✅ SIGNIFICANT" } else { "❌ NOT SIGNIFICANT" };
        println!("{}: {} (p = {:.4}, effect size = {:.3})",
            test.test_name, significance, test.p_value, test.effect_size);
    }
    
    // Effect sizes
    println!("\n📈 EFFECT SIZES (Practical Significance)");
    for effect in &report.statistical_summary.effect_sizes {
        let practical = if effect.practical_significance { "✅ PRACTICALLY SIGNIFICANT" } else { "❌ NOT PRACTICALLY SIGNIFICANT" };
        println!("{}: {:.3} ({}) - {}",
            effect.measure_name, effect.value, effect.interpretation, practical);
    }
    
    // Baseline comparisons
    println!("\n⚖️  BASELINE COMPARISONS");
    for comparison in &report.baseline_comparisons {
        println!("vs {}: {:.2}x performance (±{:.2}), accuracy correlation: {:.3}",
            comparison.baseline_tool_name,
            comparison.performance_ratio_mean,
            comparison.performance_ratio_std,
            comparison.accuracy_correlation
        );
    }
    
    // Quality metrics
    println!("\n🏆 VALIDATION QUALITY METRICS");
    let quality = &insights.quality_metrics;
    println!("Statistical Power: {:.1}%", quality.statistical_power * 100.0);
    println!("Scenario Coverage: {:.1}%", quality.scenario_coverage * 100.0);
    println!("Dataset Diversity: {:.1}%", quality.dataset_diversity * 100.0);
    println!("Reproducibility Score: {:.1}%", quality.reproducibility_score * 100.0);
    println!("Baseline Coverage: {:.1}%", quality.baseline_coverage * 100.0);
    println!("Overall Quality Score: {:.1}%", quality.overall_score() * 100.0);
    
    // Recommendations
    println!("\n💡 RECOMMENDATIONS");
    for (i, recommendation) in insights.recommendations.iter().enumerate() {
        println!("{}. {}", i + 1, recommendation);
    }
    
    // Reproducibility information
    println!("\n🔄 REPRODUCIBILITY INFORMATION");
    println!("Random Seed: {}", report.reproducibility_info.random_seed);
    println!("Environment: {} {} ({})",
        report.reproducibility_info.environment_info.os_name,
        report.reproducibility_info.environment_info.os_version,
        report.reproducibility_info.environment_info.architecture
    );
    println!("Rust Version: {}", report.reproducibility_info.environment_info.rust_version);
    println!("Reproducibility Hash: {}", 
        &report.reproducibility_info.reproducibility_hash[..16]); // Show first 16 chars
}

/// Generate academic publication-ready report
async fn generate_academic_report(report: &validation_framework::ValidationReport, insights: &ValidationInsights) -> Result<()> {
    let report_content = format!(
        r#"# Scientific Validation Report: {}

## Abstract

This report presents a comprehensive scientific validation of the {} tool using real-world datasets and rigorous statistical methodology. The validation framework implements peer-review ready standards including confidence intervals, significance testing, effect size calculations, and reproducibility controls.

## Methodology

### Datasets
The validation utilized {} real-world datasets:
{}

### Statistical Framework
- Sample Size: {} test cases (minimum required: {})
- Confidence Level: {}%  
- Random Seed: {} (for reproducibility)
- Bootstrap Iterations: {} for confidence interval calculation

### Baseline Comparisons
The tool was compared against {} established baseline tools:
{}

## Results

### Overall Performance
- Success Rate: {:.2}% (95% CI: {:.2}% - {:.2}%)
- Mean Response Time: {:.0}ms ± {:.0}ms
- Mean Quality Score: {:.2} ± {:.2}

### Statistical Significance
{} out of {} statistical tests achieved significance (α = 0.05):
{}

### Effect Sizes
Practical significance assessment (Cohen's conventions):
{}

### Baseline Performance
{}

## Quality Assessment

The validation achieves the following quality metrics:
- Statistical Power: {:.1}%
- Scenario Coverage: {:.1}%
- Dataset Diversity: {:.1}%
- Reproducibility Score: {:.1}%
- Overall Quality Score: {:.1}%

**Publication Standards**: {}

## Reproducibility

This validation is fully reproducible using:
- Fixed Random Seed: {}
- Environment Hash: {}
- Dataset Versions: {} snapshots with integrity verification

## Conclusions

{}

## Limitations

1. Dataset representativeness may not cover all real-world scenarios
2. Baseline tool availability may vary across systems
3. Performance measurements may be affected by system load

## Recommendations

{}

---

*Generated on: {}*
*Validation Framework Version: 1.0.0*
*Tool Validated: {}*
"#,
        report.tool_name,
        report.tool_name,
        report.dataset_results.len(),
        report.dataset_results.iter()
            .map(|d| format!("- {}: {} test cases", d.dataset_name, d.total_test_cases))
            .collect::<Vec<_>>()
            .join("\n"),
        report.dataset_results.iter().map(|d| d.total_test_cases).sum::<usize>(),
        report.config.min_sample_size,
        (report.config.confidence_level * 100.0) as u8,
        report.config.random_seed,
        report.config.bootstrap_iterations,
        report.baseline_comparisons.len(),
        report.baseline_comparisons.iter()
            .map(|b| format!("- {}", b.baseline_tool_name))
            .collect::<Vec<_>>()
            .join("\n"),
        report.statistical_summary.overall_success_rate * 100.0,
        report.statistical_summary.success_rate_confidence_interval.0 * 100.0,
        report.statistical_summary.success_rate_confidence_interval.1 * 100.0,
        report.statistical_summary.performance_metrics.response_time_ms.mean,
        report.statistical_summary.performance_metrics.response_time_ms.std_dev,
        report.statistical_summary.performance_metrics.quality_score.mean,
        report.statistical_summary.performance_metrics.quality_score.std_dev,
        report.statistical_summary.significance_tests.iter().filter(|t| t.is_significant).count(),
        report.statistical_summary.significance_tests.len(),
        report.statistical_summary.significance_tests.iter()
            .map(|t| format!("- {}: p = {:.4} ({})", 
                t.test_name, 
                t.p_value,
                if t.is_significant { "significant" } else { "not significant" }
            ))
            .collect::<Vec<_>>()
            .join("\n"),
        report.statistical_summary.effect_sizes.iter()
            .map(|e| format!("- {}: {:.3} ({})", e.measure_name, e.value, e.interpretation))
            .collect::<Vec<_>>()
            .join("\n"),
        report.baseline_comparisons.iter()
            .map(|c| format!("- vs {}: {:.2}x performance, r = {:.3} accuracy correlation", 
                c.baseline_tool_name, c.performance_ratio_mean, c.accuracy_correlation))
            .collect::<Vec<_>>()
            .join("\n"),
        insights.quality_metrics.statistical_power * 100.0,
        insights.quality_metrics.scenario_coverage * 100.0,
        insights.quality_metrics.dataset_diversity * 100.0,
        insights.quality_metrics.reproducibility_score * 100.0,
        insights.quality_metrics.overall_score() * 100.0,
        if insights.meets_publication_standards { "✅ MEETS STANDARDS" } else { "❌ DOES NOT MEET STANDARDS" },
        report.reproducibility_info.random_seed,
        &report.reproducibility_info.reproducibility_hash[..16],
        report.reproducibility_info.dataset_versions.len(),
        format_conclusions(report, insights),
        insights.recommendations.iter()
            .enumerate()
            .map(|(i, r)| format!("{}. {}", i + 1, r))
            .collect::<Vec<_>>()
            .join("\n"),
        chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC"),
        report.tool_name
    );

    // Save academic report
    let report_filename = format!("validation_report_academic_{}_{}.md", 
        report.tool_name,
        chrono::Utc::now().format("%Y%m%d_%H%M%S")
    );
    
    let report_path = report.config.results_path.join(report_filename);
    tokio::fs::write(&report_path, report_content).await?;
    
    info!("Academic report saved to: {:?}", report_path);
    
    Ok(())
}

/// Format conclusions based on validation results
fn format_conclusions(report: &validation_framework::ValidationReport, insights: &ValidationInsights) -> String {
    let mut conclusions = Vec::new();

    // Performance conclusion
    let avg_time = report.statistical_summary.performance_metrics.response_time_ms.mean;
    if avg_time < 500.0 {
        conclusions.push("The tool demonstrates excellent response time performance (<500ms average).");
    } else if avg_time < 1000.0 {
        conclusions.push("The tool shows good response time performance (<1s average).");
    } else {
        conclusions.push("The tool's response time may require optimization (>1s average).");
    }

    // Accuracy conclusion
    let success_rate = report.statistical_summary.overall_success_rate;
    if success_rate > 0.9 {
        conclusions.push("The tool achieves excellent accuracy with >90% success rate.");
    } else if success_rate > 0.8 {
        conclusions.push("The tool demonstrates good accuracy with >80% success rate.");
    } else {
        conclusions.push("The tool's accuracy may require improvement (<80% success rate).");
    }

    // Statistical significance conclusion
    let significant_tests = report.statistical_summary.significance_tests.iter()
        .filter(|t| t.is_significant)
        .count();
    
    if significant_tests > 0 {
        conclusions.push(format!("Statistical analysis reveals significant improvements in {} key metrics.", significant_tests));
    } else {
        conclusions.push("Statistical analysis does not show significant improvements over baseline expectations.");
    }

    // Publication readiness conclusion
    if insights.meets_publication_standards {
        conclusions.push("The validation meets scientific publication standards for rigor and reproducibility.");
    } else {
        conclusions.push("The validation requires additional work to meet publication standards.");
    }

    conclusions.join(" ")
}

/// Check if validation is ready for publication
fn check_publication_readiness(insights: &ValidationInsights) {
    println!("\n📋 PUBLICATION READINESS CHECK");
    println!("==============================");
    
    let checks = [
        ("Statistical Power ≥ 80%", insights.quality_metrics.statistical_power >= 0.8),
        ("Scenario Coverage ≥ 70%", insights.quality_metrics.scenario_coverage >= 0.7),
        ("Dataset Diversity ≥ 60%", insights.quality_metrics.dataset_diversity >= 0.6),
        ("Reproducibility ≥ 90%", insights.quality_metrics.reproducibility_score >= 0.9),
        ("Baseline Coverage ≥ 50%", insights.quality_metrics.baseline_coverage >= 0.5),
    ];
    
    let mut all_passed = true;
    
    for (check_name, passed) in &checks {
        let status = if *passed { "✅ PASS" } else { "❌ FAIL" };
        println!("{}: {}", check_name, status);
        if !passed {
            all_passed = false;
        }
    }
    
    println!("\nOVERALL PUBLICATION READINESS: {}", 
        if all_passed { "✅ READY FOR PUBLICATION" } else { "❌ NEEDS IMPROVEMENT" });
    
    if !all_passed {
        println!("\nTo improve publication readiness:");
        for (check_name, passed) in &checks {
            if !passed {
                match check_name {
                    name if name.contains("Statistical Power") => {
                        println!("- Increase sample size or improve effect sizes");
                    }
                    name if name.contains("Scenario Coverage") => {
                        println!("- Add more diverse test scenarios and datasets");
                    }
                    name if name.contains("Dataset Diversity") => {
                        println!("- Include additional real-world datasets from different domains");
                    }
                    name if name.contains("Reproducibility") => {
                        println!("- Ensure proper version control and environment documentation");
                    }
                    name if name.contains("Baseline Coverage") => {
                        println!("- Add comparisons with more established tools");
                    }
                    _ => {}
                }
            }
        }
    }
}