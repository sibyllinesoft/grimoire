//! # CI/CD Integration for Failure Analysis System
//!
//! This module provides comprehensive integration with CI/CD pipelines for continuous
//! failure monitoring, automated analysis, and alert generation. It enables the failure
//! analysis system to be part of the development workflow with regression detection,
//! performance monitoring, and automated optimization recommendations.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{SystemTime, Duration};
use tokio::fs;
use tracing::{info, warn, error};

use crate::failure_analysis::*;
use crate::ValidationReport;

/// CI/CD integration system for failure analysis
pub struct CICDIntegration {
    config: CICDConfig,
    failure_analysis_system: FailureAnalysisSystem,
    alert_system: AlertSystem,
    regression_detector: RegressionDetector,
    performance_monitor: PerformanceMonitor,
}

/// Configuration for CI/CD integration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CICDConfig {
    /// Enable automatic failure analysis on CI runs
    pub enable_auto_analysis: bool,
    /// Enable regression detection
    pub enable_regression_detection: bool,
    /// Enable performance monitoring
    pub enable_performance_monitoring: bool,
    /// Enable automated alerts
    pub enable_alerts: bool,
    /// Threshold for failing CI build on regression
    pub regression_fail_threshold: f64,
    /// Performance degradation threshold for alerts
    pub performance_alert_threshold: f64,
    /// Alert channels configuration
    pub alert_channels: AlertChannels,
    /// Historical data retention period
    pub data_retention_days: u32,
    /// Minimum failure cases to trigger analysis
    pub min_failure_cases_for_analysis: usize,
    /// Paths for CI artifacts
    pub artifact_paths: ArtifactPaths,
}

/// Alert channel configurations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertChannels {
    /// Slack webhook URL for notifications
    pub slack_webhook: Option<String>,
    /// Email configuration
    pub email_config: Option<EmailConfig>,
    /// GitHub issue creation
    pub github_config: Option<GitHubConfig>,
    /// Custom webhook URLs
    pub custom_webhooks: Vec<String>,
}

/// Email alert configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmailConfig {
    pub smtp_server: String,
    pub smtp_port: u16,
    pub username: String,
    pub password: String,
    pub recipients: Vec<String>,
}

/// GitHub integration configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubConfig {
    pub token: String,
    pub repository: String,
    pub auto_create_issues: bool,
    pub issue_labels: Vec<String>,
}

/// CI artifact paths
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactPaths {
    pub validation_reports: PathBuf,
    pub failure_analysis_reports: PathBuf,
    pub performance_metrics: PathBuf,
    pub regression_reports: PathBuf,
    pub alert_logs: PathBuf,
}

impl Default for CICDConfig {
    fn default() -> Self {
        Self {
            enable_auto_analysis: true,
            enable_regression_detection: true,
            enable_performance_monitoring: true,
            enable_alerts: true,
            regression_fail_threshold: 0.15, // 15% regression threshold
            performance_alert_threshold: 2.0, // 2x performance degradation
            alert_channels: AlertChannels {
                slack_webhook: None,
                email_config: None,
                github_config: None,
                custom_webhooks: vec![],
            },
            data_retention_days: 90,
            min_failure_cases_for_analysis: 5,
            artifact_paths: ArtifactPaths {
                validation_reports: PathBuf::from("ci_artifacts/validation_reports"),
                failure_analysis_reports: PathBuf::from("ci_artifacts/failure_analysis"),
                performance_metrics: PathBuf::from("ci_artifacts/performance_metrics"),
                regression_reports: PathBuf::from("ci_artifacts/regression_reports"),
                alert_logs: PathBuf::from("ci_artifacts/alert_logs"),
            },
        }
    }
}

impl CICDIntegration {
    /// Create new CI/CD integration system
    pub async fn new(config: CICDConfig, failure_analysis_config: FailureAnalysisConfig) -> Result<Self> {
        // Ensure artifact directories exist
        for path in [
            &config.artifact_paths.validation_reports,
            &config.artifact_paths.failure_analysis_reports,
            &config.artifact_paths.performance_metrics,
            &config.artifact_paths.regression_reports,
            &config.artifact_paths.alert_logs,
        ] {
            fs::create_dir_all(path).await?;
        }

        let failure_analysis_system = FailureAnalysisSystem::new(failure_analysis_config).await?;
        let alert_system = AlertSystem::new(config.alert_channels.clone());
        let regression_detector = RegressionDetector::new(config.regression_fail_threshold);
        let performance_monitor = PerformanceMonitor::new(config.performance_alert_threshold);

        Ok(Self {
            config,
            failure_analysis_system,
            alert_system,
            regression_detector,
            performance_monitor,
        })
    }

