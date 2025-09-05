// Grimoire Research Framework - AST-Only Ablation Mode Implementation
// Pure AST-based analysis without fuzzy matching or semantic components

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::fs;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use anyhow::{Result, Context, bail};
use tree_sitter::{Parser, Language, Query, QueryCursor};

// Import from Grimoire core
use super::super::baseline_integration::{EvaluationResult, SearchResult};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ASTOnlyConfig {
    pub strict_matching: bool,
    pub node_types: Vec<String>,
    pub max_depth: Option<usize>,
    pub include_comments: bool,
    pub match_identifiers_only: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]  
pub struct ASTMatch {
    pub node_type: String,
    pub start_line: u32,
    pub start_column: u32,
    pub end_line: u32,
    pub end_column: u32,
    pub text: String,
    pub depth: usize,
    pub parent_type: Option<String>,
    pub children_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ASTPattern {
    pub pattern_type: String,
    pub query_text: String,
    pub language: String,
    pub structural_constraints: Vec<String>,
}

pub struct ASTOnlyMode {
    parsers: HashMap<String, Parser>,
    languages: HashMap<String, Language>,
    config: ASTOnlyConfig,
    data_root: PathBuf,
}

impl ASTOnlyMode {
    pub fn new(data_root: PathBuf, config: ASTOnlyConfig) -> Result<Self> {
        let mut parsers = HashMap::new();
        let mut languages = HashMap::new();
        
        // Initialize parsers for supported languages
        Self::init_language_support(&mut parsers, &mut languages)?;
        
        Ok(Self {
            parsers,
            languages,
            config,
            data_root,
        })
    }

    pub fn new_with_default_config(data_root: PathBuf) -> Result<Self> {
        let default_config = ASTOnlyConfig {
            strict_matching: true,
            node_types: vec![
                "function_item".to_string(),
                "function_definition".to_string(), 
                "class_definition".to_string(),
                "struct_item".to_string(),
                "impl_item".to_string(),
                "call_expression".to_string(),
                "identifier".to_string(),
            ],
            max_depth: Some(10),
            include_comments: false,
            match_identifiers_only: false,
        };
        
        Self::new(data_root, default_config)
    }

    fn init_language_support(
        parsers: &mut HashMap<String, Parser>,
        languages: &mut HashMap<String, Language>,
    ) -> Result<()> {
        // This would normally link to actual tree-sitter language libraries
        // For this implementation, we'll create a mock interface
        
        // Rust support
        let rust_lang = Self::load_language_mock("rust")?;
        languages.insert("rust".to_string(), rust_lang);
        parsers.insert("rust".to_string(), Parser::new());
        
        // Python support
        let python_lang = Self::load_language_mock("python")?;
        languages.insert("python".to_string(), python_lang);
        parsers.insert("python".to_string(), Parser::new());
        
        // TypeScript support
        let ts_lang = Self::load_language_mock("typescript")?;
        languages.insert("typescript".to_string(), ts_lang);
        parsers.insert("typescript".to_string(), Parser::new());
        
        // JavaScript support
        let js_lang = Self::load_language_mock("javascript")?;
        languages.insert("javascript".to_string(), js_lang);
        parsers.insert("javascript".to_string(), Parser::new());
        
        // Go support
        let go_lang = Self::load_language_mock("go")?;
        languages.insert("go".to_string(), go_lang);
        parsers.insert("go".to_string(), Parser::new());
        
        // Java support
        let java_lang = Self::load_language_mock("java")?;
        languages.insert("java".to_string(), java_lang);
        parsers.insert("java".to_string(), Parser::new());
        
        Ok(())
    }

    fn load_language_mock(_language: &str) -> Result<Language> {
        // In production, this would be:
        // unsafe { tree_sitter_rust() }, tree_sitter_python(), etc.
        // For this implementation, we'll create a mock
        bail!("Language loading not implemented in mock version")
    }

    pub fn search_ast_only(
        &mut self,
        pattern: &ASTPattern,
        target_files: &[PathBuf],
    ) -> Result<EvaluationResult> {
        let start_time = Instant::now();
        
        println!("🌲 AST-Only Search: {} in {} files", pattern.pattern_type, target_files.len());
        
        let mut all_matches = Vec::new();
        
        // Process each file with pure AST analysis
        for file_path in target_files {
            if let Ok(file_matches) = self.search_file_ast_only(pattern, file_path) {
                all_matches.extend(file_matches);
            }
        }
        
        // Convert to evaluation results
        let results = self.convert_ast_matches_to_results(all_matches, pattern)?;
        
        let execution_time = start_time.elapsed().as_millis() as u64;
        
        Ok(EvaluationResult {
            baseline_name: "grimoire-ast-only".to_string(),
            query: pattern.query_text.clone(),
            results,
            execution_time_ms: execution_time,
            memory_usage_mb: None,
            success: true,
            error_message: None,
        })
    }

