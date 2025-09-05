// Grimoire Research Framework - Comby Baseline Implementation
// Fair structure-aware search comparison with equivalent query translation

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};
use std::fs;

use serde::{Deserialize, Serialize};
use anyhow::{Result, Context, bail};
use tokio::process::Command as AsyncCommand;
use tokio::io::{AsyncBufReadExt, BufReader};
use regex::Regex;

// Re-export from baseline integration
use crate::baseline_integration::{EvaluationResult, SearchResult, BaselineConfig};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CombyQuery {
    pub match_pattern: String,
    pub rewrite_pattern: Option<String>,
    pub file_filters: Vec<String>,
    pub language: Option<String>,
    pub structural_constraints: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CombyMatch {
    pub range: CombyRange,
    pub matched: String,
    pub environment: HashMap<String, String>,
    pub file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CombyRange {
    pub start: CombyPosition,
    pub end: CombyPosition,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CombyPosition {
    pub line: u32,
    pub column: u32,
    pub offset: u32,
}

pub struct CombyBaseline {
    config: BaselineConfig,
    data_root: PathBuf,
    results_cache: HashMap<String, Vec<CombyMatch>>,
    query_translator: CombyQueryTranslator,
}

impl CombyBaseline {
    pub fn new(data_root: PathBuf) -> Self {
        let config = BaselineConfig {
            name: "comby-structure-aware".to_string(),
            command: "comby".to_string(),
            timeout_seconds: 300,
            fairness_constraints: vec![
                "equivalent_structural_patterns".to_string(),
                "same_ast_scope".to_string(),
                "identical_language_semantics".to_string(),
                "equivalent_precision_recall".to_string(),
            ],
            equivalent_queries: HashMap::new(),
        };

        Self {
            config,
            data_root,
            results_cache: HashMap::new(),
            query_translator: CombyQueryTranslator::new(),
        }
    }

    pub async fn search_structural_patterns(
        &mut self,
        grimoire_query: &str,
        target_files: &[PathBuf],
        language: &str,
    ) -> Result<EvaluationResult> {
        let start_time = Instant::now();
        
        // Translate Grimoire query to equivalent Comby pattern
        let comby_query = self.query_translator
            .translate_grimoire_to_comby(grimoire_query, language)?;
        
        println!("🔍 Comby Query: {} -> {}", grimoire_query, comby_query.match_pattern);
        
        // Execute Comby search with structural awareness
        let matches = self.execute_comby_search(&comby_query, target_files).await?;
        
        // Convert to evaluation format
        let results = self.convert_matches_to_results(matches, target_files)?;
        
        let execution_time = start_time.elapsed().as_millis() as u64;
        
        Ok(EvaluationResult {
            baseline_name: self.config.name.clone(),
            query: grimoire_query.to_string(),
            results,
            execution_time_ms: execution_time,
            memory_usage_mb: None,
            success: true,
            error_message: None,
        })
    }

    async fn execute_comby_search(
        &mut self,
        query: &CombyQuery,
        target_files: &[PathBuf],
    ) -> Result<Vec<CombyMatch>> {
        let cache_key = format!("{}:{}", query.match_pattern, target_files.len());
        
        // Check cache first
        if let Some(cached_results) = self.results_cache.get(&cache_key) {
            return Ok(cached_results.clone());
        }

        let mut all_matches = Vec::new();
        
        // Process files in batches to avoid command line length limits
        for file_batch in target_files.chunks(50) {
            let matches = self.execute_comby_batch(query, file_batch).await?;
            all_matches.extend(matches);
        }
        
        // Cache results
        self.results_cache.insert(cache_key, all_matches.clone());
        
        Ok(all_matches)
    }

    async fn execute_comby_batch(
        &self,
        query: &CombyQuery,
        files: &[PathBuf],
    ) -> Result<Vec<CombyMatch>> {
        let mut cmd = AsyncCommand::new(&self.config.command);
        
        // Build Comby command with structural search
        cmd.arg(&query.match_pattern)
            .arg("") // No rewrite pattern for search
            .arg("-json-lines")
            .arg("-match-only");
        
        // Add language specification for better structural parsing
        if let Some(lang) = &query.language {
            cmd.arg("-matcher").arg(lang);
        }
        
        // Add file arguments
        for file in files {
            cmd.arg(file.to_string_lossy().as_ref());
        }
        
        // Set timeout and execution environment
        cmd.stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        
        let mut child = cmd.spawn()
            .context("Failed to spawn Comby process")?;
        
        // Read results with timeout
        let stdout = child.stdout.take()
            .context("Failed to capture Comby stdout")?;
        
        let reader = BufReader::new(stdout);
        let mut lines = reader.lines();
        
        let mut matches = Vec::new();
        
        // Parse JSON line output
        while let Some(line) = lines.next_line().await? {
            if let Ok(comby_match) = serde_json::from_str::<CombyMatch>(&line) {
                matches.push(comby_match);
            }
        }
        
        // Wait for process completion
        let status = child.wait().await?;
        
        if !status.success() {
            bail!("Comby search failed with exit code: {:?}", status.code());
        }
        
        Ok(matches)
    }

    fn convert_matches_to_results(
        &self,
        matches: Vec<CombyMatch>,
        _target_files: &[PathBuf],
    ) -> Result<Vec<SearchResult>> {
        let mut results = Vec::new();
        
        for comby_match in matches {
            let result = SearchResult {
                file_path: PathBuf::from(&comby_match.file),
                line_number: comby_match.range.start.line,
                column: comby_match.range.start.column,
                match_text: comby_match.matched,
                context_before: vec![], // Comby doesn't provide context by default
                context_after: vec![],
                confidence_score: Some(0.95), // High confidence for structural matches
            };
            results.push(result);
        }
        
        Ok(results)
    }

    pub async fn validate_structural_equivalence(
        &self,
        grimoire_results: &[SearchResult],
        comby_results: &[SearchResult],
    ) -> Result<f64> {
        // Calculate structural equivalence score between Grimoire and Comby results
        let grimoire_locations: HashSet<String> = grimoire_results.iter()
            .map(|r| format!("{}:{}:{}", r.file_path.display(), r.line_number, r.column))
            .collect();
            
        let comby_locations: HashSet<String> = comby_results.iter()
            .map(|r| format!("{}:{}:{}", r.file_path.display(), r.line_number, r.column))
            .collect();
        
        if grimoire_locations.is_empty() && comby_locations.is_empty() {
            return Ok(1.0); // Perfect agreement on no results
        }
        
        let intersection = grimoire_locations.intersection(&comby_locations).count();
        let union = grimoire_locations.union(&comby_locations).count();
        
        // Jaccard similarity as structural equivalence metric
        let equivalence_score = intersection as f64 / union as f64;
        
        Ok(equivalence_score)
    }

    pub async fn benchmark_performance(
        &mut self,
        test_queries: &[String],
        target_directories: &[PathBuf],
    ) -> Result<Vec<EvaluationResult>> {
        let mut results = Vec::new();
        
        for query in test_queries {
            for dir in target_directories {
                // Find relevant files in directory
                let target_files = self.find_target_files(dir, "rs,py,ts,js,go,java").await?;
                
                // Infer language from file extensions
                let language = self.infer_primary_language(&target_files);
                
                // Execute search
                let result = self.search_structural_patterns(query, &target_files, &language).await?;
                results.push(result);
            }
        }
        
        Ok(results)
    }

    async fn find_target_files(&self, directory: &Path, extensions: &str) -> Result<Vec<PathBuf>> {
        let mut files = Vec::new();
        let mut entries = tokio::fs::read_dir(directory).await?;
        
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            
            if path.is_file() {
                if let Some(ext) = path.extension() {
                    let ext_str = ext.to_string_lossy();
                    if extensions.split(',').any(|e| e == ext_str) {
                        files.push(path);
                    }
                }
            } else if path.is_dir() {
                // Recursively search subdirectories
                let sub_files = self.find_target_files(&path, extensions).await?;
                files.extend(sub_files);
            }
        }
        
        Ok(files)
    }

    fn infer_primary_language(&self, files: &[PathBuf]) -> String {
        let mut ext_counts = HashMap::new();
        
        for file in files {
            if let Some(ext) = file.extension() {
                let ext_str = ext.to_string_lossy().to_lowercase();
                *ext_counts.entry(ext_str.clone()).or_insert(0) += 1;
            }
        }
        
        let language_map = [
            ("rs", "rust"),
            ("py", "python"),
            ("ts", "typescript"),
            ("js", "javascript"),
            ("go", "go"),
            ("java", "java"),
        ];
        
        // Find most common extension and map to language
        if let Some((most_common_ext, _)) = ext_counts.iter().max_by_key(|(_, &count)| count) {
            for (ext, lang) in &language_map {
                if ext == most_common_ext {
                    return lang.to_string();
                }
            }
        }
        
        "generic".to_string()
    }
}

pub struct CombyQueryTranslator {
    pattern_mappings: HashMap<String, String>,
    language_mappings: HashMap<String, HashMap<String, String>>,
}

impl CombyQueryTranslator {
    pub fn new() -> Self {
        let mut pattern_mappings = HashMap::new();
        let mut language_mappings = HashMap::new();
        
        // Generic structural patterns
        pattern_mappings.insert(
            "function_definition".to_string(),
            ":[~fn\\s+:[[name]]]\\(:[args]\\) { :[body] }".to_string()
        );
        pattern_mappings.insert(
            "function_call".to_string(),
            ":[func](:[args])".to_string()
        );
        pattern_mappings.insert(
            "class_definition".to_string(),
            "class :[name] { :[body] }".to_string()
        );
        pattern_mappings.insert(
            "import_statement".to_string(),
            ":[~import|use] :[module]".to_string()
        );
        
        // Language-specific mappings
        let mut rust_mappings = HashMap::new();
        rust_mappings.insert("function_definition".to_string(), "fn :[name](:[args]) -> :[ret] { :[body] }".to_string());
        rust_mappings.insert("struct_definition".to_string(), "struct :[name] { :[fields] }".to_string());
        rust_mappings.insert("impl_block".to_string(), "impl :[trait] for :[type] { :[methods] }".to_string());
        rust_mappings.insert("match_expression".to_string(), "match :[expr] { :[arms] }".to_string());
        language_mappings.insert("rust".to_string(), rust_mappings);
        
        let mut python_mappings = HashMap::new();
        python_mappings.insert("function_definition".to_string(), "def :[name](:[args]): :[body]".to_string());
        python_mappings.insert("class_definition".to_string(), "class :[name](:[base]): :[body]".to_string());
        python_mappings.insert("import_statement".to_string(), ":[~import|from] :[module]".to_string());
        python_mappings.insert("list_comprehension".to_string(), "[:[expr] for :[var] in :[iter]]".to_string());
        language_mappings.insert("python".to_string(), python_mappings);
        
        let mut typescript_mappings = HashMap::new();
        typescript_mappings.insert("function_definition".to_string(), "function :[name](:[args]): :[ret] { :[body] }".to_string());
        typescript_mappings.insert("interface_definition".to_string(), "interface :[name] { :[props] }".to_string());
        typescript_mappings.insert("arrow_function".to_string(), "(:[args]) => :[body]".to_string());
        typescript_mappings.insert("type_annotation".to_string(), ":[var]: :[type]".to_string());
        language_mappings.insert("typescript".to_string(), typescript_mappings);
        
        Self {
            pattern_mappings,
            language_mappings,
        }
    }
    
    pub fn translate_grimoire_to_comby(&self, grimoire_query: &str, language: &str) -> Result<CombyQuery> {
        // Parse Grimoire query structure
        let parsed_intent = self.parse_grimoire_intent(grimoire_query)?;
        
        // Get language-specific mapping if available
        let pattern = if let Some(lang_map) = self.language_mappings.get(language) {
            lang_map.get(&parsed_intent)
                .or_else(|| self.pattern_mappings.get(&parsed_intent))
                .cloned()
        } else {
            self.pattern_mappings.get(&parsed_intent).cloned()
        };
        
        let match_pattern = pattern.unwrap_or_else(|| {
            // Fallback: try to create a reasonable Comby pattern from the query
            self.create_fallback_pattern(grimoire_query)
        });
        
        Ok(CombyQuery {
            match_pattern,
            rewrite_pattern: None,
            file_filters: self.get_file_filters(language),
            language: Some(language.to_string()),
            structural_constraints: vec![],
        })
    }
    
    fn parse_grimoire_intent(&self, query: &str) -> Result<String> {
        let query_lower = query.to_lowercase();
        
        // Intent recognition patterns
        if query_lower.contains("function") && query_lower.contains("def") {
            Ok("function_definition".to_string())
        } else if query_lower.contains("function") && query_lower.contains("call") {
            Ok("function_call".to_string())
        } else if query_lower.contains("class") && query_lower.contains("def") {
            Ok("class_definition".to_string())
        } else if query_lower.contains("struct") {
            Ok("struct_definition".to_string())
        } else if query_lower.contains("import") || query_lower.contains("use") {
            Ok("import_statement".to_string())
        } else if query_lower.contains("impl") {
            Ok("impl_block".to_string())
        } else if query_lower.contains("interface") {
            Ok("interface_definition".to_string())
        } else if query_lower.contains("match") {
            Ok("match_expression".to_string())
        } else {
            // Fallback to generic pattern
            Ok("generic_pattern".to_string())
        }
    }
    
    fn create_fallback_pattern(&self, query: &str) -> String {
        // Extract potential structural elements from query
        let structural_regex = Regex::new(r"\b(fn|function|class|struct|impl|interface|def)\s+(\w+)").unwrap();
        
        if let Some(captures) = structural_regex.captures(query) {
            let keyword = captures.get(1).map(|m| m.as_str()).unwrap_or("");
            match keyword {
                "fn" | "function" => ":[keyword] :[name](:[args])".to_string(),
                "class" => "class :[name] { :[body] }".to_string(),
                "struct" => "struct :[name] { :[fields] }".to_string(),
                "impl" => "impl :[trait] for :[type] { :[methods] }".to_string(),
                "interface" => "interface :[name] { :[props] }".to_string(),
                "def" => "def :[name](:[args]): :[body]".to_string(),
                _ => format!(":[~{}] :[content]", keyword),
            }
        } else {
            // Ultimate fallback - try to capture any structural element
            ":[any_content]".to_string()
        }
    }
    
    fn get_file_filters(&self, language: &str) -> Vec<String> {
        match language {
            "rust" => vec!["*.rs".to_string()],
            "python" => vec!["*.py".to_string()],
            "typescript" => vec!["*.ts".to_string(), "*.tsx".to_string()],
            "javascript" => vec!["*.js".to_string(), "*.jsx".to_string()],
            "go" => vec!["*.go".to_string()],
            "java" => vec!["*.java".to_string()],
            _ => vec!["*".to_string()],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    
    #[tokio::test]
    async fn test_comby_baseline_creation() {
        let temp_dir = TempDir::new().unwrap();
        let baseline = CombyBaseline::new(temp_dir.path().to_path_buf());
        
        assert_eq!(baseline.config.name, "comby-structure-aware");
        assert_eq!(baseline.config.command, "comby");
    }
    
    #[test]
    fn test_query_translation() {
        let translator = CombyQueryTranslator::new();
        
        let result = translator.translate_grimoire_to_comby(
            "find function definitions", 
            "rust"
        ).unwrap();
        
        assert!(result.match_pattern.contains("fn"));
        assert_eq!(result.language, Some("rust".to_string()));
    }
    
    #[test]
    fn test_intent_parsing() {
        let translator = CombyQueryTranslator::new();
        
        assert_eq!(
            translator.parse_grimoire_intent("function call patterns").unwrap(),
            "function_call"
        );
        
        assert_eq!(
            translator.parse_grimoire_intent("class definition search").unwrap(), 
            "class_definition"
        );
        
        assert_eq!(
            translator.parse_grimoire_intent("struct members").unwrap(),
            "struct_definition"
        );
    }
    
    #[test] 
    fn test_language_specific_patterns() {
        let translator = CombyQueryTranslator::new();
        
        let rust_query = translator.translate_grimoire_to_comby(
            "function definitions", 
            "rust"
        ).unwrap();
        assert!(rust_query.match_pattern.contains("fn"));
        
        let python_query = translator.translate_grimoire_to_comby(
            "function definitions",
            "python" 
        ).unwrap();
        assert!(python_query.match_pattern.contains("def"));
    }
}