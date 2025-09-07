//! Reproducibility control system for scientific validation
//!
//! This module ensures that validation results are fully reproducible,
//! with version control of datasets, fixed random seeds, environment
//! documentation, and comprehensive provenance tracking.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use chrono::{DateTime, Utc};
use sha2::{Sha256, Digest};

/// Reproducibility controller for validation framework
pub struct ReproducibilityController {
    seed: u64,
    environment_info: EnvironmentInfo,
    dataset_versions: HashMap<String, DatasetVersion>,
    execution_log: Vec<ExecutionStep>,
}

impl ReproducibilityController {
    /// Create new reproducibility controller with fixed seed
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            environment_info: EnvironmentInfo::capture(),
            dataset_versions: HashMap::new(),
            execution_log: Vec::new(),
        }
    }

    /// Record dataset version for reproducibility
    pub fn register_dataset_version(&mut self, dataset_name: String, version: DatasetVersion) {
        self.dataset_versions.insert(dataset_name, version);
    }

    /// Log an execution step
    pub fn log_step(&mut self, step: ExecutionStep) {
        self.execution_log.push(step);
    }

    /// Get reproducibility information
    pub fn get_info(&self) -> ReproducibilityInfo {
        ReproducibilityInfo {
            random_seed: self.seed,
            environment_info: self.environment_info.clone(),
            dataset_versions: self.dataset_versions.clone(),
            execution_log: self.execution_log.clone(),
            reproducibility_hash: self.calculate_reproducibility_hash(),
        }
    }

    /// Calculate hash for reproducibility verification
    fn calculate_reproducibility_hash(&self) -> String {
        let mut hasher = Sha256::new();
        
        // Hash seed
        hasher.update(self.seed.to_le_bytes());
        
        // Hash environment info
        hasher.update(serde_json::to_string(&self.environment_info).unwrap_or_default());
        
        // Hash dataset versions
        let mut dataset_keys: Vec<_> = self.dataset_versions.keys().collect();
        dataset_keys.sort();
        for key in dataset_keys {
            if let Some(version) = self.dataset_versions.get(key) {
                hasher.update(key.as_bytes());
                hasher.update(serde_json::to_string(version).unwrap_or_default());
            }
        }
        
        // Hash execution steps
        for step in &self.execution_log {
            hasher.update(serde_json::to_string(step).unwrap_or_default());
        }
        
        format!("{:x}", hasher.finalize())
    }

    /// Validate reproducibility against previous run
    pub fn validate_reproducibility(&self, previous_info: &ReproducibilityInfo) -> ReproducibilityCheck {
        let mut issues = Vec::new();

        // Check seed consistency
        if self.seed != previous_info.random_seed {
            issues.push(ReproducibilityIssue {
                category: IssueCategory::RandomSeed,
                description: format!("Random seed changed: {} -> {}", previous_info.random_seed, self.seed),
                severity: IssueSeverity::Critical,
            });
        }

        // Check environment differences
        let env_issues = self.compare_environments(&previous_info.environment_info);
        issues.extend(env_issues);

        // Check dataset version consistency
        let dataset_issues = self.compare_dataset_versions(&previous_info.dataset_versions);
        issues.extend(dataset_issues);

        let is_reproducible = issues.iter().all(|issue| matches!(issue.severity, IssueSeverity::Warning));

        ReproducibilityCheck {
            is_reproducible,
            issues,
            current_hash: self.calculate_reproducibility_hash(),
            previous_hash: previous_info.reproducibility_hash.clone(),
        }
    }

    /// Compare environment information
    fn compare_environments(&self, previous_env: &EnvironmentInfo) -> Vec<ReproducibilityIssue> {
        let mut issues = Vec::new();

        // Check operating system
        if self.environment_info.os_name != previous_env.os_name {
            issues.push(ReproducibilityIssue {
                category: IssueCategory::Environment,
                description: format!("OS changed: {} -> {}", previous_env.os_name, self.environment_info.os_name),
                severity: IssueSeverity::Major,
            });
        }

        // Check architecture
        if self.environment_info.architecture != previous_env.architecture {
            issues.push(ReproducibilityIssue {
                category: IssueCategory::Environment,
                description: format!("Architecture changed: {} -> {}", previous_env.architecture, self.environment_info.architecture),
                severity: IssueSeverity::Major,
            });
        }

        // Check critical dependencies
        for (dep_name, current_version) in &self.environment_info.dependencies {
            match previous_env.dependencies.get(dep_name) {
                Some(previous_version) => {
                    if current_version != previous_version {
                        let severity = if self.is_critical_dependency(dep_name) {
                            IssueSeverity::Major
                        } else {
                            IssueSeverity::Warning
                        };

                        issues.push(ReproducibilityIssue {
                            category: IssueCategory::Dependencies,
                            description: format!("Dependency {} version changed: {} -> {}", dep_name, previous_version, current_version),
                            severity,
                        });
                    }
                }
                None => {
                    issues.push(ReproducibilityIssue {
                        category: IssueCategory::Dependencies,
                        description: format!("New dependency added: {} v{}", dep_name, current_version),
                        severity: IssueSeverity::Warning,
                    });
                }
            }
        }

        issues
    }

    /// Compare dataset versions
    fn compare_dataset_versions(&self, previous_versions: &HashMap<String, DatasetVersion>) -> Vec<ReproducibilityIssue> {
        let mut issues = Vec::new();

        for (dataset_name, current_version) in &self.dataset_versions {
            match previous_versions.get(dataset_name) {
                Some(previous_version) => {
                    if current_version.content_hash != previous_version.content_hash {
                        issues.push(ReproducibilityIssue {
                            category: IssueCategory::DatasetVersion,
                            description: format!("Dataset {} content changed (hash: {} -> {})", 
                                dataset_name, previous_version.content_hash, current_version.content_hash),
                            severity: IssueSeverity::Critical,
                        });
                    }
                    if current_version.version != previous_version.version {
                        issues.push(ReproducibilityIssue {
                            category: IssueCategory::DatasetVersion,
                            description: format!("Dataset {} version changed: {} -> {}", 
                                dataset_name, previous_version.version, current_version.version),
                            severity: IssueSeverity::Major,
                        });
                    }
                }
                None => {
                    issues.push(ReproducibilityIssue {
                        category: IssueCategory::DatasetVersion,
                        description: format!("New dataset added: {} v{}", dataset_name, current_version.version),
                        severity: IssueSeverity::Warning,
                    });
                }
            }
        }

        issues
    }

    /// Check if dependency is critical for reproducibility
    fn is_critical_dependency(&self, dep_name: &str) -> bool {
        // Critical dependencies that affect validation results
        matches!(dep_name, "rust" | "cargo" | "libc" | "openssl" | "tokio" | "serde" | "reqwest")
    }

    /// Create dataset snapshot for version control
    pub fn create_dataset_snapshot(&mut self, dataset_name: &str, dataset_path: &PathBuf) -> Result<DatasetVersion> {
        let content_hash = self.calculate_directory_hash(dataset_path)?;
        let file_count = self.count_files_recursively(dataset_path)?;
        let total_size = self.calculate_directory_size(dataset_path)?;

        let version = DatasetVersion {
            version: "1.0.0".to_string(), // In practice, this would be incremented
            content_hash,
            created_at: Utc::now(),
            file_count,
            total_size_bytes: total_size,
            source_path: dataset_path.clone(),
            metadata: HashMap::new(),
        };

        self.register_dataset_version(dataset_name.to_string(), version.clone());

        Ok(version)
    }

    /// Calculate hash of directory contents
    fn calculate_directory_hash(&self, path: &PathBuf) -> Result<String> {
        let mut hasher = Sha256::new();
        
        // Walk directory recursively and hash file contents
        for entry in walkdir::WalkDir::new(path)
            .sort_by_file_name()
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.file_type().is_file() {
                // Hash file path (for structure)
                hasher.update(entry.path().to_string_lossy().as_bytes());
                
                // Hash file contents
                let content = std::fs::read(entry.path())?;
                hasher.update(&content);
            }
        }
        
        Ok(format!("{:x}", hasher.finalize()))
    }

    /// Count files recursively
    fn count_files_recursively(&self, path: &PathBuf) -> Result<usize> {
        let mut count = 0;
        for entry in walkdir::WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                count += 1;
            }
        }
        Ok(count)
    }

    /// Calculate total directory size
    fn calculate_directory_size(&self, path: &PathBuf) -> Result<u64> {
        let mut total_size = 0;
        for entry in walkdir::WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                total_size += entry.metadata()?.len();
            }
        }
        Ok(total_size)
    }
}