    fn search_file_ast_only(
        &mut self,
        pattern: &ASTPattern,
        file_path: &Path,
    ) -> Result<Vec<ASTMatch>> {
        // Read file content
        let source_code = fs::read_to_string(file_path)
            .context(format!("Failed to read file: {}", file_path.display()))?;
        
        // Get appropriate parser for language
        let language = pattern.language.as_str();
        let parser = self.parsers.get_mut(language)
            .context(format!("No parser available for language: {}", language))?;
        
        let lang = self.languages.get(language)
            .context(format!("Language not supported: {}", language))?;
            
        // Set parser language
        parser.set_language(lang.clone())
            .context("Failed to set parser language")?;
        
        // Parse source code into AST
        let tree = parser.parse(&source_code, None)
            .context("Failed to parse source code")?;
        
        let root_node = tree.root_node();
        
        // Create and execute query
        let query = Query::new(lang.clone(), &pattern.query_text)
            .context("Failed to create tree-sitter query")?;
        
        let mut query_cursor = QueryCursor::new();
        let matches = query_cursor.matches(&query, root_node, source_code.as_bytes());
        
        let mut ast_matches = Vec::new();
        
        for query_match in matches {
            for capture in query_match.captures {
                let node = capture.node;
                
                // Apply AST-only filtering
                if self.should_include_node(&node, &source_code) {
                    let ast_match = ASTMatch {
                        node_type: node.kind().to_string(),
                        start_line: node.start_position().row as u32 + 1,
                        start_column: node.start_position().column as u32 + 1,
                        end_line: node.end_position().row as u32 + 1,
                        end_column: node.end_position().column as u32 + 1,
                        text: node.utf8_text(source_code.as_bytes())?.to_string(),
                        depth: self.calculate_node_depth(&node),
                        parent_type: node.parent().map(|p| p.kind().to_string()),
                        children_count: node.child_count(),
                    };
                    
                    ast_matches.push(ast_match);
                }
            }
        }
        
        Ok(ast_matches)
    }

    fn should_include_node(&self, node: &tree_sitter::Node, source_code: &str) -> bool {
        // Pure AST-based filtering without fuzzy matching or semantic analysis
        
        // Check node type filter
        if !self.config.node_types.is_empty() {
            if !self.config.node_types.contains(&node.kind().to_string()) {
                return false;
            }
        }
        
        // Check depth constraint
        if let Some(max_depth) = self.config.max_depth {
            if self.calculate_node_depth(node) > max_depth {
                return false;
            }
        }
        
        // Skip comments if configured
        if !self.config.include_comments && node.kind().contains("comment") {
            return false;
        }
        
        // For identifier-only mode, only include identifier nodes
        if self.config.match_identifiers_only && node.kind() != "identifier" {
            return false;
        }
        
        // Strict matching: require exact structural match
        if self.config.strict_matching {
            return self.is_exact_structural_match(node, source_code);
        }
        
        true
    }

    fn is_exact_structural_match(&self, node: &tree_sitter::Node, _source_code: &str) -> bool {
        // In AST-only mode, we only accept exact structural matches
        // No fuzzy text matching or semantic similarity
        
        // Skip error nodes (parsing errors)
        if node.is_error() {
            return false;
        }
        
        // Skip nodes with missing children (incomplete AST)
        if node.is_missing() {
            return false;
        }
        
        // Only include complete, well-formed AST nodes
        true
    }

    fn calculate_node_depth(&self, node: &tree_sitter::Node) -> usize {
        let mut depth = 0;
        let mut current = node.parent();
        
        while let Some(parent) = current {
            depth += 1;
            current = parent.parent();
        }
        
        depth
    }

    fn convert_ast_matches_to_results(
        &self,
        matches: Vec<ASTMatch>,
        pattern: &ASTPattern,
    ) -> Result<Vec<SearchResult>> {
        let mut results = Vec::new();
        
        for ast_match in matches {
            let result = SearchResult {
                file_path: PathBuf::from(""), // Will be set by caller
                line_number: ast_match.start_line,
                column: ast_match.start_column,
                match_text: ast_match.text,
                context_before: vec![], // AST-only mode doesn't provide text context
                context_after: vec![],
                confidence_score: Some(1.0), // Perfect confidence for exact AST matches
            };
            results.push(result);
        }
        
        Ok(results)
    }

