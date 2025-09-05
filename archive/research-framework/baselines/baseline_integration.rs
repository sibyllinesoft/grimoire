// Grimoire Research Framework - Baseline Tool Integration
// Fair comparison framework for structure-aware baselines

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use anyhow::{Result, Context};
use tokio::process::Command as AsyncCommand;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaselineConfig {
    pub name: String,
    pub command: String,
    pub timeout_seconds: u64,
    pub fairness_constraints: Vec<String>,
    pub equivalent_queries: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationResult {
    pub baseline_name: String,
    pub query: String,
    pub results: Vec<SearchResult>,
    pub execution_time_ms: u64,
    pub memory_usage_mb: Option<u64>,
    pub success: bool,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub file_path: PathBuf,
    pub line_number: u32,
    pub column: u32,
    pub match_text: String,
    pub context_before: Vec<String>,
    pub context_after: Vec<String>,
    pub confidence_score: Option<f64>,
}

pub struct BaselineIntegrator {
    configs: HashMap<String, BaselineConfig>,
    data_root: PathBuf,
    results_root: PathBuf,
}

impl BaselineIntegrator {
    pub fn new(data_root: PathBuf, results_root: PathBuf) -> Self {
        let mut configs = HashMap::new();
        
        // Comby baseline configuration
        configs.insert("comby".to_string(), BaselineConfig {
            name: "comby".to_string(),
            command: "comby".to_string(),
            timeout_seconds: 300,
            fairness_constraints: vec![
                "equivalent_structural_constraints".to_string(),
                "same_target_repositories".to_string(),
                "identical_evaluation_metrics".to_string(),
            ],
            equivalent_queries: HashMap::new(),
        });
        
        // Tree-sitter baseline configuration
        configs.insert("tree-sitter".to_string(), BaselineConfig {
            name: "tree-sitter".to_string(), 
            command: "node".to_string(),
            timeout_seconds: 300,
            fairness_constraints: vec![
                "same_ast_representation".to_string(),
                "equivalent_structural_queries".to_string(),
                "identical_success_criteria".to_string(),
            ],
            equivalent_queries: HashMap::new(),
        });
        
        // Git apply baseline configuration
        configs.insert("git-apply".to_string(), BaselineConfig {
            name: "git-apply".to_string(),
            command: "git".to_string(),
            timeout_seconds: 60,
            fairness_constraints: vec![
                "same_patch_files".to_string(),
                "equivalent_drift_conditions".to_string(),
                "identical_merge_strategies".to_string(),
            ],
            equivalent_queries: HashMap::new(),
        });
        
        Self {
            configs,
            data_root,
            results_root,
        }
    }
    
    pub async fn run_baseline_comparison(
        &self,
        baseline_name: &str,
        query: &str,
        target_files: &[PathBuf],
    ) -> Result<EvaluationResult> {
        let config = self.configs.get(baseline_name)
            .context(format!("Unknown baseline: {}", baseline_name))?;
            
        let start_time = Instant::now();
        
        match baseline_name {
            "comby" => self.run_comby_baseline(config, query, target_files).await,
            "tree-sitter" => self.run_tree_sitter_baseline(config, query, target_files).await,
            "git-apply" => self.run_git_apply_baseline(config, query, target_files).await,
            _ => anyhow::bail!("Unsupported baseline: {}", baseline_name),
        }
        .map(|mut result| {
            result.execution_time_ms = start_time.elapsed().as_millis() as u64;
            result
        })
    }
    
    async fn run_comby_baseline(
        &self,
        config: &BaselineConfig,
        query: &str,
        target_files: &[PathBuf],
    ) -> Result<EvaluationResult> {
        // Translate Grimoire query to equivalent Comby pattern
        let comby_pattern = self.translate_to_comby_pattern(query)?;
        
        let mut results = Vec::new();
        
        for file_path in target_files {
            let output = AsyncCommand::new(&config.command)
                .args(&[&comby_pattern, "", &file_path.to_string_lossy()])
                .arg("-match-only")
                .arg("-json-lines")
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .output()
                .await
                .context("Failed to execute Comby")?;
            
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout);
                for line in stdout.lines() {
                    if let Ok(match_data) = serde_json::from_str::<serde_json::Value>(line) {
                        let result = SearchResult {
                            file_path: file_path.clone(),
                            line_number: match_data["range"]["start"]["line"].as_u64().unwrap_or(0) as u32,
                            column: match_data["range"]["start"]["column"].as_u64().unwrap_or(0) as u32,
                            match_text: match_data["matched"].as_str().unwrap_or("").to_string(),
                            context_before: vec![], // Comby doesn't provide context by default
                            context_after: vec![],
                            confidence_score: Some(1.0), // Comby matches are exact
                        };
                        results.push(result);
                    }
                }
            }
        }
        
        Ok(EvaluationResult {
            baseline_name: config.name.clone(),
            query: query.to_string(),
            results,
            execution_time_ms: 0, // Set by caller
            memory_usage_mb: None,
            success: true,
            error_message: None,
        })
    }
    
    async fn run_tree_sitter_baseline(
        &self,
        config: &BaselineConfig,
        query: &str,
        target_files: &[PathBuf],
    ) -> Result<EvaluationResult> {
        // Generate equivalent tree-sitter query
        let ts_query = self.translate_to_tree_sitter_query(query)?;
        
        let mut results = Vec::new();
        
        // Execute tree-sitter query via Node.js wrapper
        let output = AsyncCommand::new(&config.command)
            .args(&["../baselines/tree-sitter/query-runner.js"])
            .arg(&ts_query)
            .args(target_files.iter().map(|p| p.to_string_lossy().as_ref()))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
            .context("Failed to execute tree-sitter query")?;
        
        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if let Ok(json_results) = serde_json::from_str::<Vec<serde_json::Value>>(&stdout) {
                for result_data in json_results {
                    let result = SearchResult {
                        file_path: PathBuf::from(result_data["file"].as_str().unwrap_or("")),
                        line_number: result_data["line"].as_u64().unwrap_or(0) as u32,
                        column: result_data["column"].as_u64().unwrap_or(0) as u32,
                        match_text: result_data["text"].as_str().unwrap_or("").to_string(),
                        context_before: vec![],
                        context_after: vec![],
                        confidence_score: Some(0.9), // High confidence for AST matches
                    };
                    results.push(result);
                }
            }
        }
        
        Ok(EvaluationResult {
            baseline_name: config.name.clone(),
            query: query.to_string(),
            results,
            execution_time_ms: 0,
            memory_usage_mb: None,
            success: true,
            error_message: None,
        })
    }
    
    async fn run_git_apply_baseline(
        &self,
        config: &BaselineConfig,
        patch_content: &str,
        target_files: &[PathBuf],
    ) -> Result<EvaluationResult> {
        // For patch application baseline comparison
        let mut results = Vec::new();
        
        for file_path in target_files {
            // Create temporary patch file
            let patch_file = self.results_root.join(format!("temp_patch_{}.patch", 
                chrono::Utc::now().timestamp_millis()));
            std::fs::write(&patch_file, patch_content)
                .context("Failed to write patch file")?;
            
            // Apply patch using git apply --3way
            let output = AsyncCommand::new("git")
                .args(&["apply", "--3way", "--check"])
                .arg(&patch_file)
                .current_dir(file_path.parent().unwrap_or(Path::new(".")))
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .output()
                .await
                .context("Failed to execute git apply")?;
            
            let success = output.status.success();
            
            results.push(SearchResult {
                file_path: file_path.clone(),
                line_number: 1,
                column: 1,
                match_text: if success { "PATCH_APPLIED_SUCCESS".to_string() } else { "PATCH_FAILED".to_string() },
                context_before: vec![],
                context_after: vec![],
                confidence_score: Some(if success { 1.0 } else { 0.0 }),
            });
            
            // Cleanup
            let _ = std::fs::remove_file(patch_file);
        }
        
        Ok(EvaluationResult {
            baseline_name: config.name.clone(),
            query: patch_content.to_string(),
            results,
            execution_time_ms: 0,
            memory_usage_mb: None,
            success: true,
            error_message: None,
        })
    }
    
    fn translate_to_comby_pattern(&self, grimoire_query: &str) -> Result<String> {
        // Translate Grimoire structural patterns to Comby patterns
        // This is a simplified translation - production would need more sophisticated mapping
        
        if grimoire_query.contains("function") && grimoire_query.contains("call") {
            // Function call pattern
            Ok(":[func](:[args])".to_string())
        } else if grimoire_query.contains("class") {
            // Class definition pattern
            Ok("class :[name] { :[body] }".to_string())
        } else if grimoire_query.contains("import") {
            // Import statement pattern
            Ok("import :[module]".to_string())
        } else {
            // Fallback to literal pattern
            Ok(format!(":{}", grimoire_query))
        }
    }
    
    fn translate_to_tree_sitter_query(&self, grimoire_query: &str) -> Result<String> {
        // Translate to tree-sitter query syntax
        // Simplified translation for demonstration
        
        if grimoire_query.contains("function") {
            Ok(r#"(function_declaration name: (identifier) @func-name)"#.to_string())
        } else if grimoire_query.contains("class") {
            Ok(r#"(class_declaration name: (identifier) @class-name)"#.to_string())
        } else if grimoire_query.contains("call") {
            Ok(r#"(call_expression function: (identifier) @func-call)"#.to_string())
        } else {
            Ok(format!(r#"(identifier) @match"#))
        }
    }
    
    pub async fn validate_fairness_constraints(
        &self,
        baseline_name: &str,
        evaluation_results: &[EvaluationResult],
    ) -> Result<bool> {
        let config = self.configs.get(baseline_name)
            .context(format!("Unknown baseline: {}", baseline_name))?;
        
        // Check each fairness constraint
        for constraint in &config.fairness_constraints {
            match constraint.as_str() {
                "equivalent_structural_constraints" => {
                    // Verify that queries target equivalent structural elements
                    if !self.verify_structural_equivalence(evaluation_results).await? {
                        return Ok(false);
                    }
                },
                "same_target_repositories" => {
                    // Verify that all baselines are evaluated on identical datasets
                    if !self.verify_dataset_consistency(evaluation_results).await? {
                        return Ok(false);
                    }
                },
                "identical_evaluation_metrics" => {
                    // Verify that success criteria are equivalent across baselines
                    if !self.verify_metric_consistency(evaluation_results).await? {
                        return Ok(false);
                    }
                },
                _ => {
                    eprintln!("Unknown fairness constraint: {}", constraint);
                }
            }
        }
        
        Ok(true)
    }
    
    async fn verify_structural_equivalence(&self, _results: &[EvaluationResult]) -> Result<bool> {
        // Implementation would verify that structural patterns target equivalent elements
        // across different baseline tools
        Ok(true) // Placeholder
    }
    
    async fn verify_dataset_consistency(&self, _results: &[EvaluationResult]) -> Result<bool> {
        // Implementation would verify that all baselines use identical input datasets
        Ok(true) // Placeholder  
    }
    
    async fn verify_metric_consistency(&self, _results: &[EvaluationResult]) -> Result<bool> {
        // Implementation would verify that success metrics are calculated equivalently
        Ok(true) // Placeholder
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    
    #[tokio::test]
    async fn test_baseline_integrator_creation() {
        let temp_dir = TempDir::new().unwrap();
        let integrator = BaselineIntegrator::new(
            temp_dir.path().to_path_buf(),
            temp_dir.path().to_path_buf(),
        );
        
        assert!(integrator.configs.contains_key("comby"));
        assert!(integrator.configs.contains_key("tree-sitter"));
        assert!(integrator.configs.contains_key("git-apply"));
    }
    
    #[test]
    fn test_comby_pattern_translation() {
        let temp_dir = TempDir::new().unwrap();
        let integrator = BaselineIntegrator::new(
            temp_dir.path().to_path_buf(),
            temp_dir.path().to_path_buf(),
        );
        
        let pattern = integrator.translate_to_comby_pattern("function call").unwrap();
        assert_eq!(pattern, ":[func](:[args])");
    }
    
    #[test]
    fn test_tree_sitter_query_translation() {
        let temp_dir = TempDir::new().unwrap();
        let integrator = BaselineIntegrator::new(
            temp_dir.path().to_path_buf(),
            temp_dir.path().to_path_buf(),
        );
        
        let query = integrator.translate_to_tree_sitter_query("function").unwrap();
        assert!(query.contains("function_declaration"));
    }
}