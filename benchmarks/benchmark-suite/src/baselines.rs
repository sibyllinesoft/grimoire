//! Baseline tool implementations for benchmarking
//! 
//! This module implements ADR-B004: Baselines include ripgrep, GNU patch, 
//! git apply, and trivial AST-less strategies

use anyhow::{Result, Context};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Instant, Duration};
use tokio::fs;
use tracing::{debug, warn, error, info};

/// Configuration for baseline tool execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaselineConfig {
    /// Timeout for individual tool executions
    pub timeout_ms: u64,
    
    /// Working directory for tool execution
    pub work_dir: PathBuf,
    
    /// Docker container configurations
    pub docker_configs: HashMap<String, DockerConfig>,
    
    /// Path overrides for baseline tools
    pub tool_paths: HashMap<String, PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockerConfig {
    pub image: String,
    pub tag: String,
    pub command_prefix: Vec<String>,
}

/// Result from executing a baseline tool
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaselineResult {
    pub tool_name: String,
    pub task_id: String,
    pub success: bool,
    pub execution_time_ms: u64,
    pub memory_usage_mb: Option<u64>,
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub error_message: Option<String>,
    pub metrics: BaselineMetrics,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BaselineMetrics {
    /// For retrieval tasks
    pub matches_found: Option<usize>,
    pub match_positions: Option<Vec<MatchPosition>>,
    
    /// For patching tasks  
    pub patch_applied: Option<bool>,
    pub chunks_applied: Option<usize>,
    pub chunks_failed: Option<usize>,
    pub fuzz_factor: Option<u32>,
    
    /// For context tasks
    pub lines_extracted: Option<usize>,
    pub bytes_extracted: Option<usize>,
    
    /// Generic metrics
    pub output_size: usize,
    pub command_invocations: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchPosition {
    pub file_path: String,
    pub line_number: u32,
    pub column: u32,
    pub matched_text: String,
}

/// Main baseline execution engine
pub struct BaselineRunner {
    config: BaselineConfig,
}

impl BaselineRunner {
    pub fn new(config: BaselineConfig) -> Self {
        Self { config }
    }
    
    /// Execute ripgrep baseline for retrieval tasks
    pub async fn run_ripgrep(&self, task: &RetrievalTask) -> Result<BaselineResult> {
        let start = Instant::now();
        let task_id = task.id.clone();
        
        debug!("Running ripgrep for task: {}", task_id);
        
        // Prepare ripgrep command
        let rg_path = self.config.tool_paths.get("ripgrep")
            .map(|p| p.as_os_str())
            .unwrap_or_else(|| std::ffi::OsStr::new("rg"));
            
        let mut cmd = Command::new(rg_path);
        
        // Configure ripgrep arguments based on task
        cmd.args(&[
            "--json",           // Machine-readable output
            "--line-number",    // Include line numbers
            "--column",         // Include column numbers
            "--no-heading",     // Don't group by file
            "--color", "never", // No color codes
        ]);
        
        // Add search pattern
        cmd.arg(&task.query);
        
        // Add target paths
        for path in &task.target_paths {
            cmd.arg(path);
        }
        
        // Set working directory
        cmd.current_dir(&self.config.work_dir);
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());
        
        // Execute with timeout
        let output = tokio::time::timeout(
            Duration::from_millis(self.config.timeout_ms),
            tokio::process::Command::from(cmd).output()
        ).await
        .map_err(|_| anyhow::anyhow!("ripgrep execution timed out"))?
        .context("Failed to execute ripgrep")?;
        
        let execution_time = start.elapsed().as_millis() as u64;
        
        // Parse ripgrep JSON output
        let matches = self.parse_ripgrep_output(&output.stdout)?;
        
        let metrics = BaselineMetrics {
            matches_found: Some(matches.len()),
            match_positions: Some(matches),
            output_size: output.stdout.len(),
            command_invocations: 1,
            ..Default::default()
        };
        
        Ok(BaselineResult {
            tool_name: "ripgrep".to_string(),
            task_id,
            success: output.status.success(),
            execution_time_ms: execution_time,
            memory_usage_mb: None, // Would need external monitoring
            exit_code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            error_message: if output.status.success() { None } else { 
                Some("ripgrep failed".to_string()) 
            },
            metrics,
        })
    }
    
    /// Execute GNU patch baseline for patching tasks
    pub async fn run_gnu_patch(&self, task: &PatchingTask) -> Result<BaselineResult> {
        let start = Instant::now();
        let task_id = task.id.clone();
        
        debug!("Running GNU patch for task: {}", task_id);
        
        // Create temporary patch file
        let patch_file = self.config.work_dir.join(format!("{}.patch", task_id));
        fs::write(&patch_file, &task.unified_diff).await?;
        
        // Try different patch strategies with increasing fuzz factors
        let strategies = vec![
            (0, vec!["--dry-run"]),                    // Exact match, dry run first
            (0, vec![]),                               // Exact match, apply
            (1, vec!["--fuzz=1"]),                     // 1 line fuzz
            (2, vec!["--fuzz=2"]),                     // 2 line fuzz
            (3, vec!["--fuzz=3"]),                     // 3 line fuzz
        ];
        
        let patch_path = self.config.tool_paths.get("patch")
            .map(|p| p.as_os_str())
            .unwrap_or_else(|| std::ffi::OsStr::new("patch"));
        
        let mut best_result = None;
        let mut chunks_applied = 0;
        let mut chunks_failed = 0;
        let mut applied_successfully = false;
        
        for (fuzz, extra_args) in strategies {
            let mut cmd = Command::new(patch_path);
            cmd.args(&["-p1", "--verbose", "--batch"]);
            cmd.args(&extra_args);
            cmd.arg("-i").arg(&patch_file);
            
            // Set working directory to target directory
            cmd.current_dir(&task.target_dir);
            cmd.stdout(Stdio::piped());
            cmd.stderr(Stdio::piped());
            
            let output = tokio::time::timeout(
                Duration::from_millis(self.config.timeout_ms),
                tokio::process::Command::from(cmd).output()
            ).await;
            
            if let Ok(Ok(result)) = output {
                let stderr_str = String::from_utf8_lossy(&result.stderr);
                
                // Parse patch output to count chunks
                let (applied, failed) = self.parse_patch_output(&stderr_str);
                chunks_applied = applied;
                chunks_failed = failed;
                
                if result.status.success() && extra_args.is_empty() {
                    // Successful application (not dry-run)
                    applied_successfully = true;
                    best_result = Some((result, fuzz));
                    break;
                } else if result.status.success() && best_result.is_none() {
                    // Successful dry-run
                    best_result = Some((result, fuzz));
                }
            }
        }
        
        // Clean up patch file
        let _ = fs::remove_file(patch_file).await;
        
        let execution_time = start.elapsed().as_millis() as u64;
        
        if let Some((output, fuzz_factor)) = best_result {
            let metrics = BaselineMetrics {
                patch_applied: Some(applied_successfully),
                chunks_applied: Some(chunks_applied),
                chunks_failed: Some(chunks_failed),
                fuzz_factor: Some(fuzz_factor),
                output_size: output.stdout.len(),
                command_invocations: strategies.len() as u32,
                ..Default::default()
            };
            
            Ok(BaselineResult {
                tool_name: "gnu-patch".to_string(),
                task_id,
                success: applied_successfully,
                execution_time_ms: execution_time,
                memory_usage_mb: None,
                exit_code: output.status.code(),
                stdout: String::from_utf8_lossy(&output.stdout).to_string(),
                stderr: String::from_utf8_lossy(&output.stderr).to_string(),
                error_message: if applied_successfully { None } else {
                    Some("Patch application failed".to_string())
                },
                metrics,
            })
        } else {
            Ok(BaselineResult {
                tool_name: "gnu-patch".to_string(),
                task_id,
                success: false,
                execution_time_ms: execution_time,
                memory_usage_mb: None,
                exit_code: Some(1),
                stdout: String::new(),
                stderr: "All patch strategies failed".to_string(),
                error_message: Some("No patch strategy succeeded".to_string()),
                metrics: BaselineMetrics {
                    patch_applied: Some(false),
                    chunks_applied: Some(0),
                    chunks_failed: Some(1),
                    command_invocations: strategies.len() as u32,
                    ..Default::default()
                },
            })
        }
    }
    
    /// Execute git apply baseline for patching tasks
    pub async fn run_git_apply(&self, task: &PatchingTask) -> Result<BaselineResult> {
        let start = Instant::now();
        let task_id = task.id.clone();
        
        debug!("Running git apply for task: {}", task_id);
        
        // Create temporary patch file
        let patch_file = self.config.work_dir.join(format!("{}.patch", task_id));
        fs::write(&patch_file, &task.unified_diff).await?;
        
        let git_path = self.config.tool_paths.get("git")
            .map(|p| p.as_os_str())
            .unwrap_or_else(|| std::ffi::OsStr::new("git"));
        
        // Try git apply strategies
        let strategies = vec![
            (vec!["apply", "--check"], "check-only"),
            (vec!["apply"], "direct-apply"),
            (vec!["apply", "--3way"], "3way-merge"),
            (vec!["apply", "--ignore-space-change"], "ignore-space"),
            (vec!["apply", "--ignore-whitespace"], "ignore-whitespace"),
        ];
        
        let mut best_result = None;
        let mut applied_successfully = false;
        
        for (args, strategy_name) in strategies {
            let mut cmd = Command::new(git_path);
            cmd.args(&args);
            cmd.arg(&patch_file);
            
            cmd.current_dir(&task.target_dir);
            cmd.stdout(Stdio::piped());
            cmd.stderr(Stdio::piped());
            
            let output = tokio::time::timeout(
                Duration::from_millis(self.config.timeout_ms),
                tokio::process::Command::from(cmd).output()
            ).await;
            
            if let Ok(Ok(result)) = output {
                if result.status.success() {
                    if strategy_name != "check-only" {
                        applied_successfully = true;
                    }
                    best_result = Some((result, strategy_name));
                    if applied_successfully {
                        break;
                    }
                } else if best_result.is_none() {
                    best_result = Some((result, strategy_name));
                }
            }
        }
        
        let _ = fs::remove_file(patch_file).await;
        let execution_time = start.elapsed().as_millis() as u64;
        
        if let Some((output, strategy)) = best_result {
            let metrics = BaselineMetrics {
                patch_applied: Some(applied_successfully),
                chunks_applied: if applied_successfully { Some(1) } else { Some(0) },
                chunks_failed: if applied_successfully { Some(0) } else { Some(1) },
                output_size: output.stdout.len(),
                command_invocations: strategies.len() as u32,
                ..Default::default()
            };
            
            Ok(BaselineResult {
                tool_name: format!("git-apply-{}", strategy),
                task_id,
                success: applied_successfully,
                execution_time_ms: execution_time,
                memory_usage_mb: None,
                exit_code: output.status.code(),
                stdout: String::from_utf8_lossy(&output.stdout).to_string(),
                stderr: String::from_utf8_lossy(&output.stderr).to_string(),
                error_message: if applied_successfully { None } else {
                    Some(format!("git apply failed with strategy: {}", strategy))
                },
                metrics,
            })
        } else {
            Ok(BaselineResult {
                tool_name: "git-apply".to_string(),
                task_id,
                success: false,
                execution_time_ms: execution_time,
                memory_usage_mb: None,
                exit_code: Some(1),
                stdout: String::new(),
                stderr: "All git apply strategies failed".to_string(),
                error_message: Some("No git apply strategy succeeded".to_string()),
                metrics: BaselineMetrics {
                    patch_applied: Some(false),
                    command_invocations: strategies.len() as u32,
                    ..Default::default()
                },
            })
        }
    }
    
    /// Execute comby baseline for structural search/replace
    pub async fn run_comby(&self, task: &StructuralTask) -> Result<BaselineResult> {
        let start = Instant::now();
        let task_id = task.id.clone();
        
        debug!("Running comby for task: {}", task_id);
        
        let comby_path = self.config.tool_paths.get("comby")
            .map(|p| p.as_os_str())
            .unwrap_or_else(|| std::ffi::OsStr::new("comby"));
        
        let mut cmd = Command::new(comby_path);
        cmd.args(&[
            &task.match_template,
            &task.rewrite_template,
            "-json-lines",
            "-matcher", &task.language,
        ]);
        
        // Add file filters
        for pattern in &task.file_patterns {
            cmd.arg("-f").arg(pattern);
        }
        
        // Add target directory
        cmd.arg(&task.target_dir);
        
        cmd.current_dir(&self.config.work_dir);
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());
        
        let output = tokio::time::timeout(
            Duration::from_millis(self.config.timeout_ms),
            tokio::process::Command::from(cmd).output()
        ).await
        .map_err(|_| anyhow::anyhow!("comby execution timed out"))?
        .context("Failed to execute comby")?;
        
        let execution_time = start.elapsed().as_millis() as u64;
        
        // Parse comby JSON output
        let matches = self.parse_comby_output(&output.stdout)?;
        
        let metrics = BaselineMetrics {
            matches_found: Some(matches.len()),
            output_size: output.stdout.len(),
            command_invocations: 1,
            ..Default::default()
        };
        
        Ok(BaselineResult {
            tool_name: "comby".to_string(),
            task_id,
            success: output.status.success(),
            execution_time_ms: execution_time,
            memory_usage_mb: None,
            exit_code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            error_message: if output.status.success() { None } else {
                Some("comby failed".to_string())
            },
            metrics,
        })
    }
    
    /// Execute trivial AST-less baseline for comparison
    pub async fn run_trivial_baseline(&self, task: &RetrievalTask) -> Result<BaselineResult> {
        let start = Instant::now();
        let task_id = task.id.clone();
        
        debug!("Running trivial baseline for task: {}", task_id);
        
        // Simple string matching without any intelligence
        let mut matches = Vec::new();
        let query = &task.query;
        
        for target_path in &task.target_paths {
            if let Ok(content) = fs::read_to_string(target_path).await {
                for (line_num, line) in content.lines().enumerate() {
                    if let Some(column) = line.find(query) {
                        matches.push(MatchPosition {
                            file_path: target_path.to_string_lossy().to_string(),
                            line_number: (line_num + 1) as u32,
                            column: column as u32,
                            matched_text: query.clone(),
                        });
                    }
                }
            }
        }
        
        let execution_time = start.elapsed().as_millis() as u64;
        
        let metrics = BaselineMetrics {
            matches_found: Some(matches.len()),
            match_positions: Some(matches),
            output_size: 0,
            command_invocations: 1,
            ..Default::default()
        };
        
        Ok(BaselineResult {
            tool_name: "trivial-string-match".to_string(),
            task_id,
            success: true,
            execution_time_ms: execution_time,
            memory_usage_mb: None,
            exit_code: Some(0),
            stdout: format!("Found {} matches", metrics.matches_found.unwrap()),
            stderr: String::new(),
            error_message: None,
            metrics,
        })
    }
    
    /// Run baseline in Docker container for isolation
    pub async fn run_in_docker(&self, tool_name: &str, task_id: &str, command: Vec<String>) -> Result<BaselineResult> {
        let docker_config = self.config.docker_configs.get(tool_name)
            .ok_or_else(|| anyhow::anyhow!("No Docker config for tool: {}", tool_name))?;
        
        let start = Instant::now();
        
        let mut cmd = Command::new("docker");
        cmd.args(&["run", "--rm"]);
        
        // Mount work directory
        cmd.arg("-v").arg(format!("{}:/workspace", self.config.work_dir.display()));
        cmd.arg("-w").arg("/workspace");
        
        // Set resource limits
        cmd.args(&["--memory=1g", "--cpus=1"]);
        
        // Specify image
        cmd.arg(format!("{}:{}", docker_config.image, docker_config.tag));
        
        // Add command prefix and actual command
        cmd.args(&docker_config.command_prefix);
        cmd.args(&command);
        
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());
        
        let output = tokio::time::timeout(
            Duration::from_millis(self.config.timeout_ms),
            tokio::process::Command::from(cmd).output()
        ).await
        .map_err(|_| anyhow::anyhow!("Docker execution timed out"))?
        .context("Failed to execute Docker container")?;
        
        let execution_time = start.elapsed().as_millis() as u64;
        
        Ok(BaselineResult {
            tool_name: format!("{}-docker", tool_name),
            task_id: task_id.to_string(),
            success: output.status.success(),
            execution_time_ms: execution_time,
            memory_usage_mb: None,
            exit_code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            error_message: if output.status.success() { None } else {
                Some("Docker execution failed".to_string())
            },
            metrics: BaselineMetrics {
                output_size: output.stdout.len(),
                command_invocations: 1,
                ..Default::default()
            },
        })
    }
    
    /// Parse ripgrep JSON output
    fn parse_ripgrep_output(&self, output: &[u8]) -> Result<Vec<MatchPosition>> {
        let mut matches = Vec::new();
        let content = String::from_utf8_lossy(output);
        
        for line in content.lines() {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(line) {
                if json["type"] == "match" {
                    if let (Some(path), Some(line_num), Some(column), Some(text)) = (
                        json["data"]["path"]["text"].as_str(),
                        json["data"]["line_number"].as_u64(),
                        json["data"]["submatches"][0]["start"].as_u64(),
                        json["data"]["lines"]["text"].as_str(),
                    ) {
                        matches.push(MatchPosition {
                            file_path: path.to_string(),
                            line_number: line_num as u32,
                            column: column as u32,
                            matched_text: text.to_string(),
                        });
                    }
                }
            }
        }
        
        Ok(matches)
    }
    
    /// Parse GNU patch output to count successful/failed chunks
    fn parse_patch_output(&self, stderr: &str) -> (usize, usize) {
        let mut applied = 0;
        let mut failed = 0;
        
        for line in stderr.lines() {
            if line.contains("Hunk #") && line.contains("succeeded") {
                applied += 1;
            } else if line.contains("Hunk #") && (line.contains("FAILED") || line.contains("failed")) {
                failed += 1;
            }
        }
        
        (applied, failed)
    }
    
    /// Parse comby JSON output
    fn parse_comby_output(&self, output: &[u8]) -> Result<Vec<MatchPosition>> {
        let mut matches = Vec::new();
        let content = String::from_utf8_lossy(output);
        
        for line in content.lines() {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(line) {
                if let (Some(path), Some(range), Some(text)) = (
                    json["uri"].as_str(),
                    json["range"].as_object(),
                    json["matched"].as_str(),
                ) {
                    let line_num = range.get("start").and_then(|s| s.get("line")).and_then(|l| l.as_u64()).unwrap_or(1);
                    let column = range.get("start").and_then(|s| s.get("column")).and_then(|c| c.as_u64()).unwrap_or(1);
                    
                    matches.push(MatchPosition {
                        file_path: path.to_string(),
                        line_number: line_num as u32,
                        column: column as u32,
                        matched_text: text.to_string(),
                    });
                }
            }
        }
        
        Ok(matches)
    }
}