    /// Process validation report in CI/CD pipeline
    pub async fn process_ci_validation_report(
        &mut self,
        validation_report: &ValidationReport,
        build_context: &BuildContext,
    ) -> Result<CIProcessingResult> {
        info!("Processing CI validation report for build: {}", build_context.build_id);

        let mut result = CIProcessingResult {
            build_context: build_context.clone(),
            processing_timestamp: SystemTime::now(),
            failure_analysis_performed: false,
            regression_detected: false,
            performance_alerts_triggered: false,
            ci_should_fail: false,
            artifacts_generated: vec![],
            alerts_sent: vec![],
            recommendations: vec![],
        };

        // 1. Save validation report as CI artifact
        let validation_artifact = self.save_validation_artifact(validation_report, build_context).await?;
        result.artifacts_generated.push(validation_artifact);

        // 2. Perform failure analysis if enabled and sufficient failures exist
        if self.config.enable_auto_analysis {
            let total_failures = validation_report.dataset_results.iter()
                .map(|r| r.total_test_cases - r.successful_cases)
                .sum::<usize>();

            if total_failures >= self.config.min_failure_cases_for_analysis {
                let failure_analysis = self.failure_analysis_system
                    .analyze_validation_report(validation_report)
                    .await?;

                let analysis_artifact = self.save_failure_analysis_artifact(&failure_analysis, build_context).await?;
                result.artifacts_generated.push(analysis_artifact);
                result.failure_analysis_performed = true;

                // Generate recommendations for CI
                result.recommendations = self.generate_ci_recommendations(&failure_analysis).await?;
            }
        }

        // 3. Detect regressions if enabled
        if self.config.enable_regression_detection {
            let regression_analysis = self.regression_detector
                .detect_regressions(validation_report, build_context)
                .await?;

            if regression_analysis.has_significant_regression {
                result.regression_detected = true;
                result.ci_should_fail = regression_analysis.should_fail_build;

                let regression_artifact = self.save_regression_artifact(&regression_analysis, build_context).await?;
                result.artifacts_generated.push(regression_artifact);

                // Send regression alerts
                if self.config.enable_alerts {
                    let alert = self.create_regression_alert(&regression_analysis, build_context).await?;
                    let alert_result = self.alert_system.send_alert(&alert).await?;
                    result.alerts_sent.extend(alert_result);
                }
            }
        }

        // 4. Monitor performance if enabled
        if self.config.enable_performance_monitoring {
            let performance_analysis = self.performance_monitor
                .analyze_performance(validation_report, build_context)
                .await?;

            if performance_analysis.has_performance_alerts {
                result.performance_alerts_triggered = true;

                let performance_artifact = self.save_performance_artifact(&performance_analysis, build_context).await?;
                result.artifacts_generated.push(performance_artifact);

                // Send performance alerts
                if self.config.enable_alerts {
                    for alert_issue in &performance_analysis.alert_issues {
                        let alert = self.create_performance_alert(alert_issue, build_context).await?;
                        let alert_result = self.alert_system.send_alert(&alert).await?;
                        result.alerts_sent.extend(alert_result);
                    }
                }
            }
        }

        // 5. Clean up old artifacts
        self.cleanup_old_artifacts().await?;

        info!("CI processing complete. Should fail: {}, Alerts sent: {}", 
            result.ci_should_fail, result.alerts_sent.len());

        Ok(result)
    }

