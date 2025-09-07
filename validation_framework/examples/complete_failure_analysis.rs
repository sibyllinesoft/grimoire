//! # Complete Failure Analysis System Example
//!
//! This example demonstrates the full capabilities of the Grimoire Failure Analysis System,
//! including validation, failure collection, pattern detection, root cause analysis,
//! and research dataset generation.

use anyhow::Result;
use std::path::PathBuf;
use std::time::SystemTime;
use tokio;

use validation_framework::{
    ValidationFrameworkBuilder,
    FailureAnalysisSystem,
    FailureAnalysisConfig,
    CICDIntegration,
    CICDConfig,
    BuildContext,
};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::init();

    println!("🔬 Grimoire Comprehensive Failure Analysis Example");
    println!("==================================================");

    // 1. Set up validation framework
    println!("\n📊 Setting up Scientific Validation Framework...");
    let mut validation_framework = ValidationFrameworkBuilder::new()
        .with_seed(42)
        .with_min_sample_size(100)
        .with_confidence_level(0.95)
        .build()?;

    // 2. Run validation for all Grimoire tools
    println!("\n🧪 Running validation for Grimoire tools...");
    let tools = vec!["sripgrep", "scontext", "spatch", "simpact", "sgraph"];
    let mut validation_reports = Vec::new();

    for tool in &tools {
        println!("  → Validating {}", tool);
        let report = validation_framework.run_validation(tool).await?;
        
        println!("    ✓ Success rate: {:.1}%", report.statistical_summary.overall_success_rate * 100.0);
        println!("    ✓ Test cases: {}", report.dataset_results.iter().map(|r| r.total_test_cases).sum::<usize>());
        
        validation_reports.push(report);
    }

    // 3. Set up failure analysis system
    println!("\n🔍 Setting up Failure Analysis System...");
    let failure_config = FailureAnalysisConfig {
        failure_store_path: PathBuf::from("./failure_analysis_data"),
        export_path: PathBuf::from("./research_datasets"),
        performance_gap_threshold: 2.0,
        accuracy_gap_threshold: 0.15,
        enable_profiling: true,
        enable_auto_hypothesis: true,
        baseline_tools: vec![
            "ripgrep".to_string(),
            "ag".to_string(), 
            "tree-sitter".to_string(),
        ],
        target_tools: tools.iter().map(|s| s.to_string()).collect(),
        ..Default::default()
    };

    let mut failure_analysis_system = FailureAnalysisSystem::new(failure_config).await?;

    // 4. Analyze each validation report for failures
    println!("\n🚨 Analyzing Failure Cases...");
    let mut all_failure_analyses = Vec::new();

    for (tool, report) in tools.iter().zip(&validation_reports) {
        println!("  → Analyzing failures for {}", tool);
        
        let failure_analysis = failure_analysis_system.analyze_validation_report(report).await?;
        
        println!("    ✓ Failure cases collected: {}", failure_analysis.failure_cases.len());
        println!("    ✓ Patterns detected: {}", failure_analysis.pattern_analysis.detected_patterns.len());
        println!("    ✓ Root cause hypotheses: {}", failure_analysis.root_cause_hypotheses.len());
        
        all_failure_analyses.push((tool.clone(), failure_analysis));
    }

    // 5. Generate comprehensive research datasets
    println!("\n📚 Exporting Research Datasets...");
    
    for (tool, analysis) in &all_failure_analyses {
        let dataset_name = format!("{}_failure_analysis_2024", tool);
        let export_result = failure_analysis_system.export_research_dataset(&dataset_name, None).await?;
        
        println!("  → Dataset exported for {}: {} files", tool, export_result.file_paths.len());
        for path in &export_result.file_paths {
            println!("    - {:?}", path);
        }
    }

    // 6. Cross-tool analysis and insights
    println!("\n🔬 Generating Cross-Tool Analysis...");
    
    let total_failure_cases: usize = all_failure_analyses.iter()
        .map(|(_, analysis)| analysis.failure_cases.len())
        .sum();
    
    let total_patterns: usize = all_failure_analyses.iter()
        .map(|(_, analysis)| analysis.pattern_analysis.detected_patterns.len())
        .sum();

    println!("  ✓ Total failure cases across all tools: {}", total_failure_cases);
    println!("  ✓ Total patterns detected: {}", total_patterns);

    // Analyze common failure types
    let mut failure_type_distribution = std::collections::HashMap::new();
    for (_, analysis) in &all_failure_analyses {
        for failure_case in &analysis.failure_cases {
            *failure_type_distribution.entry(failure_case.failure_type.clone()).or_insert(0) += 1;
        }
    }

    println!("  → Failure Type Distribution:");
    for (failure_type, count) in &failure_type_distribution {
        let percentage = (*count as f64 / total_failure_cases as f64) * 100.0;
        println!("    - {:?}: {} cases ({:.1}%)", failure_type, count, percentage);
    }

    // 7. Generate optimization recommendations
    println!("\n💡 Top Optimization Recommendations:");
    let mut all_recommendations = Vec::new();
    
    for (tool, analysis) in &all_failure_analyses {
        for rec in &analysis.recommended_optimizations {
            all_recommendations.push((tool, rec));
        }
    }

    // Sort by priority and impact
    all_recommendations.sort_by(|(_, a), (_, b)| {
        a.priority.cmp(&b.priority).then_with(|| {
            let a_impact = a.estimated_impact.performance_improvement
                .or(a.estimated_impact.accuracy_improvement)
                .unwrap_or(0.0);
            let b_impact = b.estimated_impact.performance_improvement
                .or(b.estimated_impact.accuracy_improvement)
                .unwrap_or(0.0);
            b_impact.partial_cmp(&a_impact).unwrap_or(std::cmp::Ordering::Equal)
        })
    });

    for (i, (tool, rec)) in all_recommendations.iter().take(5).enumerate() {
        println!("  {}. [{}] {} (Priority: {:?})", i + 1, tool, rec.title, rec.priority);
        println!("     {}", rec.description);
        if let Some(perf_improvement) = rec.estimated_impact.performance_improvement {
            println!("     Expected improvement: {:.1}%", perf_improvement * 100.0);
        }
        println!();
    }

    // 8. Demonstrate CI/CD integration
    println!("\n🚀 Demonstrating CI/CD Integration...");
    
    let cicd_config = CICDConfig::default();
    let mut cicd_integration = CICDIntegration::new(cicd_config, failure_config).await?;

    // Simulate a CI build context
    let build_context = BuildContext {
        build_id: "build-12345".to_string(),
        build_number: "42".to_string(),
        branch: "feature/performance-improvements".to_string(),
        commit_sha: "abc123def456".to_string(),
        commit_message: "Optimize semantic search algorithm".to_string(),
        author: "developer@example.com".to_string(),
        timestamp: SystemTime::now(),
        environment: "ci".to_string(),
        pull_request_number: Some("123".to_string()),
    };

    // Process the first validation report through CI/CD
    if let Some(first_report) = validation_reports.first() {
        let ci_result = cicd_integration.process_ci_validation_report(first_report, &build_context).await?;
        
        println!("  ✓ CI processing completed");
        println!("    - Artifacts generated: {}", ci_result.artifacts_generated.len());
        println!("    - Should fail CI: {}", ci_result.ci_should_fail);
        println!("    - Regression detected: {}", ci_result.regression_detected);
        println!("    - Performance alerts: {}", ci_result.performance_alerts_triggered);
    }

    // 9. Generate sample configurations for different CI systems
    println!("\n⚙️  Generating CI/CD Pipeline Configurations...");
    let pipeline_configs = cicd_integration.generate_pipeline_configs()?;
    
    // Save configurations to files
    let config_dir = PathBuf::from("./ci_configs");
    std::fs::create_dir_all(&config_dir)?;
    
    std::fs::write(config_dir.join("github-actions.yml"), &pipeline_configs.github_actions)?;
    std::fs::write(config_dir.join("gitlab-ci.yml"), &pipeline_configs.gitlab_ci)?;
    std::fs::write(config_dir.join("Jenkinsfile"), &pipeline_configs.jenkins)?;
    std::fs::write(config_dir.join("azure-pipelines.yml"), &pipeline_configs.azure_devops)?;
    
    println!("  ✓ Pipeline configurations saved to ./ci_configs/");

    // 10. Summary and next steps
    println!("\n📈 Analysis Summary:");
    println!("===================");
    println!("• Validated {} Grimoire tools against real-world datasets", tools.len());
    println!("• Collected {} failure cases for research", total_failure_cases);
    println!("• Detected {} systematic patterns", total_patterns);
    println!("• Generated {} actionable recommendations", all_recommendations.len());
    println!("• Exported research datasets in multiple formats");
    println!("• Configured CI/CD integration for continuous monitoring");

    println!("\n🎯 Next Steps for Researchers:");
    println!("• Load datasets using Python/R scripts provided in documentation");
    println!("• Implement recommended optimizations and measure impact");
    println!("• Set up CI/CD integration for continuous failure monitoring");
    println!("• Contribute findings back to the research community");

    println!("\n📁 Generated Artifacts:");
    println!("• Research datasets: ./research_datasets/");
    println!("• Failure analysis data: ./failure_analysis_data/");
    println!("• CI/CD configurations: ./ci_configs/");

    println!("\n✅ Comprehensive failure analysis complete!");

    Ok(())
}

