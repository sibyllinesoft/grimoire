// Grimoire Research Framework - Tree-sitter Baseline Implementation  
// AST-based parsing foundation for fair baseline comparison

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Instant;
use std::fs;

use serde::{Deserialize, Serialize};
use anyhow::{Result, Context, bail};
use tokio::process::Command as AsyncCommand;
use tokio::io::{AsyncBufReadExt, BufReader};
use regex::Regex;

// Re-export from baseline integration
use crate::baseline_integration::{EvaluationResult, SearchResult, BaselineConfig};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeSitterQuery {
    pub query_text: String,
    pub language: String,
    pub capture_groups: Vec<String>,
    pub predicates: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeSitterMatch {
    pub file: String,
    pub start_line: u32,
    pub start_column: u32,
    pub end_line: u32,
    pub end_column: u32,
    pub node_type: String,
    pub text: String,
    pub captures: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ASTNode {
    pub node_type: String,
    pub start_line: u32,
    pub start_column: u32,
    pub end_line: u32,
    pub end_column: u32,
    pub text: String,
    pub children: Vec<ASTNode>,
}

pub struct TreeSitterBaseline {
    config: BaselineConfig,
    data_root: PathBuf,
    query_translator: TreeSitterQueryTranslator,
    parser_scripts: HashMap<String, PathBuf>,
}

impl TreeSitterBaseline {
    pub fn new(data_root: PathBuf) -> Result<Self> {
        let config = BaselineConfig {
            name: "tree-sitter-ast".to_string(),
            command: "node".to_string(),
            timeout_seconds: 300,
            fairness_constraints: vec![
                "same_ast_representation".to_string(),
                "equivalent_structural_queries".to_string(),
                "identical_syntax_tree_scope".to_string(),
                "equivalent_node_traversal".to_string(),
            ],
            equivalent_queries: HashMap::new(),
        };

        let mut parser_scripts = HashMap::new();
        
        // Set up parser script paths for each language
        let scripts_dir = data_root.join("baselines").join("tree-sitter-scripts");
        parser_scripts.insert("rust".to_string(), scripts_dir.join("rust-parser.js"));
        parser_scripts.insert("python".to_string(), scripts_dir.join("python-parser.js"));
        parser_scripts.insert("typescript".to_string(), scripts_dir.join("typescript-parser.js"));
        parser_scripts.insert("javascript".to_string(), scripts_dir.join("javascript-parser.js"));
        parser_scripts.insert("go".to_string(), scripts_dir.join("go-parser.js"));
        parser_scripts.insert("java".to_string(), scripts_dir.join("java-parser.js"));

        Ok(Self {
            config,
            data_root,
            query_translator: TreeSitterQueryTranslator::new(),
            parser_scripts,
        })
    }

    pub async fn search_ast_patterns(
        &self,
        grimoire_query: &str,
        target_files: &[PathBuf],
        language: &str,
    ) -> Result<EvaluationResult> {
        let start_time = Instant::now();
        
        // Translate Grimoire query to tree-sitter query
        let ts_query = self.query_translator
            .translate_grimoire_to_tree_sitter(grimoire_query, language)?;
        
        println!("🌳 Tree-sitter Query: {} -> {}", grimoire_query, ts_query.query_text);
        
        // Execute tree-sitter search
        let matches = self.execute_tree_sitter_search(&ts_query, target_files, language).await?;
        
        // Convert to evaluation format
        let results = self.convert_matches_to_results(matches)?;
        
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

    async fn execute_tree_sitter_search(
        &self,
        query: &TreeSitterQuery,
        target_files: &[PathBuf],
        language: &str,
    ) -> Result<Vec<TreeSitterMatch>> {
        // Get parser script for language
        let parser_script = self.parser_scripts.get(language)
            .context(format!("No parser script available for language: {}", language))?;

        // Ensure parser script exists, create if needed
        self.ensure_parser_script(parser_script, language).await?;

        let mut all_matches = Vec::new();

        // Process files in batches
        for file_batch in target_files.chunks(20) {
            let matches = self.execute_tree_sitter_batch(query, file_batch, parser_script).await?;
            all_matches.extend(matches);
        }

        Ok(all_matches)
    }

    async fn execute_tree_sitter_batch(
        &self,
        query: &TreeSitterQuery,
        files: &[PathBuf],
        parser_script: &Path,
    ) -> Result<Vec<TreeSitterMatch>> {
        let mut cmd = AsyncCommand::new(&self.config.command);
        
        // Build Node.js command to run tree-sitter parser
        cmd.arg(parser_script)
            .arg("--query")
            .arg(&query.query_text)
            .arg("--language")
            .arg(&query.language)
            .arg("--files");
        
        // Add file arguments
        for file in files {
            cmd.arg(file.to_string_lossy().as_ref());
        }
        
        cmd.stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        
        let mut child = cmd.spawn()
            .context("Failed to spawn tree-sitter parser process")?;
        
        // Read JSON output
        let stdout = child.stdout.take()
            .context("Failed to capture parser stdout")?;
        
        let reader = BufReader::new(stdout);
        let mut lines = reader.lines();
        
        let mut matches = Vec::new();
        
        while let Some(line) = lines.next_line().await? {
            if let Ok(ts_match) = serde_json::from_str::<TreeSitterMatch>(&line) {
                matches.push(ts_match);
            }
        }
        
        // Wait for completion
        let status = child.wait().await?;
        
        if !status.success() {
            bail!("Tree-sitter parser failed with exit code: {:?}", status.code());
        }
        
        Ok(matches)
    }

    async fn ensure_parser_script(&self, script_path: &Path, language: &str) -> Result<()> {
        if !script_path.exists() {
            // Create directory if needed
            if let Some(parent) = script_path.parent() {
                tokio::fs::create_dir_all(parent).await?;
            }
            
            // Generate parser script for this language
            let script_content = self.generate_parser_script(language)?;
            tokio::fs::write(script_path, script_content).await?;
        }
        
        Ok(())
    }

    fn generate_parser_script(&self, language: &str) -> Result<String> {
        // Generate Node.js script that uses tree-sitter to parse files
        let parser_module = match language {
            "rust" => "tree-sitter-rust",
            "python" => "tree-sitter-python",
            "typescript" => "tree-sitter-typescript",
            "javascript" => "tree-sitter-javascript",
            "go" => "tree-sitter-go",
            "java" => "tree-sitter-java",
            _ => bail!("Unsupported language: {}", language),
        };

        let script = format!(r#"#!/usr/bin/env node
// Auto-generated Tree-sitter parser script for {}

const Parser = require('tree-sitter');
const Language = require('{}');
const fs = require('fs');
const path = require('path');

const parser = new Parser();
parser.setLanguage(Language);

// Parse command line arguments
const args = process.argv.slice(2);
let query = '';
let language = '{}';
let files = [];
let i = 0;

while (i < args.length) {{
    if (args[i] === '--query') {{
        query = args[i + 1];
        i += 2;
    }} else if (args[i] === '--language') {{
        language = args[i + 1];
        i += 2;
    }} else if (args[i] === '--files') {{
        files = args.slice(i + 1);
        break;
    }} else {{
        i++;
    }}
}}

if (!query) {{
    console.error('Error: --query parameter is required');
    process.exit(1);
}}

if (files.length === 0) {{
    console.error('Error: No files specified');
    process.exit(1);
}}

// Execute tree-sitter query on each file
async function processFiles() {{
    for (const filePath of files) {{
        try {{
            const sourceCode = fs.readFileSync(filePath, 'utf8');
            const tree = parser.parse(sourceCode);
            
            // Execute query
            const Query = Language.Query || require('tree-sitter-query');
            const tsQuery = new Query(Language, query);
            const captures = tsQuery.captures(tree.rootNode);
            
            // Output matches as JSON lines
            for (const capture of captures) {{
                const match = {{
                    file: filePath,
                    start_line: capture.node.startPosition.row + 1,
                    start_column: capture.node.startPosition.column + 1,
                    end_line: capture.node.endPosition.row + 1,
                    end_column: capture.node.endPosition.column + 1,
                    node_type: capture.node.type,
                    text: capture.node.text,
                    capture_name: capture.name
                }};
                
                console.log(JSON.stringify(match));
            }}
        }} catch (error) {{
            // Skip files that can't be parsed
            continue;
        }}
    }}
}}

processFiles().catch(error => {{
    console.error('Parser error:', error.message);
    process.exit(1);
}});
"#, language, parser_module, language);

        Ok(script)
    }

    fn convert_matches_to_results(&self, matches: Vec<TreeSitterMatch>) -> Result<Vec<SearchResult>> {
        let mut results = Vec::new();
        
        for ts_match in matches {
            let result = SearchResult {
                file_path: PathBuf::from(&ts_match.file),
                line_number: ts_match.start_line,
                column: ts_match.start_column,
                match_text: ts_match.text,
                context_before: vec![],
                context_after: vec![],
                confidence_score: Some(1.0), // Perfect confidence for AST matches
            };
            results.push(result);
        }
        
        Ok(results)
    }

    pub async fn extract_ast_structure(&self, file_path: &Path, language: &str) -> Result<ASTNode> {
        let parser_script = self.parser_scripts.get(language)
            .context(format!("No parser available for language: {}", language))?;

        self.ensure_parser_script(parser_script, language).await?;

        // Generate AST extraction script
        let extract_script = self.generate_ast_extraction_script(language)?;
        let script_path = self.data_root.join("temp_ast_extractor.js");
        tokio::fs::write(&script_path, extract_script).await?;

        let output = AsyncCommand::new(&self.config.command)
            .arg(&script_path)
            .arg(file_path.to_string_lossy().as_ref())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .output()
            .await
            .context("Failed to execute AST extractor")?;

        // Cleanup temp script
        let _ = tokio::fs::remove_file(script_path).await;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            bail!("AST extraction failed: {}", stderr);
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        let ast_node: ASTNode = serde_json::from_str(&stdout)
            .context("Failed to parse AST JSON output")?;

        Ok(ast_node)
    }

    fn generate_ast_extraction_script(&self, language: &str) -> Result<String> {
        let parser_module = match language {
            "rust" => "tree-sitter-rust",
            "python" => "tree-sitter-python", 
            "typescript" => "tree-sitter-typescript",
            "javascript" => "tree-sitter-javascript",
            "go" => "tree-sitter-go",
            "java" => "tree-sitter-java",
            _ => bail!("Unsupported language: {}", language),
        };

        let script = format!(r#"#!/usr/bin/env node
// AST extraction script for {}

const Parser = require('tree-sitter');
const Language = require('{}');
const fs = require('fs');

const parser = new Parser();
parser.setLanguage(Language);

const filePath = process.argv[2];
if (!filePath) {{
    console.error('Error: File path required');
    process.exit(1);
}}

function nodeToJson(node) {{
    const result = {{
        node_type: node.type,
        start_line: node.startPosition.row + 1,
        start_column: node.startPosition.column + 1,
        end_line: node.endPosition.row + 1,
        end_column: node.endPosition.column + 1,
        text: node.text.length > 200 ? node.text.substring(0, 200) + '...' : node.text,
        children: []
    }};
    
    for (let i = 0; i < node.childCount; i++) {{
        result.children.push(nodeToJson(node.child(i)));
    }}
    
    return result;
}}

try {{
    const sourceCode = fs.readFileSync(filePath, 'utf8');
    const tree = parser.parse(sourceCode);
    const ast = nodeToJson(tree.rootNode);
    
    console.log(JSON.stringify(ast, null, 2));
}} catch (error) {{
    console.error('Error:', error.message);
    process.exit(1);
}}
"#, language, parser_module);

        Ok(script)
    }

    pub async fn validate_ast_equivalence(
        &self,
        grimoire_results: &[SearchResult],
        tree_sitter_results: &[SearchResult],
    ) -> Result<f64> {
        // Compare AST-level structural equivalence
        let grimoire_nodes: HashSet<String> = grimoire_results.iter()
            .map(|r| format!("{}:{}:{}", r.file_path.display(), r.line_number, r.column))
            .collect();
            
        let ts_nodes: HashSet<String> = tree_sitter_results.iter()
            .map(|r| format!("{}:{}:{}", r.file_path.display(), r.line_number, r.column))
            .collect();
        
        if grimoire_nodes.is_empty() && ts_nodes.is_empty() {
            return Ok(1.0);
        }
        
        let intersection = grimoire_nodes.intersection(&ts_nodes).count();
        let union = grimoire_nodes.union(&ts_nodes).count();
        
        Ok(intersection as f64 / union as f64)
    }

    pub async fn benchmark_ast_queries(
        &self,
        test_queries: &[String],
        target_repositories: &[PathBuf],
    ) -> Result<Vec<EvaluationResult>> {
        let mut results = Vec::new();
        
        for query in test_queries {
            for repo in target_repositories {
                // Find source files in repository
                let source_files = self.find_source_files(repo).await?;
                
                if !source_files.is_empty() {
                    let language = self.infer_language(&source_files);
                    let result = self.search_ast_patterns(query, &source_files, &language).await?;
                    results.push(result);
                }
            }
        }
        
        Ok(results)
    }

    async fn find_source_files(&self, directory: &Path) -> Result<Vec<PathBuf>> {
        let mut files = Vec::new();
        let extensions = ["rs", "py", "ts", "js", "go", "java"];
        
        let mut stack = vec![directory.to_path_buf()];
        
        while let Some(current_dir) = stack.pop() {
            let mut entries = tokio::fs::read_dir(current_dir).await?;
            
            while let Some(entry) = entries.next_entry().await? {
                let path = entry.path();
                
                if path.is_file() {
                    if let Some(ext) = path.extension() {
                        let ext_str = ext.to_string_lossy().to_lowercase();
                        if extensions.contains(&ext_str.as_str()) {
                            files.push(path);
                        }
                    }
                } else if path.is_dir() {
                    // Skip common non-source directories
                    let dir_name = path.file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("");
                        
                    if !["target", "node_modules", ".git", "build", "dist"].contains(&dir_name) {
                        stack.push(path);
                    }
                }
            }
        }
        
        Ok(files)
    }

    fn infer_language(&self, files: &[PathBuf]) -> String {
        let mut ext_counts = HashMap::new();
        
        for file in files.iter().take(100) { // Sample first 100 files
            if let Some(ext) = file.extension() {
                let ext_str = ext.to_string_lossy().to_lowercase();
                *ext_counts.entry(ext_str).or_insert(0) += 1;
            }
        }
        
        // Find most common extension
        if let Some((most_common, _)) = ext_counts.iter().max_by_key(|(_, &count)| count) {
            match most_common.as_str() {
                "rs" => "rust",
                "py" => "python",
                "ts" => "typescript",
                "js" => "javascript",
                "go" => "go",
                "java" => "java",
                _ => "generic",
            }.to_string()
        } else {
            "generic".to_string()
        }
    }
}

pub struct TreeSitterQueryTranslator {
    pattern_mappings: HashMap<String, HashMap<String, String>>,
}

impl TreeSitterQueryTranslator {
    pub fn new() -> Self {
        let mut pattern_mappings = HashMap::new();
        
        // Rust patterns
        let mut rust_patterns = HashMap::new();
        rust_patterns.insert("function_definition".to_string(), 
            r#"(function_item name: (identifier) @func-name) @function"#.to_string());
        rust_patterns.insert("function_call".to_string(),
            r#"(call_expression function: (identifier) @func-call)"#.to_string());
        rust_patterns.insert("struct_definition".to_string(),
            r#"(struct_item name: (type_identifier) @struct-name) @struct"#.to_string());
        rust_patterns.insert("impl_block".to_string(),
            r#"(impl_item type: (type_identifier) @impl-type) @impl"#.to_string());
        rust_patterns.insert("match_expression".to_string(),
            r#"(match_expression) @match"#.to_string());
        pattern_mappings.insert("rust".to_string(), rust_patterns);
        
        // Python patterns
        let mut python_patterns = HashMap::new();
        python_patterns.insert("function_definition".to_string(),
            r#"(function_definition name: (identifier) @func-name) @function"#.to_string());
        python_patterns.insert("function_call".to_string(),
            r#"(call function: (identifier) @func-call) @call"#.to_string());
        python_patterns.insert("class_definition".to_string(),
            r#"(class_definition name: (identifier) @class-name) @class"#.to_string());
        python_patterns.insert("import_statement".to_string(),
            r#"(import_statement name: (dotted_name) @import-name) @import"#.to_string());
        pattern_mappings.insert("python".to_string(), python_patterns);
        
        // TypeScript patterns
        let mut ts_patterns = HashMap::new();
        ts_patterns.insert("function_definition".to_string(),
            r#"(function_declaration name: (identifier) @func-name) @function"#.to_string());
        ts_patterns.insert("interface_definition".to_string(),
            r#"(interface_declaration name: (type_identifier) @interface-name) @interface"#.to_string());
        ts_patterns.insert("arrow_function".to_string(),
            r#"(arrow_function) @arrow-func"#.to_string());
        ts_patterns.insert("type_annotation".to_string(),
            r#"(type_annotation) @type-annot"#.to_string());
        pattern_mappings.insert("typescript".to_string(), ts_patterns);
        
        Self {
            pattern_mappings,
        }
    }
    
    pub fn translate_grimoire_to_tree_sitter(&self, grimoire_query: &str, language: &str) -> Result<TreeSitterQuery> {
        let intent = self.parse_intent(grimoire_query)?;
        
        let query_text = if let Some(lang_patterns) = self.pattern_mappings.get(language) {
            lang_patterns.get(&intent)
                .cloned()
                .unwrap_or_else(|| self.create_generic_query(grimoire_query))
        } else {
            self.create_generic_query(grimoire_query)
        };
        
        Ok(TreeSitterQuery {
            query_text,
            language: language.to_string(),
            capture_groups: vec!["@match".to_string()],
            predicates: vec![],
        })
    }
    
    fn parse_intent(&self, query: &str) -> Result<String> {
        let query_lower = query.to_lowercase();
        
        if query_lower.contains("function") && query_lower.contains("def") {
            Ok("function_definition".to_string())
        } else if query_lower.contains("function") && query_lower.contains("call") {
            Ok("function_call".to_string())
        } else if query_lower.contains("class") && query_lower.contains("def") {
            Ok("class_definition".to_string())
        } else if query_lower.contains("struct") {
            Ok("struct_definition".to_string())
        } else if query_lower.contains("interface") {
            Ok("interface_definition".to_string())
        } else if query_lower.contains("impl") {
            Ok("impl_block".to_string())
        } else if query_lower.contains("match") {
            Ok("match_expression".to_string())
        } else if query_lower.contains("import") {
            Ok("import_statement".to_string())
        } else {
            Ok("generic_pattern".to_string())
        }
    }
    
    fn create_generic_query(&self, _query: &str) -> String {
        // Fallback query that matches identifiers
        r#"(identifier) @match"#.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    
    #[tokio::test]
    async fn test_tree_sitter_baseline_creation() {
        let temp_dir = TempDir::new().unwrap();
        let baseline = TreeSitterBaseline::new(temp_dir.path().to_path_buf()).unwrap();
        
        assert_eq!(baseline.config.name, "tree-sitter-ast");
        assert!(baseline.parser_scripts.contains_key("rust"));
        assert!(baseline.parser_scripts.contains_key("python"));
    }
    
    #[test]
    fn test_query_translation() {
        let translator = TreeSitterQueryTranslator::new();
        
        let result = translator.translate_grimoire_to_tree_sitter(
            "find function definitions",
            "rust"
        ).unwrap();
        
        assert!(result.query_text.contains("function_item"));
        assert_eq!(result.language, "rust");
    }
    
    #[test]
    fn test_intent_parsing() {
        let translator = TreeSitterQueryTranslator::new();
        
        assert_eq!(
            translator.parse_intent("function definition search").unwrap(),
            "function_definition"
        );
        
        assert_eq!(
            translator.parse_intent("struct members").unwrap(),
            "struct_definition"
        );
        
        assert_eq!(
            translator.parse_intent("interface methods").unwrap(),
            "interface_definition"
        );
    }
    
    #[tokio::test]
    async fn test_parser_script_generation() {
        let temp_dir = TempDir::new().unwrap();
        let baseline = TreeSitterBaseline::new(temp_dir.path().to_path_buf()).unwrap();
        
        let script_content = baseline.generate_parser_script("rust").unwrap();
        
        assert!(script_content.contains("tree-sitter-rust"));
        assert!(script_content.contains("parser.setLanguage"));
        assert!(script_content.contains("Query"));
    }
}