/// Environment information for reproducibility
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentInfo {
    pub os_name: String,
    pub os_version: String,
    pub architecture: String,
    pub hostname: String,
    pub username: String,
    pub rust_version: String,
    pub cargo_version: String,
    pub dependencies: HashMap<String, String>,
    pub environment_variables: HashMap<String, String>,
    pub captured_at: DateTime<Utc>,
}

impl EnvironmentInfo {
    /// Capture current environment information
    pub fn capture() -> Self {
        let mut dependencies = HashMap::new();
        let mut env_vars = HashMap::new();

        // Capture Rust/Cargo versions
        let rust_version = Self::get_command_output("rustc", &["--version"])
            .unwrap_or_else(|_| "unknown".to_string());
        let cargo_version = Self::get_command_output("cargo", &["--version"])
            .unwrap_or_else(|_| "unknown".to_string());

        // Capture relevant environment variables
        for (key, value) in std::env::vars() {
            if Self::is_relevant_env_var(&key) {
                env_vars.insert(key, value);
            }
        }

        // Capture system dependencies (simplified)
        dependencies.insert("rust".to_string(), rust_version.clone());
        dependencies.insert("cargo".to_string(), cargo_version.clone());

        Self {
            os_name: std::env::consts::OS.to_string(),
            os_version: Self::get_os_version(),
            architecture: std::env::consts::ARCH.to_string(),
            hostname: Self::get_hostname(),
            username: Self::get_username(),
            rust_version,
            cargo_version,
            dependencies,
            environment_variables: env_vars,
            captured_at: Utc::now(),
        }
    }