/// Helper function to simulate loading validation report (would read from file in practice)
async fn _load_validation_report(_path: &str) -> Result<validation_framework::ValidationReport> {
    // In a real implementation, this would load a saved validation report
    // For this example, we'll create a mock one
    use validation_framework::{ValidationReport, StatisticalSummary, PerformanceStatistics, StatisticWithCI};
    use std::collections::HashMap;

    Ok(ValidationReport {
        tool_name: "example_tool".to_string(),
        validation_timestamp: chrono::Utc::now(),
        total_validation_time: std::time::Duration::from_secs(300),
        config: validation_framework::ValidationConfig::default(),
        dataset_results: vec![],
        baseline_comparisons: vec![],
        statistical_summary: StatisticalSummary {
            overall_success_rate: 0.85,
            success_rate_confidence_interval: (0.80, 0.90),
            performance_metrics: PerformanceStatistics {
                response_time_ms: StatisticWithCI {
                    mean: 450.0,
                    std_dev: 120.0,
                    confidence_interval: (420.0, 480.0),
                    sample_size: 100,
                    percentile_95: 650.0,
                    percentile_99: 850.0,
                },
                quality_score: StatisticWithCI {
                    mean: 0.82,
                    std_dev: 0.15,
                    confidence_interval: (0.79, 0.85),
                    sample_size: 100,
                    percentile_95: 0.95,
                    percentile_99: 0.98,
                },
                memory_usage_mb: StatisticWithCI {
                    mean: 128.0,
                    std_dev: 32.0,
                    confidence_interval: (120.0, 136.0),
                    sample_size: 100,
                    percentile_95: 180.0,
                    percentile_99: 220.0,
                },
                throughput_qps: StatisticWithCI {
                    mean: 25.0,
                    std_dev: 5.0,
                    confidence_interval: (24.0, 26.0),
                    sample_size: 100,
                    percentile_95: 32.0,
                    percentile_99: 38.0,
                },
            },
            significance_tests: vec![],
            effect_sizes: vec![],
        },
        reproducibility_info: validation_framework::ReproducibilityInfo {
            seed: 42,
            environment_hash: "env_hash_123".to_string(),
            dependency_versions: HashMap::new(),
            dataset_versions: HashMap::new(),
            reproducibility_hash: "repro_hash_456".to_string(),
            validation_metadata: HashMap::new(),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_failure_analysis_workflow() {
        // This would be a comprehensive integration test
        // For now, just test that the main components can be created
        
        let failure_config = FailureAnalysisConfig::default();
        let system = FailureAnalysisSystem::new(failure_config).await;
        assert!(system.is_ok());
    }
}