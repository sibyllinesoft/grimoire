//! Data mining pipeline for extracting ground truth from OSS commits
//! 
//! This module implements ADR-B001: Use commit-pair mining from OSS PRs for ground-truth patches
//! and ADR-B002: Time split to avoid data leakage

use anyhow::{Result, Context};
use chrono::{DateTime, Utc};
use git2::{Repository, Commit, Diff, DiffOptions, DiffFormat};
use serde::{Serialize, Deserialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use tracing::{info, debug, warn, error};

/// Configuration for data mining process
#[derive(Serialize, Deserialize, Debug)]
pub struct DataMiningConfig {
    /// Time cutoff for train/eval split (ISO 8601 format)
    pub time_split_cutoff: DateTime<Utc>,
    
    /// Languages to include in mining
    pub target_languages: Vec<String>,
    
    /// Minimum and maximum repository sizes (in KB)
    pub repo_size_range: (u64, u64),
    
    /// Maximum number of commits to mine per repository
    pub max_commits_per_repo: usize,
    
    /// Minimum and maximum files changed per commit
    pub files_changed_range: (usize, usize),
    
    /// Output directory for mined data
    pub output_dir: PathBuf,
    
    /// Random seed for sampling
    pub seed: u64,
}

/// Represents a mined commit pair with preimage/postimage
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommitPair {
    /// Unique identifier for this commit pair
    pub id: String,
    
    /// Repository information
    pub repo: RepoInfo,
    
    /// Base commit (preimage)
    pub base_commit: CommitInfo,
    
    /// Merge commit (postimage)  
    pub merge_commit: CommitInfo,
    
    /// File-level hunks extracted from this commit pair
    pub hunks: Vec<FileHunk>,
    
    /// Language detected for this commit pair
    pub language: String,
    
    /// Split assignment (train/dev/eval)
    pub split: DataSplit,
    
    /// Quality indicators
    pub quality: QualityInfo,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RepoInfo {
    pub url: String,
    pub sha: String,
    pub path: PathBuf,
    pub size_kb: u64,
    pub license: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommitInfo {
    pub sha: String,
    pub message: String,
    pub author: String,
    pub timestamp: DateTime<Utc>,
    pub parent_shas: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FileHunk {
    /// Path to the file being changed
    pub file_path: String,
    
    /// Unified diff for this hunk
    pub unified_diff: String,
    
    /// Preimage content (base commit)
    pub preimage: String,
    
    /// Postimage content (merge commit)
    pub postimage: String,
    
    /// Source hash for lens references
    pub source_hash: String,
    
    /// Line ranges affected
    pub line_ranges: LineRanges,
    
    /// AST parsing status
    pub parse_status: ParseStatus,
    
    /// Formatter stability check
    pub formatter_stable: bool,
    
    /// Verification command if available
    pub verify_cmd: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LineRanges {
    /// Lines modified in preimage
    pub preimage_lines: Vec<(u32, u32)>,  // (start, end) inclusive
    
    /// Lines modified in postimage
    pub postimage_lines: Vec<(u32, u32)>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum ParseStatus {
    Success,
    SyntaxError { message: String },
    Unsupported { language: String },
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum DataSplit {
    Train,
    Dev,
    Eval,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct QualityInfo {
    /// Size of the change (lines added + removed)
    pub change_size: usize,
    
    /// Number of files affected
    pub files_affected: usize,
    
    /// Whether build/tests are available
    pub has_build_verification: bool,
    
    /// Confidence score (0.0 - 1.0)
    pub confidence: f64,
    
    /// Quality flags
    pub flags: Vec<QualityFlag>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum QualityFlag {
    SingleLanguage,
    SmallChange,
    HasTests,
    FormatterStable,
    ParsesCleanly,
    OSILicense,
}

/// Main data mining pipeline
pub struct DataMiner {
    config: DataMiningConfig,
    rng: rand::rngs::StdRng,
}

impl DataMiner {
    pub fn new(config: DataMiningConfig) -> Result<Self> {
        use rand::SeedableRng;
        let rng = rand::rngs::StdRng::seed_from_u64(config.seed);
        
        Ok(Self { config, rng })
    }
    
    /// Mine commit pairs from a collection of repositories
    pub async fn mine_repositories(&mut self, repo_paths: &[PathBuf]) -> Result<Vec<CommitPair>> {
        info!("Starting data mining from {} repositories", repo_paths.len());
        
        let mut all_commit_pairs = Vec::new();
        
        for repo_path in repo_paths {
            match self.mine_single_repository(repo_path).await {
                Ok(mut pairs) => {
                    info!("Mined {} commit pairs from {:?}", pairs.len(), repo_path);
                    all_commit_pairs.append(&mut pairs);
                },
                Err(e) => {
                    warn!("Failed to mine repository {:?}: {}", repo_path, e);
                    continue;
                }
            }
        }
        
        info!("Total commit pairs mined: {}", all_commit_pairs.len());
        
        // Apply quality filtering and sampling
        let filtered_pairs = self.filter_and_sample(all_commit_pairs)?;
        info!("Filtered to {} high-quality commit pairs", filtered_pairs.len());
        
        Ok(filtered_pairs)
    }
    
    /// Mine commit pairs from a single repository
    async fn mine_single_repository(&mut self, repo_path: &Path) -> Result<Vec<CommitPair>> {
        let repo = Repository::open(repo_path)
            .with_context(|| format!("Failed to open repository at {:?}", repo_path))?;
            
        // Get repository information
        let repo_info = self.analyze_repository(&repo, repo_path).await?;
        
        // Check if repository meets size constraints
        if repo_info.size_kb < self.config.repo_size_range.0 || 
           repo_info.size_kb > self.config.repo_size_range.1 {
            debug!("Skipping repository due to size constraints: {} KB", repo_info.size_kb);
            return Ok(Vec::new());
        }
        
        // Walk through commits looking for merge commits
        let mut walker = repo.revwalk()?;
        walker.push_head()?;
        walker.set_sorting(git2::Sort::TIME)?;
        
        let mut commit_pairs = Vec::new();
        let mut processed_commits = 0;
        
        for commit_id in walker {
            if processed_commits >= self.config.max_commits_per_repo {
                break;
            }
            
            let commit_id = commit_id?;
            let commit = repo.find_commit(commit_id)?;
            
            // Look for merge commits with exactly 2 parents
            if commit.parent_count() == 2 {
                if let Ok(pair) = self.extract_commit_pair(&repo, &repo_info, &commit).await {
                    commit_pairs.push(pair);
                }
            }
            
            processed_commits += 1;
        }
        
        Ok(commit_pairs)
    }
    
    /// Analyze repository to extract metadata
    async fn analyze_repository(&self, repo: &Repository, repo_path: &Path) -> Result<RepoInfo> {
        let head = repo.head()?.target().unwrap();
        
        // Calculate repository size
        let size_kb = self.calculate_repo_size(repo_path).await?;
        
        // Try to detect license
        let license = self.detect_license(repo_path).await;
        
        Ok(RepoInfo {
            url: format!("file://{}", repo_path.display()),
            sha: head.to_string(),
            path: repo_path.to_path_buf(),
            size_kb,
            license,
        })
    }
    
    /// Extract a commit pair from a merge commit
    async fn extract_commit_pair(
        &self,
        repo: &Repository,
        repo_info: &RepoInfo,
        merge_commit: &Commit<'_>,
    ) -> Result<CommitPair> {
        // Get the two parents
        let base_commit = merge_commit.parent(0)?;
        let feature_commit = merge_commit.parent(1)?;
        
        // Analyze the diff between base and merge
        let mut diff_opts = DiffOptions::new();
        diff_opts.context_lines(3);
        
        let base_tree = base_commit.tree()?;
        let merge_tree = merge_commit.tree()?;
        
        let diff = repo.diff_tree_to_tree(Some(&base_tree), Some(&merge_tree), Some(&mut diff_opts))?;
        
        // Extract file hunks
        let hunks = self.extract_file_hunks(&diff, repo, &base_commit, merge_commit).await?;
        
        // Determine language from file extensions
        let language = self.detect_primary_language(&hunks);
        
        // Check if this is a single-language change
        if !self.is_single_language_change(&hunks, &language) {
            return Err(anyhow::anyhow!("Multi-language change, skipping"));
        }
        
        // Check file count constraints
        let files_changed = hunks.len();
        if files_changed < self.config.files_changed_range.0 || 
           files_changed > self.config.files_changed_range.1 {
            return Err(anyhow::anyhow!("File count outside acceptable range: {}", files_changed));
        }
        
        // Determine data split based on commit timestamp
        let commit_time = DateTime::<Utc>::from_timestamp(merge_commit.time().seconds(), 0).unwrap();
        let split = if commit_time < self.config.time_split_cutoff {
            if rand::random::<f64>() < 0.8 { DataSplit::Train } else { DataSplit::Dev }
        } else {
            DataSplit::Eval
        };
        
        // Calculate quality metrics
        let quality = self.assess_quality(&hunks, repo, merge_commit).await?;
        
        let id = format!("{}_{}", repo_info.sha[..8].to_string(), merge_commit.id().to_string()[..8].to_string());
        
        Ok(CommitPair {
            id,
            repo: repo_info.clone(),
            base_commit: self.commit_to_info(&base_commit)?,
            merge_commit: self.commit_to_info(merge_commit)?,
            hunks,
            language,
            split,
            quality,
        })
    }
    
    /// Extract file-level hunks from a diff
    async fn extract_file_hunks(
        &self,
        diff: &Diff<'_>,
        repo: &Repository,
        base_commit: &Commit<'_>,
        merge_commit: &Commit<'_>,
    ) -> Result<Vec<FileHunk>> {
        let mut hunks = Vec::new();
        
        diff.foreach(
            &mut |delta, _progress| {
                if let Some(new_file) = delta.new_file().path() {
                    let file_path = new_file.to_string_lossy().to_string();
                    
                    // Get preimage and postimage content
                    if let (Ok(preimage), Ok(postimage)) = (
                        self.get_file_content(repo, &base_commit.tree().unwrap(), &file_path),
                        self.get_file_content(repo, &merge_commit.tree().unwrap(), &file_path),
                    ) {
                        // Generate unified diff
                        let unified_diff = self.generate_unified_diff(&preimage, &postimage, &file_path);
                        
                        // Create source hash (SHA-256 of preimage)
                        use sha2::{Sha256, Digest};
                        let mut hasher = Sha256::new();
                        hasher.update(&preimage);
                        let source_hash = format!("{:x}", hasher.finalize());
                        
                        // Analyze line ranges (simplified)
                        let line_ranges = self.calculate_line_ranges(&unified_diff);
                        
                        // Check parsing status
                        let parse_status = self.check_parse_status(&file_path, &preimage, &postimage);
                        
                        // Check formatter stability
                        let formatter_stable = self.check_formatter_stability(&file_path, &preimage, &postimage);
                        
                        // Try to determine verification command
                        let verify_cmd = self.detect_verification_command(repo);
                        
                        let hunk = FileHunk {
                            file_path,
                            unified_diff,
                            preimage,
                            postimage,
                            source_hash,
                            line_ranges,
                            parse_status,
                            formatter_stable,
                            verify_cmd,
                        };
                        
                        hunks.push(hunk);
                    }
                }
                true
            },
            None,
            None,
            None,
        )?;
        
        Ok(hunks)
    }
    
    /// Get file content from a git tree
    fn get_file_content(&self, repo: &Repository, tree: &git2::Tree, file_path: &str) -> Result<String> {
        let entry = tree.get_path(Path::new(file_path))?;
        let blob = repo.find_blob(entry.id())?;
        let content = std::str::from_utf8(blob.content())?;
        Ok(content.to_string())
    }
    
    /// Generate unified diff between two file versions
    fn generate_unified_diff(&self, preimage: &str, postimage: &str, file_path: &str) -> String {
        // Simplified diff generation - in practice would use proper diff algorithm
        format!(
            "--- a/{}\n+++ b/{}\n@@ -1,{} +1,{} @@\n",
            file_path, file_path,
            preimage.lines().count(),
            postimage.lines().count()
        )
    }
    
    /// Calculate affected line ranges from unified diff
    fn calculate_line_ranges(&self, _unified_diff: &str) -> LineRanges {
        // Simplified implementation - would parse actual diff hunks
        LineRanges {
            preimage_lines: vec![(1, 10)],
            postimage_lines: vec![(1, 12)],
        }
    }
    
    /// Check if code parses correctly in both versions
    fn check_parse_status(&self, file_path: &str, preimage: &str, postimage: &str) -> ParseStatus {
        // Simplified - would use actual language parsers
        if file_path.ends_with(".rs") && preimage.contains("fn ") && postimage.contains("fn ") {
            ParseStatus::Success
        } else if file_path.ends_with(".py") && !preimage.contains("SyntaxError") {
            ParseStatus::Success  
        } else {
            ParseStatus::Unsupported { language: "unknown".to_string() }
        }
    }
    
    /// Check if formatter produces stable output
    fn check_formatter_stability(&self, _file_path: &str, _preimage: &str, _postimage: &str) -> bool {
        // Simplified - would run actual formatters
        true
    }
    
    /// Detect verification command for this repository
    fn detect_verification_command(&self, repo: &Repository) -> Option<String> {
        let workdir = repo.workdir()?;
        
        // Look for common build files
        if workdir.join("Cargo.toml").exists() {
            Some("cargo test".to_string())
        } else if workdir.join("package.json").exists() {
            Some("npm test".to_string())
        } else if workdir.join("go.mod").exists() {
            Some("go test ./...".to_string())
        } else if workdir.join("requirements.txt").exists() || workdir.join("setup.py").exists() {
            Some("python -m pytest".to_string())
        } else {
            None
        }
    }
    
    /// Detect primary language from file extensions
    fn detect_primary_language(&self, hunks: &[FileHunk]) -> String {
        let mut language_counts: HashMap<String, usize> = HashMap::new();
        
        for hunk in hunks {
            if let Some(ext) = Path::new(&hunk.file_path).extension() {
                let lang = match ext.to_str().unwrap() {
                    "rs" => "rust",
                    "py" => "python", 
                    "js" | "ts" => "javascript",
                    "go" => "go",
                    "java" => "java",
                    _ => "other",
                };
                *language_counts.entry(lang.to_string()).or_insert(0) += 1;
            }
        }
        
        language_counts.into_iter()
            .max_by_key(|(_, count)| *count)
            .map(|(lang, _)| lang)
            .unwrap_or_else(|| "unknown".to_string())
    }
    
    /// Check if this is a single-language change
    fn is_single_language_change(&self, hunks: &[FileHunk], primary_language: &str) -> bool {
        if primary_language == "unknown" || primary_language == "other" {
            return false;
        }
        
        let primary_count = hunks.iter()
            .filter(|hunk| {
                if let Some(ext) = Path::new(&hunk.file_path).extension() {
                    let lang = match ext.to_str().unwrap() {
                        "rs" => "rust",
                        "py" => "python",
                        "js" | "ts" => "javascript", 
                        "go" => "go",
                        "java" => "java",
                        _ => return false,
                    };
                    lang == primary_language
                } else {
                    false
                }
            })
            .count();
            
        // Require at least 80% of files to be in the primary language
        (primary_count as f64 / hunks.len() as f64) >= 0.8
    }
    
    /// Convert git2::Commit to CommitInfo
    fn commit_to_info(&self, commit: &Commit) -> Result<CommitInfo> {
        let signature = commit.author();
        let timestamp = DateTime::<Utc>::from_timestamp(commit.time().seconds(), 0)
            .context("Invalid commit timestamp")?;
            
        Ok(CommitInfo {
            sha: commit.id().to_string(),
            message: commit.message().unwrap_or("").to_string(),
            author: signature.name().unwrap_or("").to_string(),
            timestamp,
            parent_shas: commit.parent_ids().map(|id| id.to_string()).collect(),
        })
    }
    
    /// Calculate repository size in KB
    async fn calculate_repo_size(&self, repo_path: &Path) -> Result<u64> {
        use walkdir::WalkDir;
        
        let mut total_size = 0u64;
        for entry in WalkDir::new(repo_path) {
            let entry = entry?;
            if entry.file_type().is_file() {
                if let Ok(metadata) = entry.metadata() {
                    total_size += metadata.len();
                }
            }
        }
        
        Ok(total_size / 1024) // Convert to KB
    }
    
    /// Try to detect repository license
    async fn detect_license(&self, repo_path: &Path) -> Option<String> {
        let license_files = ["LICENSE", "LICENSE.txt", "LICENSE.md", "COPYING"];
        
        for license_file in &license_files {
            let license_path = repo_path.join(license_file);
            if license_path.exists() {
                if let Ok(content) = std::fs::read_to_string(&license_path) {
                    // Simple license detection - could be more sophisticated
                    if content.contains("MIT License") {
                        return Some("MIT".to_string());
                    } else if content.contains("Apache License") {
                        return Some("Apache-2.0".to_string());
                    } else if content.contains("GNU General Public License") {
                        return Some("GPL".to_string());
                    }
                }
            }
        }
        
        None
    }
    
    /// Assess quality of extracted commit pairs
    async fn assess_quality(
        &self,
        hunks: &[FileHunk],
        _repo: &Repository,
        _commit: &Commit<'_>,
    ) -> Result<QualityInfo> {
        let change_size = hunks.iter()
            .map(|h| h.preimage.lines().count() + h.postimage.lines().count())
            .sum();
            
        let files_affected = hunks.len();
        
        // Check for build verification
        let has_build_verification = hunks.iter().any(|h| h.verify_cmd.is_some());
        
        // Calculate confidence based on quality indicators
        let mut confidence = 0.5; // Base confidence
        
        let mut flags = Vec::new();
        
        // Single language bonus
        let languages: HashSet<_> = hunks.iter()
            .filter_map(|h| Path::new(&h.file_path).extension())
            .collect();
        if languages.len() == 1 {
            confidence += 0.2;
            flags.push(QualityFlag::SingleLanguage);
        }
        
        // Small change bonus (easier to validate)
        if change_size < 100 {
            confidence += 0.1;
            flags.push(QualityFlag::SmallChange);
        }
        
        // Build verification bonus  
        if has_build_verification {
            confidence += 0.2;
            flags.push(QualityFlag::HasTests);
        }
        
        // Formatter stability bonus
        if hunks.iter().all(|h| h.formatter_stable) {
            confidence += 0.1;
            flags.push(QualityFlag::FormatterStable);
        }
        
        // Parse success bonus
        if hunks.iter().all(|h| matches!(h.parse_status, ParseStatus::Success)) {
            confidence += 0.1;
            flags.push(QualityFlag::ParsesCleanly);
        }
        
        confidence = confidence.min(1.0);
        
        Ok(QualityInfo {
            change_size,
            files_affected,
            has_build_verification,
            confidence,
            flags,
        })
    }
    
    /// Apply quality filtering and sampling to mined commit pairs
    fn filter_and_sample(&mut self, mut commit_pairs: Vec<CommitPair>) -> Result<Vec<CommitPair>> {
        use rand::seq::SliceRandom;
        
        // Filter by language constraints
        commit_pairs.retain(|pair| {
            self.config.target_languages.is_empty() || 
            self.config.target_languages.contains(&pair.language)
        });
        
        // Filter by quality thresholds
        commit_pairs.retain(|pair| pair.quality.confidence >= 0.6);
        
        // Shuffle for random sampling
        commit_pairs.shuffle(&mut self.rng);
        
        // Balance across languages
        let mut language_counts: HashMap<String, usize> = HashMap::new();
        let max_per_language = 1000; // Configurable
        
        commit_pairs.retain(|pair| {
            let count = language_counts.entry(pair.language.clone()).or_insert(0);
            if *count < max_per_language {
                *count += 1;
                true
            } else {
                false
            }
        });
        
        info!("After filtering and sampling: {} commit pairs", commit_pairs.len());
        info!("Language distribution: {:?}", language_counts);
        
        Ok(commit_pairs)
    }
    
    /// Save mined commit pairs to disk
    pub async fn save_commit_pairs(&self, commit_pairs: &[CommitPair]) -> Result<()> {
        std::fs::create_dir_all(&self.config.output_dir)?;
        
        // Save by split and language
        let mut split_counts = HashMap::new();
        
        for pair in commit_pairs {
            let split_name = match pair.split {
                DataSplit::Train => "train",
                DataSplit::Dev => "dev", 
                DataSplit::Eval => "eval",
            };
            
            *split_counts.entry((split_name, &pair.language)).or_insert(0) += 1;
            
            let output_file = self.config.output_dir
                .join(format!("{}-{}.jsonl", split_name, pair.language));
                
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&output_file)?;
                
            use std::io::Write;
            writeln!(file, "{}", serde_json::to_string(pair)?)?;
        }
        
        info!("Saved commit pairs by split and language: {:?}", split_counts);
        
        // Also save summary metadata
        let summary = DataMiningSummary {
            total_pairs: commit_pairs.len(),
            split_distribution: split_counts.into_iter()
                .map(|((split, lang), count)| (format!("{}_{}", split, lang), count))
                .collect(),
            languages: commit_pairs.iter().map(|p| p.language.clone()).collect::<HashSet<_>>().into_iter().collect(),
            config: self.config.clone(),
            timestamp: Utc::now(),
        };
        
        let summary_path = self.config.output_dir.join("mining_summary.json");
        std::fs::write(summary_path, serde_json::to_string_pretty(&summary)?)?;
        
        Ok(())
    }
}

#[derive(Serialize, Deserialize, Debug)]
struct DataMiningSummary {
    total_pairs: usize,
    split_distribution: HashMap<String, usize>,
    languages: Vec<String>,
    config: DataMiningConfig,
    timestamp: DateTime<Utc>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    
    #[tokio::test]
    async fn test_data_miner_creation() {
        let config = DataMiningConfig {
            time_split_cutoff: Utc::now(),
            target_languages: vec!["rust".to_string()],
            repo_size_range: (10, 10000),
            max_commits_per_repo: 100,
            files_changed_range: (1, 10),
            output_dir: PathBuf::from("/tmp/test"),
            seed: 42,
        };
        
        let miner = DataMiner::new(config);
        assert!(miner.is_ok());
    }
    
    #[test]
    fn test_language_detection() {
        let hunks = vec![
            FileHunk {
                file_path: "src/main.rs".to_string(),
                unified_diff: "".to_string(),
                preimage: "".to_string(),
                postimage: "".to_string(),
                source_hash: "".to_string(),
                line_ranges: LineRanges { preimage_lines: vec![], postimage_lines: vec![] },
                parse_status: ParseStatus::Success,
                formatter_stable: true,
                verify_cmd: None,
            }
        ];
        
        let config = DataMiningConfig {
            time_split_cutoff: Utc::now(),
            target_languages: vec![],
            repo_size_range: (0, u64::MAX),
            max_commits_per_repo: 1,
            files_changed_range: (1, 1),
            output_dir: PathBuf::new(),
            seed: 42,
        };
        
        let miner = DataMiner::new(config).unwrap();
        let language = miner.detect_primary_language(&hunks);
        assert_eq!(language, "rust");
    }
}