    fn get_command_output(command: &str, args: &[&str]) -> Result<String> {
        let output = std::process::Command::new(command)
            .args(args)
            .output()
            .context("Failed to execute command")?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            anyhow::bail!("Command failed with status: {}", output.status);
        }
    }

    fn get_os_version() -> String {
        // Simplified OS version detection
        #[cfg(target_os = "linux")]
        {
            Self::get_command_output("uname", &["-r"])
                .unwrap_or_else(|_| "unknown".to_string())
        }
        #[cfg(target_os = "macos")]
        {
            Self::get_command_output("sw_vers", &["-productVersion"])
                .unwrap_or_else(|_| "unknown".to_string())
        }
        #[cfg(target_os = "windows")]
        {
            Self::get_command_output("ver", &[])
                .unwrap_or_else(|_| "unknown".to_string())
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
        {
            "unknown".to_string()
        }
    }

    fn get_hostname() -> String {
        std::env::var("HOSTNAME")
            .or_else(|_| std::env::var("COMPUTERNAME"))
            .unwrap_or_else(|_| "unknown".to_string())
    }

    fn get_username() -> String {
        std::env::var("USER")
            .or_else(|_| std::env::var("USERNAME"))
            .unwrap_or_else(|_| "unknown".to_string())
    }

    fn is_relevant_env_var(key: &str) -> bool {
        // Only capture environment variables relevant to reproducibility
        matches!(key, 
            "PATH" | "RUST_BACKTRACE" | "CARGO_HOME" | "RUSTUP_HOME" |
            "CC" | "CXX" | "CFLAGS" | "CXXFLAGS" | "LDFLAGS" |
            "PKG_CONFIG_PATH" | "LD_LIBRARY_PATH"
        )
    }
}

/// Dataset version information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatasetVersion {
    pub version: String,
    pub content_hash: String,
    pub created_at: DateTime<Utc>,
    pub file_count: usize,
    pub total_size_bytes: u64,
    pub source_path: PathBuf,
    pub metadata: HashMap<String, String>,
}

/// Execution step for detailed logging
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionStep {
    pub step_id: String,
    pub step_type: StepType,
    pub description: String,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub success: bool,
    pub error_message: Option<String>,
    pub input_hash: Option<String>,
    pub output_hash: Option<String>,
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StepType {
    DatasetInitialization,
    TestCaseGeneration,
    ToolExecution,
    ResultAnalysis,
    StatisticalAnalysis,
    ReportGeneration,
}

/// Complete reproducibility information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReproducibilityInfo {
    pub random_seed: u64,
    pub environment_info: EnvironmentInfo,
    pub dataset_versions: HashMap<String, DatasetVersion>,
    pub execution_log: Vec<ExecutionStep>,
    pub reproducibility_hash: String,
}

/// Reproducibility check result
#[derive(Debug, Serialize, Deserialize)]
pub struct ReproducibilityCheck {
    pub is_reproducible: bool,
    pub issues: Vec<ReproducibilityIssue>,
    pub current_hash: String,
    pub previous_hash: String,
}

/// Reproducibility issue
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReproducibilityIssue {
    pub category: IssueCategory,
    pub description: String,
    pub severity: IssueSeverity,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IssueCategory {
    RandomSeed,
    Environment,
    Dependencies,
    DatasetVersion,
    Configuration,
    ExecutionOrder,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IssueSeverity {
    Critical,  // Prevents reproducibility
    Major,     // May affect reproducibility
    Warning,   // Minor differences that should be documented
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_reproducibility_controller_creation() {
        let controller = ReproducibilityController::new(42);
        assert_eq!(controller.seed, 42);
        assert!(!controller.environment_info.os_name.is_empty());
    }

    #[test]
    fn test_dataset_version_hashing() {
        let temp_dir = TempDir::new().unwrap();
        let dataset_path = temp_dir.path().to_path_buf();
        
        // Create test files
        std::fs::write(dataset_path.join("test1.txt"), "test content 1").unwrap();
        std::fs::write(dataset_path.join("test2.txt"), "test content 2").unwrap();
        
        let mut controller = ReproducibilityController::new(42);
        let version = controller.create_dataset_snapshot("test_dataset", &dataset_path).unwrap();
        
        assert!(!version.content_hash.is_empty());
        assert_eq!(version.file_count, 2);
        assert!(version.total_size_bytes > 0);
    }

    #[test]
    fn test_environment_capture() {
        let env_info = EnvironmentInfo::capture();
        
        assert!(!env_info.os_name.is_empty());
        assert!(!env_info.architecture.is_empty());
        assert!(!env_info.rust_version.is_empty());
    }
}