    /// Generate CI-specific recommendations based on failure analysis
    async fn generate_ci_recommendations(&self, failure_analysis: &FailureAnalysisReport) -> Result<Vec<CIRecommendation>> {
        let mut recommendations = Vec::new();

        // Convert optimization recommendations to CI recommendations
        for opt_rec in &failure_analysis.recommended_optimizations {
            let priority = match opt_rec.priority {
                RecommendationPriority::Critical => CIRecommendationPriority::Critical,
                RecommendationPriority::High => CIRecommendationPriority::High,
                RecommendationPriority::Medium => CIRecommendationPriority::Medium,
                RecommendationPriority::Low => CIRecommendationPriority::Low,
            };

            let ci_rec = CIRecommendation {
                priority,
                category: format!("{:?}", opt_rec.category),
                title: opt_rec.title.clone(),
                description: opt_rec.description.clone(),
                action_items: opt_rec.suggested_actions.clone(),
                estimated_effort: match opt_rec.estimated_impact.development_effort {
                    DevelopmentEffort::Low => "1-2 days".to_string(),
                    DevelopmentEffort::Medium => "1-2 weeks".to_string(),
                    DevelopmentEffort::High => "1-2 months".to_string(),
                    DevelopmentEffort::Epic => "Multi-month effort".to_string(),
                },
                related_tools: self.extract_related_tools(&opt_rec.related_failure_cases),
                blocking_for_ci: priority == CIRecommendationPriority::Critical,
            };

            recommendations.push(ci_rec);
        }

        // Add pattern-based recommendations
        for pattern in &failure_analysis.pattern_analysis.detected_patterns {
            if pattern.confidence_score > 0.8 && pattern.occurrence_count >= 5 {
                let pattern_rec = CIRecommendation {
                    priority: if pattern.average_severity > 5.0 { 
                        CIRecommendationPriority::Critical 
                    } else { 
                        CIRecommendationPriority::High 
                    },
                    category: "Pattern Detection".to_string(),
                    title: format!("Address {} pattern", pattern.pattern_type),
                    description: pattern.pattern_description.clone(),
                    action_items: vec![
                        "Investigate pattern root cause".to_string(),
                        "Implement targeted fixes".to_string(),
                        "Add monitoring for pattern recurrence".to_string(),
                    ],
                    estimated_effort: "1-2 weeks".to_string(),
                    related_tools: vec![failure_analysis.tool_name.clone()],
                    blocking_for_ci: false,
                };

                recommendations.push(pattern_rec);
            }
        }

        // Sort by priority
        recommendations.sort_by_key(|r| r.priority.clone());

        Ok(recommendations)
    }

    /// Save validation report as CI artifact
    async fn save_validation_artifact(
        &self,
        validation_report: &ValidationReport,
        build_context: &BuildContext,
    ) -> Result<PathBuf> {
        let filename = format!("validation_report_{}_{}.json", 
            build_context.build_id, 
            validation_report.validation_timestamp.format("%Y%m%d_%H%M%S"));
        
        let path = self.config.artifact_paths.validation_reports.join(filename);
        
        let json = serde_json::to_string_pretty(validation_report)?;
        fs::write(&path, json).await?;
        
        info!("Saved validation artifact: {:?}", path);
        Ok(path)
    }

    /// Save failure analysis report as CI artifact
    async fn save_failure_analysis_artifact(
        &self,
        failure_analysis: &FailureAnalysisReport,
        build_context: &BuildContext,
    ) -> Result<PathBuf> {
        let filename = format!("failure_analysis_{}_{}.json", 
            build_context.build_id,
            failure_analysis.analysis_timestamp.duration_since(SystemTime::UNIX_EPOCH)?.as_secs());
        
        let path = self.config.artifact_paths.failure_analysis_reports.join(filename);
        
        let json = serde_json::to_string_pretty(failure_analysis)?;
        fs::write(&path, json).await?;
        
        info!("Saved failure analysis artifact: {:?}", path);
        Ok(path)
    }

    /// Save regression analysis as CI artifact
    async fn save_regression_artifact(
        &self,
        regression_analysis: &RegressionAnalysis,
        build_context: &BuildContext,
    ) -> Result<PathBuf> {
        let filename = format!("regression_analysis_{}.json", build_context.build_id);
        let path = self.config.artifact_paths.regression_reports.join(filename);
        
        let json = serde_json::to_string_pretty(regression_analysis)?;
        fs::write(&path, json).await?;
        
        info!("Saved regression artifact: {:?}", path);
        Ok(path)
    }

    /// Save performance analysis as CI artifact
    async fn save_performance_artifact(
        &self,
        performance_analysis: &PerformanceAnalysis,
        build_context: &BuildContext,
    ) -> Result<PathBuf> {
        let filename = format!("performance_analysis_{}.json", build_context.build_id);
        let path = self.config.artifact_paths.performance_metrics.join(filename);
        
        let json = serde_json::to_string_pretty(performance_analysis)?;
        fs::write(&path, json).await?;
        
        info!("Saved performance artifact: {:?}", path);
        Ok(path)
    }