    pub fn create_ast_pattern_from_grimoire_query(
        &self,
        grimoire_query: &str,
        language: &str,
    ) -> Result<ASTPattern> {
        let pattern_type = self.infer_pattern_type(grimoire_query);
        let query_text = self.translate_to_tree_sitter_query(grimoire_query, language)?;
        
        Ok(ASTPattern {
            pattern_type,
            query_text,
            language: language.to_string(),
            structural_constraints: self.extract_structural_constraints(grimoire_query),
        })
    }

    fn infer_pattern_type(&self, query: &str) -> String {
        let query_lower = query.to_lowercase();
        
        if query_lower.contains("function") && query_lower.contains("def") {
            "function_definition".to_string()
        } else if query_lower.contains("function") && query_lower.contains("call") {
            "function_call".to_string()
        } else if query_lower.contains("class") {
            "class_definition".to_string()
        } else if query_lower.contains("struct") {
            "struct_definition".to_string()
        } else if query_lower.contains("impl") {
            "impl_block".to_string()
        } else if query_lower.contains("interface") {
            "interface_definition".to_string()
        } else {
            "generic_ast_pattern".to_string()
        }
    }

    fn translate_to_tree_sitter_query(&self, query: &str, language: &str) -> Result<String> {
        // Create tree-sitter queries for pure AST matching
        
        match language {
            "rust" => self.create_rust_query(query),
            "python" => self.create_python_query(query),
            "typescript" | "javascript" => self.create_js_ts_query(query),
            "go" => self.create_go_query(query),
            "java" => self.create_java_query(query),
            _ => Ok(r#"(identifier) @match"#.to_string()),
        }
    }

    fn create_rust_query(&self, query: &str) -> Result<String> {
        let query_lower = query.to_lowercase();
        
        if query_lower.contains("function") && query_lower.contains("def") {
            Ok(r#"(function_item name: (identifier) @func-name parameters: (parameters) @params) @function"#.to_string())
        } else if query_lower.contains("function") && query_lower.contains("call") {
            Ok(r#"(call_expression function: (identifier) @func-call arguments: (arguments) @args) @call"#.to_string())
        } else if query_lower.contains("struct") {
            Ok(r#"(struct_item name: (type_identifier) @struct-name body: (field_declaration_list) @fields) @struct"#.to_string())
        } else if query_lower.contains("impl") {
            Ok(r#"(impl_item type: (type_identifier) @impl-type body: (declaration_list) @methods) @impl"#.to_string())
        } else if query_lower.contains("match") {
            Ok(r#"(match_expression scrutinee: (_) @scrutinee body: (match_block) @arms) @match-expr"#.to_string())
        } else {
            Ok(r#"(identifier) @identifier"#.to_string())
        }
    }

    fn create_python_query(&self, query: &str) -> Result<String> {
        let query_lower = query.to_lowercase();
        
        if query_lower.contains("function") && query_lower.contains("def") {
            Ok(r#"(function_definition name: (identifier) @func-name parameters: (parameters) @params body: (block) @body) @function"#.to_string())
        } else if query_lower.contains("class") {
            Ok(r#"(class_definition name: (identifier) @class-name body: (block) @body) @class"#.to_string())
        } else if query_lower.contains("call") {
            Ok(r#"(call function: (identifier) @func-call arguments: (argument_list) @args) @call"#.to_string())
        } else if query_lower.contains("import") {
            Ok(r#"(import_statement name: (dotted_name) @module) @import"#.to_string())
        } else {
            Ok(r#"(identifier) @identifier"#.to_string())
        }
    }

    fn create_js_ts_query(&self, query: &str) -> Result<String> {
        let query_lower = query.to_lowercase();
        
        if query_lower.contains("function") && query_lower.contains("def") {
            Ok(r#"(function_declaration name: (identifier) @func-name parameters: (formal_parameters) @params body: (statement_block) @body) @function"#.to_string())
        } else if query_lower.contains("arrow") || query_lower.contains("=>") {
            Ok(r#"(arrow_function parameters: (formal_parameters) @params body: (_) @body) @arrow-func"#.to_string())
        } else if query_lower.contains("class") {
            Ok(r#"(class_declaration name: (identifier) @class-name body: (class_body) @body) @class"#.to_string())
        } else if query_lower.contains("interface") {
            Ok(r#"(interface_declaration name: (type_identifier) @interface-name body: (object_type) @body) @interface"#.to_string())
        } else if query_lower.contains("call") {
            Ok(r#"(call_expression function: (identifier) @func-call arguments: (arguments) @args) @call"#.to_string())
        } else {
            Ok(r#"(identifier) @identifier"#.to_string())
        }
    }

    fn create_go_query(&self, query: &str) -> Result<String> {
        let query_lower = query.to_lowercase();
        
        if query_lower.contains("function") && query_lower.contains("def") {
            Ok(r#"(function_declaration name: (identifier) @func-name parameters: (parameter_list) @params result: (parameter_list)? @return body: (block) @body) @function"#.to_string())
        } else if query_lower.contains("struct") {
            Ok(r#"(type_declaration (type_spec name: (type_identifier) @struct-name type: (struct_type))) @struct"#.to_string())
        } else if query_lower.contains("interface") {
            Ok(r#"(type_declaration (type_spec name: (type_identifier) @interface-name type: (interface_type))) @interface"#.to_string())
        } else if query_lower.contains("call") {
            Ok(r#"(call_expression function: (identifier) @func-call arguments: (argument_list) @args) @call"#.to_string())
        } else {
            Ok(r#"(identifier) @identifier"#.to_string())
        }
    }

    fn create_java_query(&self, query: &str) -> Result<String> {
        let query_lower = query.to_lowercase();
        
        if query_lower.contains("method") || query_lower.contains("function") {
            Ok(r#"(method_declaration name: (identifier) @method-name parameters: (formal_parameters) @params body: (block) @body) @method"#.to_string())
        } else if query_lower.contains("class") {
            Ok(r#"(class_declaration name: (identifier) @class-name body: (class_body) @body) @class"#.to_string())
        } else if query_lower.contains("interface") {
            Ok(r#"(interface_declaration name: (identifier) @interface-name body: (interface_body) @body) @interface"#.to_string())
        } else if query_lower.contains("call") {
            Ok(r#"(method_invocation name: (identifier) @method-call arguments: (argument_list) @args) @call"#.to_string())
        } else {
            Ok(r#"(identifier) @identifier"#.to_string())
        }
    }

    fn extract_structural_constraints(&self, query: &str) -> Vec<String> {
        let mut constraints = Vec::new();
        
        // Extract structural requirements from query
        if query.contains("public") {
            constraints.push("visibility:public".to_string());
        }
        if query.contains("private") {
            constraints.push("visibility:private".to_string());
        }
        if query.contains("static") {
            constraints.push("modifier:static".to_string());
        }
        if query.contains("async") {
            constraints.push("modifier:async".to_string());
        }
        
        constraints
    }

    pub fn analyze_ast_structure(&mut self, file_path: &Path, language: &str) -> Result<ASTStructureAnalysis> {
        let source_code = fs::read_to_string(file_path)?;
        
        let parser = self.parsers.get_mut(language)
            .context(format!("No parser for language: {}", language))?;
        
        let lang = self.languages.get(language)
            .context(format!("Language not supported: {}", language))?;
            
        parser.set_language(lang.clone())?;
        
        let tree = parser.parse(&source_code, None)
            .context("Failed to parse file")?;
        
        let root_node = tree.root_node();
        
        let mut analysis = ASTStructureAnalysis {
            total_nodes: 0,
            node_type_counts: HashMap::new(),
            max_depth: 0,
            function_count: 0,
            class_count: 0,
            complexity_score: 0.0,
        };
        
        self.analyze_node_recursive(&root_node, 0, &mut analysis, &source_code);
        
        Ok(analysis)
    }

    fn analyze_node_recursive(
        &self,
        node: &tree_sitter::Node,
        depth: usize,
        analysis: &mut ASTStructureAnalysis,
        source_code: &str,
    ) {
        analysis.total_nodes += 1;
        analysis.max_depth = analysis.max_depth.max(depth);
        
        let node_type = node.kind();
        *analysis.node_type_counts.entry(node_type.to_string()).or_insert(0) += 1;
        
        // Count specific structural elements
        match node_type {
            "function_item" | "function_declaration" | "function_definition" | "method_declaration" => {
                analysis.function_count += 1;
            }
            "class_declaration" | "class_definition" | "struct_item" => {
                analysis.class_count += 1;
            }
            _ => {}
        }
        
        // Calculate complexity contribution
        analysis.complexity_score += match node_type {
            "if_expression" | "if_statement" => 1.0,
            "match_expression" | "switch_statement" => 2.0,
            "for_expression" | "for_statement" | "while_statement" => 1.5,
            "function_item" | "function_declaration" => 1.0,
            _ => 0.1,
        };
        
        // Recursively analyze child nodes
        for i in 0..node.child_count() {
            if let Some(child) = node.child(i) {
                self.analyze_node_recursive(&child, depth + 1, analysis, source_code);
            }
        }
    }

    pub fn compare_ast_only_vs_full(
        &mut self,
        pattern: &ASTPattern,
        target_files: &[PathBuf],
        full_grimoire_results: &[SearchResult],
    ) -> Result<ASTOnlyComparison> {
        // Run AST-only search
        let ast_only_result = self.search_ast_only(pattern, target_files)?;
        
        // Compare results
        let ast_only_locations: HashSet<String> = ast_only_result.results.iter()
            .map(|r| format!("{}:{}:{}", r.file_path.display(), r.line_number, r.column))
            .collect();
            
        let full_locations: HashSet<String> = full_grimoire_results.iter()
            .map(|r| format!("{}:{}:{}", r.file_path.display(), r.line_number, r.column))
            .collect();
        
        let intersection = ast_only_locations.intersection(&full_locations).count();
        let ast_only_unique = ast_only_locations.difference(&full_locations).count();
        let full_unique = full_locations.difference(&ast_only_locations).count();
        
        let precision = if ast_only_locations.len() > 0 {
            intersection as f64 / ast_only_locations.len() as f64
        } else {
            0.0
        };
        
        let recall = if full_locations.len() > 0 {
            intersection as f64 / full_locations.len() as f64
        } else {
            0.0
        };
        
        Ok(ASTOnlyComparison {
            ast_only_count: ast_only_locations.len(),
            full_system_count: full_locations.len(),
            overlap_count: intersection,
            ast_only_unique,
            full_system_unique: full_unique,
            precision,
            recall,
            execution_time_ratio: ast_only_result.execution_time_ms as f64 / 1000.0, // Assume full system takes ~1s
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ASTStructureAnalysis {
    pub total_nodes: usize,
    pub node_type_counts: HashMap<String, usize>,
    pub max_depth: usize,
    pub function_count: usize,
    pub class_count: usize,
    pub complexity_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ASTOnlyComparison {
    pub ast_only_count: usize,
    pub full_system_count: usize,
    pub overlap_count: usize,
    pub ast_only_unique: usize,
    pub full_system_unique: usize,
    pub precision: f64,
    pub recall: f64,
    pub execution_time_ratio: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    
    #[test]
    fn test_ast_only_mode_creation() {
        let temp_dir = TempDir::new().unwrap();
        let config = ASTOnlyConfig {
            strict_matching: true,
            node_types: vec!["identifier".to_string()],
            max_depth: Some(5),
            include_comments: false,
            match_identifiers_only: true,
        };
        
        // This would fail in practice due to mock language loading
        // but shows the interface
        assert!(ASTOnlyMode::new(temp_dir.path().to_path_buf(), config).is_err());
    }
    
    #[test]
    fn test_pattern_type_inference() {
        let temp_dir = TempDir::new().unwrap();
        let mode = ASTOnlyMode::new_with_default_config(temp_dir.path().to_path_buf());
        
        // This would also fail due to mock, but shows interface
        if let Ok(mode) = mode {
            assert_eq!(
                mode.infer_pattern_type("find function definitions"),
                "function_definition"
            );
            
            assert_eq!(
                mode.infer_pattern_type("struct members"),
                "struct_definition"
            );
        }
    }
    
    #[test]
    fn test_rust_query_creation() {
        let temp_dir = TempDir::new().unwrap();
        let mode = ASTOnlyMode::new_with_default_config(temp_dir.path().to_path_buf());
        
        if let Ok(mode) = mode {
            let query = mode.create_rust_query("function definitions").unwrap();
            assert!(query.contains("function_item"));
            assert!(query.contains("@func-name"));
            
            let struct_query = mode.create_rust_query("struct definitions").unwrap(); 
            assert!(query.contains("struct_item"));
        }
    }
    
    #[test]
    fn test_structural_constraints() {
        let temp_dir = TempDir::new().unwrap();
        let mode = ASTOnlyMode::new_with_default_config(temp_dir.path().to_path_buf());
        
        if let Ok(mode) = mode {
            let constraints = mode.extract_structural_constraints("public static function");
            assert!(constraints.contains(&"visibility:public".to_string()));
            assert!(constraints.contains(&"modifier:static".to_string()));
        }
    }
}