// Task definition structures for different benchmark types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalTask {
    pub id: String,
    pub query: String,
    pub target_paths: Vec<PathBuf>,
    pub expected_matches: Option<Vec<MatchPosition>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchingTask {
    pub id: String,
    pub unified_diff: String,
    pub target_dir: PathBuf,
    pub preimage_files: Vec<PathBuf>,
    pub expected_success: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructuralTask {
    pub id: String,
    pub match_template: String,
    pub rewrite_template: String,
    pub language: String,
    pub file_patterns: Vec<String>,
    pub target_dir: PathBuf,
}

impl Default for BaselineConfig {
    fn default() -> Self {
        let mut docker_configs = HashMap::new();
        
        // Standard tool Docker configurations
        docker_configs.insert("ripgrep".to_string(), DockerConfig {
            image: "burntsushi/ripgrep".to_string(),
            tag: "latest".to_string(),
            command_prefix: vec!["rg".to_string()],
        });
        
        docker_configs.insert("comby".to_string(), DockerConfig {
            image: "comby/comby".to_string(),
            tag: "latest".to_string(),
            command_prefix: vec!["comby".to_string()],
        });
        
        Self {
            timeout_ms: 10000, // 10 seconds default timeout
            work_dir: PathBuf::from("/tmp/lens-bench"),
            docker_configs,
            tool_paths: HashMap::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    
    #[tokio::test]
    async fn test_baseline_runner_creation() {
        let config = BaselineConfig::default();
        let runner = BaselineRunner::new(config);
        
        // Basic smoke test
        assert!(!runner.config.docker_configs.is_empty());
    }
    
    #[tokio::test]
    async fn test_trivial_baseline() {
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test.txt");
        fs::write(&test_file, "Hello world\nThis is a test\nHello again").await.unwrap();
        
        let mut config = BaselineConfig::default();
        config.work_dir = temp_dir.path().to_path_buf();
        let runner = BaselineRunner::new(config);
        
        let task = RetrievalTask {
            id: "test".to_string(),
            query: "Hello".to_string(),
            target_paths: vec![test_file],
            expected_matches: None,
        };
        
        let result = runner.run_trivial_baseline(&task).await.unwrap();
        assert!(result.success);
        assert_eq!(result.metrics.matches_found, Some(2));
    }
    
    #[test]
    fn test_parse_patch_output() {
        let runner = BaselineRunner::new(BaselineConfig::default());
        
        let output = r#"
        patching file src/main.rs
        Hunk #1 succeeded at 10.
        Hunk #2 FAILED at 20.
        Hunk #3 succeeded at 30 (offset 5 lines).
        "#;
        
        let (applied, failed) = runner.parse_patch_output(output);
        assert_eq!(applied, 2);
        assert_eq!(failed, 1);
    }
}