    /// Create regression alert
    async fn create_regression_alert(
        &self,
        regression_analysis: &RegressionAnalysis,
        build_context: &BuildContext,
    ) -> Result<Alert> {
        Ok(Alert {
            alert_type: AlertType::Regression,
            severity: if regression_analysis.should_fail_build { AlertSeverity::Critical } else { AlertSeverity::Warning },
            title: format!("Performance Regression Detected in Build {}", build_context.build_id),
            message: format!(
                "Significant performance regression detected:\n\
                - Affected tools: {}\n\
                - Maximum regression: {:.1}%\n\
                - Build: {} ({})\n\
                - Branch: {}\n\
                - Commit: {}",
                regression_analysis.affected_tools.join(", "),
                regression_analysis.max_regression_percentage * 100.0,
                build_context.build_id,
                build_context.build_number,
                build_context.branch,
                build_context.commit_sha
            ),
            details: regression_analysis.clone(),
            timestamp: SystemTime::now(),
            build_context: build_context.clone(),
            suggested_actions: vec![
                "Review recent changes that might affect performance".to_string(),
                "Run detailed profiling on affected tools".to_string(),
                "Consider reverting recent performance-related changes".to_string(),
                "Check for resource constraints in build environment".to_string(),
            ],
        })
    }

    /// Create performance alert
    async fn create_performance_alert(
        &self,
        alert_issue: &PerformanceAlertIssue,
        build_context: &BuildContext,
    ) -> Result<Alert> {
        Ok(Alert {
            alert_type: AlertType::Performance,
            severity: alert_issue.severity.clone(),
            title: format!("Performance Issue: {}", alert_issue.title),
            message: format!(
                "Performance issue detected in build {}:\n\
                - Tool: {}\n\
                - Issue: {}\n\
                - Metric: {} (threshold: {})\n\
                - Impact: {}",
                build_context.build_id,
                alert_issue.tool_name,
                alert_issue.description,
                alert_issue.actual_value,
                alert_issue.threshold_value,
                alert_issue.impact_description
            ),
            details: alert_issue.clone(),
            timestamp: SystemTime::now(),
            build_context: build_context.clone(),
            suggested_actions: alert_issue.suggested_actions.clone(),
        })
    }

    /// Clean up old artifacts based on retention policy
    async fn cleanup_old_artifacts(&self) -> Result<()> {
        let cutoff_time = SystemTime::now() - Duration::from_secs(self.config.data_retention_days as u64 * 24 * 60 * 60);

        for artifact_dir in [
            &self.config.artifact_paths.validation_reports,
            &self.config.artifact_paths.failure_analysis_reports,
            &self.config.artifact_paths.performance_metrics,
            &self.config.artifact_paths.regression_reports,
            &self.config.artifact_paths.alert_logs,
        ] {
            self.cleanup_directory_by_age(artifact_dir, cutoff_time).await?;
        }

        Ok(())
    }

    /// Clean up files older than cutoff time in directory
    async fn cleanup_directory_by_age(&self, dir: &PathBuf, cutoff_time: SystemTime) -> Result<()> {
        if !dir.exists() {
            return Ok(());
        }

        let mut entries = fs::read_dir(dir).await?;
        let mut cleanup_count = 0;

        while let Some(entry) = entries.next_entry().await? {
            let metadata = entry.metadata().await?;
            if let Ok(created) = metadata.created() {
                if created < cutoff_time {
                    if let Err(e) = fs::remove_file(entry.path()).await {
                        warn!("Failed to remove old artifact {:?}: {}", entry.path(), e);
                    } else {
                        cleanup_count += 1;
                    }
                }
            }
        }

        if cleanup_count > 0 {
            info!("Cleaned up {} old artifacts from {:?}", cleanup_count, dir);
        }

        Ok(())
    }

    /// Extract related tools from failure case IDs
    fn extract_related_tools(&self, failure_case_ids: &[String]) -> Vec<String> {
        // This would be implemented to extract tool names from failure case IDs
        // For now, return a placeholder
        vec!["sripgrep".to_string()]
    }

    /// Generate CI/CD pipeline configuration examples
    pub fn generate_pipeline_configs(&self) -> Result<PipelineConfigs> {
        Ok(PipelineConfigs {
            github_actions: self.generate_github_actions_config()?,
            gitlab_ci: self.generate_gitlab_ci_config()?,
            jenkins: self.generate_jenkins_config()?,
            azure_devops: self.generate_azure_devops_config()?,
        })
    }

    fn generate_github_actions_config(&self) -> Result<String> {
        Ok(r#"
name: Grimoire Failure Analysis

on:
  push:
    branches: [ main, develop ]
  pull_request:
    branches: [ main ]

jobs:
  validation-and-analysis:
    runs-on: ubuntu-latest
    
    steps:
    - uses: actions/checkout@v3
    
    - name: Setup Rust
      uses: actions-rs/toolchain@v1
      with:
        toolchain: stable
    
    - name: Build Grimoire Tools
      run: cargo build --release
    
    - name: Run Validation Framework
      run: |
        cargo test --release --package validation_framework
        ./target/release/validation_runner --config ci_config.toml
    
    - name: Run Failure Analysis
      run: |
        ./target/release/failure_analyzer \
          --validation-report ./ci_artifacts/validation_reports/latest.json \
          --output ./ci_artifacts/failure_analysis/ \
          --ci-mode
    
    - name: Check for Regressions
      run: |
        ./target/release/regression_detector \
          --baseline ./ci_artifacts/baselines/ \
          --current ./ci_artifacts/validation_reports/latest.json \
          --fail-on-regression
    
    - name: Upload Artifacts
      uses: actions/upload-artifact@v3
      with:
        name: grimoire-analysis-artifacts
        path: |
          ci_artifacts/validation_reports/
          ci_artifacts/failure_analysis/
          ci_artifacts/regression_reports/
    
    - name: Post Results to PR
      if: github.event_name == 'pull_request'
      uses: actions/github-script@v6
      with:
        script: |
          const fs = require('fs');
          const path = './ci_artifacts/failure_analysis/latest.json';
          if (fs.existsSync(path)) {
            const analysis = JSON.parse(fs.readFileSync(path, 'utf8'));
            const comment = `## 🔍 Failure Analysis Results
            
            - **Total Failure Cases**: ${analysis.failure_cases.length}
            - **Patterns Detected**: ${analysis.pattern_analysis.detected_patterns.length}
            - **Recommendations**: ${analysis.recommended_optimizations.length}
            
            ${analysis.recommended_optimizations.slice(0, 3).map(r => 
              `### ${r.title}\n${r.description}\n**Priority**: ${r.priority}`
            ).join('\n\n')}
            
            <details>
            <summary>View Full Analysis</summary>
            
            [Download Full Analysis Artifact](${context.payload.pull_request.html_url}/checks)
            </details>`;
            
            github.rest.issues.createComment({
              issue_number: context.issue.number,
              owner: context.repo.owner,
              repo: context.repo.repo,
              body: comment
            });
          }
"#.to_string())
    }

    fn generate_gitlab_ci_config(&self) -> Result<String> {
        Ok(r#"
stages:
  - build
  - validate
  - analyze
  - report

variables:
  CARGO_HOME: $CI_PROJECT_DIR/.cargo

build:
  stage: build
  script:
    - cargo build --release
  artifacts:
    paths:
      - target/release/
    expire_in: 1 hour

validate:
  stage: validate
  script:
    - ./target/release/validation_runner --config ci_config.toml
  artifacts:
    paths:
      - ci_artifacts/validation_reports/
    expire_in: 1 day

failure-analysis:
  stage: analyze
  script:
    - ./target/release/failure_analyzer 
        --validation-report ci_artifacts/validation_reports/latest.json
        --output ci_artifacts/failure_analysis/
        --ci-mode
  artifacts:
    paths:
      - ci_artifacts/failure_analysis/
    expire_in: 1 day
  only:
    - main
    - develop

regression-check:
  stage: analyze
  script:
    - ./target/release/regression_detector
        --baseline ci_artifacts/baselines/
        --current ci_artifacts/validation_reports/latest.json
        --fail-on-regression
  allow_failure: false

report:
  stage: report
  script:
    - ./scripts/generate_ci_report.sh
  artifacts:
    reports:
      junit: ci_artifacts/junit_report.xml
    paths:
      - ci_artifacts/reports/
    expire_in: 7 days
"#.to_string())
    }

    fn generate_jenkins_config(&self) -> Result<String> {
        Ok(r#"
pipeline {
    agent any
    
    environment {
        CARGO_HOME = "${WORKSPACE}/.cargo"
    }
    
    stages {
        stage('Build') {
            steps {
                sh 'cargo build --release'
            }
        }
        
        stage('Validate') {
            steps {
                sh './target/release/validation_runner --config ci_config.toml'
            }
            post {
                always {
                    archiveArtifacts artifacts: 'ci_artifacts/validation_reports/**', fingerprint: true
                }
            }
        }
        
        stage('Failure Analysis') {
            when {
                anyOf {
                    branch 'main'
                    branch 'develop'
                }
            }
            steps {
                sh '''
                    ./target/release/failure_analyzer \
                      --validation-report ci_artifacts/validation_reports/latest.json \
                      --output ci_artifacts/failure_analysis/ \
                      --ci-mode
                '''
            }
            post {
                always {
                    archiveArtifacts artifacts: 'ci_artifacts/failure_analysis/**', fingerprint: true
                }
            }
        }
        
        stage('Regression Check') {
            steps {
                sh '''
                    ./target/release/regression_detector \
                      --baseline ci_artifacts/baselines/ \
                      --current ci_artifacts/validation_reports/latest.json \
                      --fail-on-regression
                '''
            }
        }
        
        stage('Report') {
            steps {
                sh './scripts/generate_ci_report.sh'
                publishHTML([
                    allowMissing: false,
                    alwaysLinkToLastBuild: true,
                    keepAll: true,
                    reportDir: 'ci_artifacts/reports/',
                    reportFiles: 'index.html',
                    reportName: 'Grimoire Analysis Report'
                ])
            }
        }
    }
    
    post {
        always {
            archiveArtifacts artifacts: 'ci_artifacts/**', fingerprint: true
        }
        failure {
            emailext (
                subject: "Grimoire CI Failed: ${env.JOB_NAME} - ${env.BUILD_NUMBER}",
                body: '''
                    Build failed with failure analysis results.
                    
                    Check the artifacts for detailed analysis:
                    ${BUILD_URL}artifact/ci_artifacts/
                    
                    Build URL: ${BUILD_URL}
                ''',
                recipientProviders: [developers()]
            )
        }
    }
}
"#.to_string())
    }

    fn generate_azure_devops_config(&self) -> Result<String> {
        Ok(r#"
trigger:
- main
- develop

pool:
  vmImage: 'ubuntu-latest'

variables:
  CARGO_HOME: $(Pipeline.Workspace)/.cargo

stages:
- stage: Build
  jobs:
  - job: BuildGrimoire
    steps:
    - task: Cache@2
      inputs:
        key: 'cargo | "$(Agent.OS)" | Cargo.lock'
        restoreKeys: |
          cargo | "$(Agent.OS)"
        path: $(CARGO_HOME)
      displayName: Cache Cargo
    
    - script: cargo build --release
      displayName: 'Build Grimoire Tools'
    
    - publish: target/release/
      artifact: grimoire-binaries

- stage: Validate
  dependsOn: Build
  jobs:
  - job: RunValidation
    steps:
    - download: current
      artifact: grimoire-binaries
    
    - script: |
        chmod +x $(Pipeline.Workspace)/grimoire-binaries/*
        $(Pipeline.Workspace)/grimoire-binaries/validation_runner --config ci_config.toml
      displayName: 'Run Validation Framework'
    
    - publish: ci_artifacts/validation_reports/
      artifact: validation-reports

- stage: Analyze
  dependsOn: Validate
  condition: and(succeeded(), in(variables['Build.SourceBranch'], 'refs/heads/main', 'refs/heads/develop'))
  jobs:
  - job: FailureAnalysis
    steps:
    - download: current
      artifact: grimoire-binaries
    - download: current
      artifact: validation-reports
    
    - script: |
        chmod +x $(Pipeline.Workspace)/grimoire-binaries/*
        $(Pipeline.Workspace)/grimoire-binaries/failure_analyzer \
          --validation-report $(Pipeline.Workspace)/validation-reports/latest.json \
          --output ci_artifacts/failure_analysis/ \
          --ci-mode
      displayName: 'Run Failure Analysis'
    
    - publish: ci_artifacts/failure_analysis/
      artifact: failure-analysis
    
    - task: PublishTestResults@2
      inputs:
        testResultsFormat: 'JUnit'
        testResultsFiles: 'ci_artifacts/junit_report.xml'
        testRunTitle: 'Grimoire Failure Analysis'

- stage: RegressionCheck
  dependsOn: Validate
  jobs:
  - job: CheckRegression
    steps:
    - download: current
      artifact: grimoire-binaries
    - download: current
      artifact: validation-reports
    
    - script: |
        chmod +x $(Pipeline.Workspace)/grimoire-binaries/*
        $(Pipeline.Workspace)/grimoire-binaries/regression_detector \
          --baseline ci_artifacts/baselines/ \
          --current $(Pipeline.Workspace)/validation-reports/latest.json \
          --fail-on-regression
      displayName: 'Check for Regressions'
"#.to_string())
    }
}

// Supporting data structures

/// Build context information for CI/CD integration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildContext {
    pub build_id: String,
    pub build_number: String,
    pub branch: String,
    pub commit_sha: String,
    pub commit_message: String,
    pub author: String,
    pub timestamp: SystemTime,
    pub environment: String,
    pub pull_request_number: Option<String>,
}

/// Result of CI processing
#[derive(Debug, Serialize, Deserialize)]
pub struct CIProcessingResult {
    pub build_context: BuildContext,
    pub processing_timestamp: SystemTime,
    pub failure_analysis_performed: bool,
    pub regression_detected: bool,
    pub performance_alerts_triggered: bool,
    pub ci_should_fail: bool,
    pub artifacts_generated: Vec<PathBuf>,
    pub alerts_sent: Vec<AlertResult>,
    pub recommendations: Vec<CIRecommendation>,
}

/// CI-specific recommendation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CIRecommendation {
    pub priority: CIRecommendationPriority,
    pub category: String,
    pub title: String,
    pub description: String,
    pub action_items: Vec<String>,
    pub estimated_effort: String,
    pub related_tools: Vec<String>,
    pub blocking_for_ci: bool,
}

/// Priority levels for CI recommendations
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CIRecommendationPriority {
    Critical,
    High,
    Medium,
    Low,
}

/// Pipeline configuration examples
#[derive(Debug, Serialize, Deserialize)]
pub struct PipelineConfigs {
    pub github_actions: String,
    pub gitlab_ci: String,
    pub jenkins: String,
    pub azure_devops: String,
}

// Placeholder structs for other components

pub struct AlertSystem {
    channels: AlertChannels,
}

pub struct RegressionDetector {
    threshold: f64,
}

pub struct PerformanceMonitor {
    alert_threshold: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegressionAnalysis {
    pub has_significant_regression: bool,
    pub should_fail_build: bool,
    pub affected_tools: Vec<String>,
    pub max_regression_percentage: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceAnalysis {
    pub has_performance_alerts: bool,
    pub alert_issues: Vec<PerformanceAlertIssue>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceAlertIssue {
    pub tool_name: String,
    pub title: String,
    pub description: String,
    pub severity: AlertSeverity,
    pub actual_value: f64,
    pub threshold_value: f64,
    pub impact_description: String,
    pub suggested_actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    pub alert_type: AlertType,
    pub severity: AlertSeverity,
    pub title: String,
    pub message: String,
    pub details: serde_json::Value,
    pub timestamp: SystemTime,
    pub build_context: BuildContext,
    pub suggested_actions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AlertType {
    Regression,
    Performance,
    FailureSpike,
    SystemIssue,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AlertSeverity {
    Critical,
    Warning,
    Info,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertResult {
    pub channel: String,
    pub success: bool,
    pub message: String,
}

// Implementation stubs for supporting components

impl AlertSystem {
    fn new(channels: AlertChannels) -> Self {
        Self { channels }
    }

    async fn send_alert(&self, alert: &Alert) -> Result<Vec<AlertResult>> {
        let mut results = Vec::new();

        // Slack notification
        if let Some(webhook_url) = &self.channels.slack_webhook {
            let result = self.send_slack_alert(webhook_url, alert).await?;
            results.push(result);
        }

        // Email notification
        if let Some(email_config) = &self.channels.email_config {
            let result = self.send_email_alert(email_config, alert).await?;
            results.push(result);
        }

        // GitHub issue creation
        if let Some(github_config) = &self.channels.github_config {
            if github_config.auto_create_issues {
                let result = self.create_github_issue(github_config, alert).await?;
                results.push(result);
            }
        }

        Ok(results)
    }

    async fn send_slack_alert(&self, _webhook_url: &str, _alert: &Alert) -> Result<AlertResult> {
        // Implementation would send Slack notification
        Ok(AlertResult {
            channel: "slack".to_string(),
            success: true,
            message: "Alert sent to Slack".to_string(),
        })
    }

    async fn send_email_alert(&self, _email_config: &EmailConfig, _alert: &Alert) -> Result<AlertResult> {
        // Implementation would send email
        Ok(AlertResult {
            channel: "email".to_string(),
            success: true,
            message: "Alert sent via email".to_string(),
        })
    }

    async fn create_github_issue(&self, _github_config: &GitHubConfig, _alert: &Alert) -> Result<AlertResult> {
        // Implementation would create GitHub issue
        Ok(AlertResult {
            channel: "github".to_string(),
            success: true,
            message: "GitHub issue created".to_string(),
        })
    }
}

impl RegressionDetector {
    fn new(threshold: f64) -> Self {
        Self { threshold }
    }

    async fn detect_regressions(&self, _validation_report: &ValidationReport, _build_context: &BuildContext) -> Result<RegressionAnalysis> {
        // Implementation would detect performance regressions
        Ok(RegressionAnalysis {
            has_significant_regression: false,
            should_fail_build: false,
            affected_tools: vec![],
            max_regression_percentage: 0.0,
        })
    }
}

impl PerformanceMonitor {
    fn new(alert_threshold: f64) -> Self {
        Self { alert_threshold }
    }

    async fn analyze_performance(&self, _validation_report: &ValidationReport, _build_context: &BuildContext) -> Result<PerformanceAnalysis> {
        // Implementation would analyze performance metrics
        Ok(PerformanceAnalysis {
            has_performance_alerts: false,
            alert_issues: vec![],
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_cicd_integration_creation() {
        let temp_dir = TempDir::new().unwrap();
        let config = CICDConfig {
            artifact_paths: ArtifactPaths {
                validation_reports: temp_dir.path().join("validation"),
                failure_analysis_reports: temp_dir.path().join("analysis"),
                performance_metrics: temp_dir.path().join("performance"),
                regression_reports: temp_dir.path().join("regression"),
                alert_logs: temp_dir.path().join("alerts"),
            },
            ..Default::default()
        };

        let failure_analysis_config = FailureAnalysisConfig {
            failure_store_path: temp_dir.path().join("failures"),
            export_path: temp_dir.path().join("exports"),
            ..Default::default()
        };

        let integration = CICDIntegration::new(config, failure_analysis_config).await;
        assert!(integration.is_ok());
    }

    #[test]
    fn test_pipeline_config_generation() {
        let temp_dir = TempDir::new().unwrap();
        let config = CICDConfig {
            artifact_paths: ArtifactPaths {
                validation_reports: temp_dir.path().join("validation"),
                failure_analysis_reports: temp_dir.path().join("analysis"),
                performance_metrics: temp_dir.path().join("performance"),
                regression_reports: temp_dir.path().join("regression"),
                alert_logs: temp_dir.path().join("alerts"),
            },
            ..Default::default()
        };

        let alert_channels = AlertChannels {
            slack_webhook: None,
            email_config: None,
            github_config: None,
            custom_webhooks: vec![],
        };

        let integration = CICDIntegration {
            config,
            failure_analysis_system: FailureAnalysisSystem {
                config: FailureAnalysisConfig::default(),
                failure_store: FailureDataStore { storage_path: temp_dir.path().to_path_buf() },
                annotator: FailureAnnotator { config: FailureAnalysisConfig::default() },
                pattern_detector: PatternDetector {},
                root_cause_analyzer: RootCauseAnalyzer { enable_auto_hypothesis: true },
                export_manager: DatasetExportManager { export_path: temp_dir.path().to_path_buf() },
            },
            alert_system: AlertSystem::new(alert_channels),
            regression_detector: RegressionDetector::new(0.15),
            performance_monitor: PerformanceMonitor::new(2.0),
        };

        let pipeline_configs = integration.generate_pipeline_configs().unwrap();
        
        assert!(pipeline_configs.github_actions.contains("grimoire"));
        assert!(pipeline_configs.gitlab_ci.contains("failure-analysis"));
        assert!(pipeline_configs.jenkins.contains("Failure Analysis"));
        assert!(pipeline_configs.azure_devops.contains("RunValidation"));
    }
}