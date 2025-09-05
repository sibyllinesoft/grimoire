//! Common test utilities and fixtures for the grimoire lens toolkit
//!
//! This module provides shared test infrastructure including:
//! - Mock SPI servers for isolated testing
//! - Golden file management for deterministic output validation
//! - Test data generators and fixtures
//! - Cross-language testing utilities
//! - Budget and performance testing helpers

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Once;
use tempfile::TempDir;
use tokio::process::Command;
use tracing::{debug, info, warn};

/// Initialize tracing for tests - called once per test run
static INIT_TRACING: Once = Once::new();

pub fn init_test_tracing() {
    INIT_TRACING.call_once(|| {
        let subscriber = tracing_subscriber::FmtSubscriber::builder()
            .with_max_level(tracing::Level::DEBUG)
            .with_test_writer()
            .finish();
        let _ = tracing::subscriber::set_global_default(subscriber);
    });
}

/// Mock SPI server for testing lens tools in isolation
pub struct MockSpiServer {
    pub port: u16,
    pub base_url: String,
    server_handle: Option<wiremock::MockServer>,
}

impl MockSpiServer {
    /// Create a new mock SPI server on a random port
    pub async fn new() -> Result<Self> {
        let mock_server = wiremock::MockServer::start().await;
        let port = mock_server.address().port();
        let base_url = format!("http://127.0.0.1:{}/v1/spi", port);
        
        Ok(Self {
            port,
            base_url,
            server_handle: Some(mock_server),
        })
    }

    /// Register a mock search endpoint that returns deterministic results
    pub async fn register_search_mock(&self, request_pattern: SearchMockPattern, response: SpiSearchResponse) -> Result<()> {
        if let Some(server) = &self.server_handle {
            use wiremock::{Mock, ResponseTemplate};
            use wiremock::matchers::{method, path, body_json_schema};

            Mock::given(method("POST"))
                .and(path("/v1/spi/search"))
                .and(request_pattern.into_matcher())
                .respond_with(ResponseTemplate::new(200).set_body_json(response))
                .mount(server)
                .await;
        }
        Ok(())
    }

    /// Register a timeout scenario for budget testing
    pub async fn register_timeout_mock(&self, delay_ms: u64) -> Result<()> {
        if let Some(server) = &self.server_handle {
            use wiremock::{Mock, ResponseTemplate};
            use wiremock::matchers::{method, path};
            use std::time::Duration;

            Mock::given(method("POST"))
                .and(path("/v1/spi/search"))
                .respond_with(
                    ResponseTemplate::new(408)
                        .set_delay(Duration::from_millis(delay_ms))
                        .set_body_json(serde_json::json!({
                            "error": "timeout",
                            "message": "Request exceeded budget"
                        }))
                )
                .mount(server)
                .await;
        }
        Ok(())
    }
}

/// Pattern for matching search requests in mocks
#[derive(Debug, Clone)]
pub struct SearchMockPattern {
    pub query: Option<String>,
    pub mode: Option<String>,
    pub limit: Option<u32>,
}

impl SearchMockPattern {
    pub fn new() -> Self {
        Self {
            query: None,
            mode: None,
            limit: None,
        }
    }

    pub fn with_query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }

    pub fn with_mode(mut self, mode: impl Into<String>) -> Self {
        self.mode = Some(mode.into());
        self
    }

    pub fn with_limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    fn into_matcher(self) -> impl wiremock::Match {
        wiremock::matchers::body_json(move |body: &serde_json::Value| {
            if let Some(expected_query) = &self.query {
                if body.get("q").and_then(|v| v.as_str()) != Some(expected_query) {
                    return false;
                }
            }
            if let Some(expected_mode) = &self.mode {
                if body.get("mode").and_then(|v| v.as_str()) != Some(expected_mode) {
                    return false;
                }
            }
            if let Some(expected_limit) = self.limit {
                if body.get("k").and_then(|v| v.as_u64()) != Some(expected_limit as u64) {
                    return false;
                }
            }
            true
        })
    }
}

/// Mock SPI search response for testing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpiSearchResponse {
    pub hits: Vec<SearchHit>,
    pub total: u32,
    pub latency_ms: LatencyBreakdown,
    pub refs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub file: String,
    pub line: u32,
    pub col: u32,
    pub score: f64,
    pub snippet: Option<String>,
    pub why: Option<String>,
    pub lang: Option<String>,
    pub symbol_kind: Option<String>,
    pub context_before: Option<String>,
    pub context_after: Option<String>,
    pub ast_path: Option<String>,
    pub pattern_type: Option<String>,
    pub symbol_name: Option<String>,
    pub signature: Option<String>,
    pub reference: Option<String>,
    pub source_hash: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatencyBreakdown {
    pub total: u32,
    pub stage_a: u32,
    pub stage_b: u32,
    pub stage_c: u32,
}

impl Default for SpiSearchResponse {
    fn default() -> Self {
        Self {
            hits: vec![
                SearchHit {
                    file: "src/main.rs".to_string(),
                    line: 10,
                    col: 1,
                    score: 0.95,
                    snippet: Some("fn main() {".to_string()),
                    why: Some("exact match".to_string()),
                    lang: Some("rust".to_string()),
                    symbol_kind: Some("function".to_string()),
                    context_before: Some("// Main entry point".to_string()),
                    context_after: Some("    println!(\"Hello, world!\");".to_string()),
                    ast_path: Some("SourceFile.ItemList.Item.Function".to_string()),
                    pattern_type: Some("identifier".to_string()),
                    symbol_name: Some("main".to_string()),
                    signature: Some("fn main()".to_string()),
                    reference: Some("rust:main:src/main.rs:10:1".to_string()),
                    source_hash: Some("abc123def456".to_string()),
                }
            ],
            total: 1,
            latency_ms: LatencyBreakdown {
                total: 42,
                stage_a: 10,
                stage_b: 20,
                stage_c: 12,
            },
            refs: vec!["rust:main:src/main.rs:10:1".to_string()],
        }
    }
}

/// Golden file testing utilities for deterministic output validation
pub struct GoldenFile {
    path: PathBuf,
    content: String,
}

impl GoldenFile {
    /// Load or create a golden file for the given test name
    pub fn new(test_name: &str, tool_name: &str) -> Result<Self> {
        let golden_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("test_data")
            .join("golden");
        std::fs::create_dir_all(&golden_dir)?;
        
        let path = golden_dir.join(format!("{}_{}.json", tool_name, test_name));
        let content = if path.exists() {
            std::fs::read_to_string(&path)?
        } else {
            String::new()
        };
        
        Ok(Self { path, content })
    }

    /// Assert that the given output matches the golden file
    pub fn assert_matches(&self, actual_output: &str) -> Result<()> {
        if self.content.is_empty() {
            // Golden file doesn't exist - create it
            warn!("Golden file {:?} doesn't exist, creating it", self.path);
            std::fs::write(&self.path, actual_output)?;
            return Ok(());
        }

        // Parse both as JSON for semantic comparison
        let expected: serde_json::Value = serde_json::from_str(&self.content)
            .context("Failed to parse golden file as JSON")?;
        let actual: serde_json::Value = serde_json::from_str(actual_output)
            .context("Failed to parse actual output as JSON")?;

        if expected != actual {
            // Pretty print the diff for debugging
            eprintln!("Golden file mismatch for {:?}", self.path);
            eprintln!("Expected:\n{}", serde_json::to_string_pretty(&expected)?);
            eprintln!("Actual:\n{}", serde_json::to_string_pretty(&actual)?);
            anyhow::bail!("Output does not match golden file");
        }

        Ok(())
    }

    /// Update the golden file with new content (for golden file regeneration)
    pub fn update(&self, new_content: &str) -> Result<()> {
        std::fs::write(&self.path, new_content)?;
        Ok(())
    }
}

/// Test repository generator for creating sample code repositories
pub struct TestRepo {
    pub temp_dir: TempDir,
    pub path: PathBuf,
    pub languages: Vec<Language>,
}

#[derive(Debug, Clone)]
pub enum Language {
    Rust,
    JavaScript,
    TypeScript,
    Python,
    Go,
    Java,
}

impl Language {
    pub fn extension(&self) -> &'static str {
        match self {
            Language::Rust => "rs",
            Language::JavaScript => "js",
            Language::TypeScript => "ts",
            Language::Python => "py",
            Language::Go => "go",
            Language::Java => "java",
        }
    }

    pub fn sample_code(&self) -> &'static str {
        match self {
            Language::Rust => {
                r#"// Sample Rust code for testing
use std::collections::HashMap;

/// A sample function that demonstrates various Rust patterns
pub fn sample_function(input: &str) -> Result<HashMap<String, i32>, String> {
    let mut map = HashMap::new();
    
    for (i, line) in input.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        map.insert(format!("line_{}", i), line.len() as i32);
    }
    
    if map.is_empty() {
        Err("No non-empty lines found".to_string())
    } else {
        Ok(map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sample_function() {
        let input = "hello\nworld\n\n";
        let result = sample_function(input).unwrap();
        assert_eq!(result.len(), 2);
    }
}
"#
            }
            Language::Python => {
                r#"""Sample Python code for testing"""
from typing import Dict, List, Optional
import re

class SampleClass:
    """A sample class that demonstrates various Python patterns"""
    
    def __init__(self, name: str):
        self.name = name
        self._data: Dict[str, int] = {}
    
    def process_text(self, text: str) -> Dict[str, int]:
        """Process text and return word counts"""
        words = re.findall(r'\w+', text.lower())
        word_counts = {}
        
        for word in words:
            word_counts[word] = word_counts.get(word, 0) + 1
        
        self._data.update(word_counts)
        return word_counts
    
    def get_stats(self) -> Dict[str, int]:
        """Get statistics about processed data"""
        if not self._data:
            return {"total_words": 0, "unique_words": 0}
        
        return {
            "total_words": sum(self._data.values()),
            "unique_words": len(self._data)
        }

def sample_function(items: List[str]) -> Optional[str]:
    """Sample function for testing purposes"""
    if not items:
        return None
    
    return max(items, key=len)
"#
            }
            Language::JavaScript => {
                r#"// Sample JavaScript code for testing
const util = require('util');

/**
 * A sample class that demonstrates various JavaScript patterns
 */
class SampleClass {
    constructor(name) {
        this.name = name;
        this.data = new Map();
    }

    /**
     * Process an array of items asynchronously
     * @param {Array<string>} items - Items to process
     * @returns {Promise<Object>} Processing results
     */
    async processItems(items) {
        const results = {};
        
        for (const [index, item] of items.entries()) {
            if (typeof item !== 'string') {
                continue;
            }
            
            // Simulate async processing
            await new Promise(resolve => setTimeout(resolve, 1));
            
            results[`item_${index}`] = {
                length: item.length,
                words: item.split(/\s+/).length,
                uppercased: item.toUpperCase()
            };
        }
        
        return results;
    }

    /**
     * Get sample statistics
     * @returns {Object} Statistics object
     */
    getStats() {
        return {
            name: this.name,
            dataSize: this.data.size,
            timestamp: new Date().toISOString()
        };
    }
}

/**
 * Sample function for testing purposes
 * @param {string} input - Input string
 * @returns {string} Processed output
 */
function sampleFunction(input) {
    if (!input || typeof input !== 'string') {
        throw new Error('Invalid input: expected non-empty string');
    }
    
    return input
        .split('\n')
        .map(line => line.trim())
        .filter(line => line.length > 0)
        .map((line, index) => `${index + 1}: ${line}`)
        .join('\n');
}

module.exports = {
    SampleClass,
    sampleFunction
};
"#
            }
            Language::TypeScript => {
                r#"// Sample TypeScript code for testing
interface SampleConfig {
    name: string;
    timeout: number;
    options?: Record<string, unknown>;
}

interface ProcessResult<T> {
    success: boolean;
    data?: T;
    error?: string;
    metadata: {
        timestamp: Date;
        processingTime: number;
    };
}

/**
 * A sample class that demonstrates various TypeScript patterns
 */
export class SampleClass<T extends string | number> {
    private readonly config: SampleConfig;
    private data: Map<string, T> = new Map();

    constructor(config: SampleConfig) {
        this.config = { ...config };
    }

    /**
     * Process items with type safety and error handling
     */
    async processItems(items: T[]): Promise<ProcessResult<Map<string, T>>> {
        const startTime = Date.now();
        
        try {
            const processedData = new Map<string, T>();
            
            for (const [index, item] of items.entries()) {
                const key = `item_${index}`;
                processedData.set(key, item);
                this.data.set(key, item);
            }
            
            return {
                success: true,
                data: processedData,
                metadata: {
                    timestamp: new Date(),
                    processingTime: Date.now() - startTime
                }
            };
        } catch (error) {
            return {
                success: false,
                error: error instanceof Error ? error.message : 'Unknown error',
                metadata: {
                    timestamp: new Date(),
                    processingTime: Date.now() - startTime
                }
            };
        }
    }

    /**
     * Get configuration with type safety
     */
    getConfig(): Readonly<SampleConfig> {
        return { ...this.config };
    }

    /**
     * Generic utility function for testing
     */
    transform<U>(transformer: (value: T) => U): U[] {
        return Array.from(this.data.values()).map(transformer);
    }
}

/**
 * Sample function with union types and optional parameters
 */
export function sampleFunction(
    input: string | number,
    options: { format?: 'json' | 'text'; strict?: boolean } = {}
): string {
    const { format = 'text', strict = false } = options;
    
    if (typeof input === 'number') {
        return format === 'json' 
            ? JSON.stringify({ type: 'number', value: input })
            : `Number: ${input}`;
    }
    
    if (strict && input.trim().length === 0) {
        throw new Error('Empty string not allowed in strict mode');
    }
    
    return format === 'json'
        ? JSON.stringify({ type: 'string', value: input, length: input.length })
        : `String: "${input}" (${input.length} chars)`;
}
"#
            }
            Language::Go => {
                r#"// Sample Go code for testing
package main

import (
    "encoding/json"
    "errors"
    "fmt"
    "strings"
    "time"
)

// SampleConfig represents configuration for the sample processor
type SampleConfig struct {
    Name    string                 `json:"name"`
    Timeout time.Duration          `json:"timeout"`
    Options map[string]interface{} `json:"options,omitempty"`
}

// ProcessResult represents the result of processing operations
type ProcessResult struct {
    Success       bool                   `json:"success"`
    Data          map[string]interface{} `json:"data,omitempty"`
    Error         string                 `json:"error,omitempty"`
    ProcessingTime time.Duration          `json:"processing_time"`
    Timestamp     time.Time             `json:"timestamp"`
}

// SampleProcessor demonstrates various Go patterns
type SampleProcessor struct {
    config SampleConfig
    data   map[string]interface{}
}

// NewSampleProcessor creates a new sample processor instance
func NewSampleProcessor(config SampleConfig) *SampleProcessor {
    return &SampleProcessor{
        config: config,
        data:   make(map[string]interface{}),
    }
}

// ProcessItems processes a slice of items with error handling
func (sp *SampleProcessor) ProcessItems(items []string) (*ProcessResult, error) {
    startTime := time.Now()
    
    if len(items) == 0 {
        return nil, errors.New("no items to process")
    }
    
    processedData := make(map[string]interface{})
    
    for i, item := range items {
        if strings.TrimSpace(item) == "" {
            continue
        }
        
        key := fmt.Sprintf("item_%d", i)
        processedData[key] = map[string]interface{}{
            "original":    item,
            "length":      len(item),
            "words":       len(strings.Fields(item)),
            "uppercased":  strings.ToUpper(item),
        }
        
        sp.data[key] = item
    }
    
    return &ProcessResult{
        Success:        true,
        Data:           processedData,
        ProcessingTime: time.Since(startTime),
        Timestamp:      time.Now(),
    }, nil
}

// GetStats returns statistics about the processor
func (sp *SampleProcessor) GetStats() map[string]interface{} {
    return map[string]interface{}{
        "config_name": sp.config.Name,
        "data_count":  len(sp.data),
        "timestamp":   time.Now(),
    }
}

// SampleFunction demonstrates a standalone function with multiple return values
func SampleFunction(input string) (string, error) {
    if input == "" {
        return "", errors.New("input cannot be empty")
    }
    
    lines := strings.Split(input, "\n")
    var processed []string
    
    for i, line := range lines {
        trimmed := strings.TrimSpace(line)
        if trimmed != "" {
            processed = append(processed, fmt.Sprintf("%d: %s", i+1, trimmed))
        }
    }
    
    if len(processed) == 0 {
        return "", errors.New("no non-empty lines found")
    }
    
    return strings.Join(processed, "\n"), nil
}

func main() {
    config := SampleConfig{
        Name:    "sample-processor",
        Timeout: 5 * time.Second,
        Options: map[string]interface{}{
            "debug": true,
        },
    }
    
    processor := NewSampleProcessor(config)
    items := []string{"hello", "world", "", "test"}
    
    result, err := processor.ProcessItems(items)
    if err != nil {
        fmt.Printf("Error: %v\n", err)
        return
    }
    
    jsonData, _ := json.MarshalIndent(result, "", "  ")
    fmt.Println(string(jsonData))
}
"#
            }
            Language::Java => {
                r#"// Sample Java code for testing
package com.example.sample;

import java.time.LocalDateTime;
import java.time.Duration;
import java.util.*;
import java.util.stream.Collectors;
import com.fasterxml.jackson.annotation.JsonProperty;

/**
 * Sample configuration class demonstrating Java patterns
 */
public class SampleConfig {
    @JsonProperty("name")
    private final String name;
    
    @JsonProperty("timeout")
    private final long timeout;
    
    @JsonProperty("options")
    private final Map<String, Object> options;

    public SampleConfig(String name, long timeout, Map<String, Object> options) {
        this.name = Objects.requireNonNull(name, "name cannot be null");
        this.timeout = timeout;
        this.options = options != null ? new HashMap<>(options) : new HashMap<>();
    }

    // Getters
    public String getName() { return name; }
    public long getTimeout() { return timeout; }
    public Map<String, Object> getOptions() { return new HashMap<>(options); }
}

/**
 * Process result wrapper with generic support
 */
public class ProcessResult<T> {
    @JsonProperty("success")
    private final boolean success;
    
    @JsonProperty("data")
    private final T data;
    
    @JsonProperty("error")
    private final String error;
    
    @JsonProperty("processing_time")
    private final long processingTimeMs;
    
    @JsonProperty("timestamp")
    private final LocalDateTime timestamp;

    private ProcessResult(boolean success, T data, String error, long processingTimeMs) {
        this.success = success;
        this.data = data;
        this.error = error;
        this.processingTimeMs = processingTimeMs;
        this.timestamp = LocalDateTime.now();
    }

    public static <T> ProcessResult<T> success(T data, long processingTimeMs) {
        return new ProcessResult<>(true, data, null, processingTimeMs);
    }

    public static <T> ProcessResult<T> failure(String error, long processingTimeMs) {
        return new ProcessResult<>(false, null, error, processingTimeMs);
    }

    // Getters
    public boolean isSuccess() { return success; }
    public T getData() { return data; }
    public String getError() { return error; }
    public long getProcessingTimeMs() { return processingTimeMs; }
    public LocalDateTime getTimestamp() { return timestamp; }
}

/**
 * Sample processor class demonstrating various Java patterns
 */
public class SampleProcessor {
    private final SampleConfig config;
    private final Map<String, Object> data;

    public SampleProcessor(SampleConfig config) {
        this.config = Objects.requireNonNull(config, "config cannot be null");
        this.data = new ConcurrentHashMap<>();
    }

    /**
     * Process items with error handling and functional programming patterns
     */
    public ProcessResult<Map<String, Object>> processItems(List<String> items) {
        long startTime = System.currentTimeMillis();
        
        try {
            if (items == null || items.isEmpty()) {
                throw new IllegalArgumentException("Items list cannot be null or empty");
            }

            Map<String, Object> processedData = items.stream()
                .filter(item -> item != null && !item.trim().isEmpty())
                .collect(Collectors.toMap(
                    item -> "item_" + items.indexOf(item),
                    item -> createItemData(item),
                    (existing, replacement) -> existing,
                    LinkedHashMap::new
                ));

            // Update internal data
            data.putAll(processedData);

            long processingTime = System.currentTimeMillis() - startTime;
            return ProcessResult.success(processedData, processingTime);
            
        } catch (Exception e) {
            long processingTime = System.currentTimeMillis() - startTime;
            return ProcessResult.failure(e.getMessage(), processingTime);
        }
    }

    private Map<String, Object> createItemData(String item) {
        Map<String, Object> itemData = new HashMap<>();
        itemData.put("original", item);
        itemData.put("length", item.length());
        itemData.put("words", item.split("\\s+").length);
        itemData.put("uppercased", item.toUpperCase());
        return itemData;
    }

    /**
     * Get processor statistics
     */
    public Map<String, Object> getStats() {
        Map<String, Object> stats = new HashMap<>();
        stats.put("config_name", config.getName());
        stats.put("data_count", data.size());
        stats.put("timestamp", LocalDateTime.now());
        return stats;
    }

    /**
     * Sample static utility function
     */
    public static String sampleFunction(String input) {
        if (input == null || input.isEmpty()) {
            throw new IllegalArgumentException("Input cannot be null or empty");
        }

        return Arrays.stream(input.split("\n"))
            .map(String::trim)
            .filter(line -> !line.isEmpty())
            .map(line -> String.format("%d: %s", 
                Arrays.asList(input.split("\n")).indexOf(line) + 1, line))
            .collect(Collectors.joining("\n"));
    }
}
"#
            }
        }
    }
}

impl TestRepo {
    /// Create a new test repository with sample files in the specified languages
    pub fn new(languages: Vec<Language>) -> Result<Self> {
        let temp_dir = TempDir::new()?;
        let path = temp_dir.path().to_path_buf();

        // Create directory structure
        std::fs::create_dir_all(path.join("src"))?;
        std::fs::create_dir_all(path.join("test"))?;
        std::fs::create_dir_all(path.join("docs"))?;

        // Generate sample files for each language
        for (i, lang) in languages.iter().enumerate() {
            let filename = format!("sample_{}.{}", i, lang.extension());
            let file_path = path.join("src").join(&filename);
            std::fs::write(&file_path, lang.sample_code())?;
            
            debug!("Created sample file: {:?}", file_path);
        }

        // Create a README for the test repo
        let readme_content = format!(
            "# Test Repository\n\nGenerated test repository with {} language(s): {}\n\nCreated: {}\n",
            languages.len(),
            languages.iter().map(|l| format!("{:?}", l)).collect::<Vec<_>>().join(", "),
            chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC")
        );
        std::fs::write(path.join("README.md"), readme_content)?;

        // Create a simple .gitignore
        std::fs::write(path.join(".gitignore"), "target/\n*.tmp\n.DS_Store\n")?;

        Ok(Self {
            temp_dir,
            path,
            languages,
        })
    }

    /// Get the path to the test repository
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// List all source files in the repository
    pub fn list_source_files(&self) -> Result<Vec<PathBuf>> {
        let mut files = Vec::new();
        for entry in walkdir::WalkDir::new(self.path.join("src")) {
            let entry = entry?;
            if entry.file_type().is_file() {
                files.push(entry.path().to_path_buf());
            }
        }
        Ok(files)
    }
}

/// Budget testing utilities for validating performance constraints
pub struct BudgetTester {
    pub max_response_time_ms: u64,
    pub max_payload_size_bytes: u64,
}

impl BudgetTester {
    /// Create a new budget tester with SLA constraints from CUE spec
    pub fn new() -> Self {
        Self {
            max_response_time_ms: 750, // From CUE spec: response time <= 750ms
            max_payload_size_bytes: 64 * 1024, // From CUE spec: payload <= 64KB
        }
    }

    /// Validate that a command execution meets budget constraints
    pub fn validate_execution(&self, duration: std::time::Duration, output_size: usize) -> Result<()> {
        let duration_ms = duration.as_millis() as u64;
        
        if duration_ms > self.max_response_time_ms {
            anyhow::bail!(
                "Execution exceeded response time budget: {}ms > {}ms",
                duration_ms,
                self.max_response_time_ms
            );
        }

        if output_size > self.max_payload_size_bytes as usize {
            anyhow::bail!(
                "Output exceeded payload size budget: {} bytes > {} bytes",
                output_size,
                self.max_payload_size_bytes
            );
        }

        Ok(())
    }

    /// Test budget enforcement with a command that should timeout
    pub async fn test_timeout_handling(&self, tool_name: &str, args: &[&str]) -> Result<bool> {
        let start_time = std::time::Instant::now();
        
        let output = Command::new(tool_name)
            .args(args)
            .arg("--budget-ms")
            .arg("100") // Very short budget to trigger timeout
            .output()
            .await?;

        let duration = start_time.elapsed();
        
        // Should fail due to timeout
        if output.status.success() {
            warn!("Expected timeout but command succeeded");
            return Ok(false);
        }

        // Should respect the timeout budget (allow some overhead)
        if duration.as_millis() > 500 {
            warn!("Timeout handling took too long: {}ms", duration.as_millis());
            return Ok(false);
        }

        info!("Timeout handling working correctly: {}ms", duration.as_millis());
        Ok(true)
    }
}

/// Cross-language testing utilities for multi-language validation
pub struct CrossLanguageTester {
    pub supported_languages: Vec<Language>,
}

impl CrossLanguageTester {
    /// Create a new cross-language tester with all supported languages from CUE spec
    pub fn new() -> Self {
        Self {
            supported_languages: vec![
                Language::Python,
                Language::JavaScript,
                Language::TypeScript,
                Language::Go,
                Language::Rust,
                Language::Java,
            ],
        }
    }

    /// Test a lens tool against all supported languages
    pub async fn test_tool_across_languages(
        &self,
        tool_name: &str,
        test_query: &str,
        spi_url: &str,
    ) -> Result<HashMap<Language, bool>> {
        let mut results = HashMap::new();

        for lang in &self.supported_languages {
            let test_repo = TestRepo::new(vec![lang.clone()])?;
            
            let output = Command::new(tool_name)
                .args(&[
                    "--spi-url", spi_url,
                    "--format", "jsonl",
                    "--quiet",
                    test_query
                ])
                .current_dir(test_repo.path())
                .output()
                .await?;

            let success = output.status.success() && !output.stdout.is_empty();
            results.insert(lang.clone(), success);

            if success {
                info!("Tool {} works with {:?}", tool_name, lang);
            } else {
                warn!("Tool {} failed with {:?}: {}", 
                      tool_name, lang, String::from_utf8_lossy(&output.stderr));
            }
        }

        Ok(results)
    }

    /// Validate that stable references work consistently across languages
    pub async fn test_stable_references(&self, spi_url: &str) -> Result<bool> {
        let mut references = Vec::new();

        // Test reference generation across all languages
        for lang in &self.supported_languages {
            let test_repo = TestRepo::new(vec![lang.clone()])?;
            
            // Use sripgrep to find functions across languages
            let output = Command::new("sripgrep")
                .args(&[
                    "--spi-url", spi_url,
                    "--format", "jsonl",
                    "--quiet",
                    "function"
                ])
                .current_dir(test_repo.path())
                .output()
                .await?;

            if !output.status.success() {
                continue;
            }

            // Parse JSONL output to extract references
            let stdout = String::from_utf8_lossy(&output.stdout);
            for line in stdout.lines() {
                if let Ok(result) = serde_json::from_str::<serde_json::Value>(line) {
                    if result.get("type") == Some(&serde_json::Value::String("result".to_string())) {
                        if let Some(ref_str) = result.get("ref").and_then(|r| r.as_str()) {
                            references.push(ref_str.to_string());
                        }
                    }
                }
            }
        }

        // Validate reference format consistency
        let reference_pattern = regex::Regex::new(r"^[a-z]+:[^:]+:[^:]+:\d+:\d+$")?;
        let all_valid = references.iter().all(|r| reference_pattern.is_match(r));

        if all_valid {
            info!("All {} stable references are properly formatted", references.len());
        } else {
            warn!("Some stable references have invalid format");
        }

        Ok(all_valid && !references.is_empty())
    }
}

/// Performance benchmarking utilities
pub struct PerformanceBenchmarker {
    pub baseline_metrics: HashMap<String, f64>,
}

impl PerformanceBenchmarker {
    pub fn new() -> Self {
        Self {
            baseline_metrics: HashMap::new(),
        }
    }

    /// Benchmark a tool execution and return performance metrics
    pub async fn benchmark_tool(
        &mut self,
        tool_name: &str,
        args: &[&str],
        iterations: u32,
    ) -> Result<PerformanceMetrics> {
        let mut durations = Vec::new();
        let mut output_sizes = Vec::new();

        for _ in 0..iterations {
            let start_time = std::time::Instant::now();
            
            let output = Command::new(tool_name)
                .args(args)
                .output()
                .await?;

            let duration = start_time.elapsed();
            durations.push(duration.as_millis() as f64);
            output_sizes.push(output.stdout.len() as f64);
        }

        let metrics = PerformanceMetrics::from_samples(&durations, &output_sizes);
        
        // Store baseline if this is the first run
        let key = format!("{}_{}", tool_name, args.join("_"));
        if !self.baseline_metrics.contains_key(&key) {
            self.baseline_metrics.insert(key, metrics.avg_duration_ms);
        }

        Ok(metrics)
    }

    /// Check if current performance is within acceptable bounds of baseline
    pub fn validate_performance_regression(&self, tool_name: &str, args: &[&str], current: &PerformanceMetrics) -> bool {
        let key = format!("{}_{}", tool_name, args.join("_"));
        if let Some(&baseline) = self.baseline_metrics.get(&key) {
            // Allow up to 20% performance regression
            current.avg_duration_ms <= baseline * 1.2
        } else {
            true // No baseline to compare against
        }
    }
}

#[derive(Debug, Clone)]
pub struct PerformanceMetrics {
    pub avg_duration_ms: f64,
    pub p95_duration_ms: f64,
    pub p99_duration_ms: f64,
    pub avg_output_size_bytes: f64,
    pub max_output_size_bytes: f64,
}

impl PerformanceMetrics {
    pub fn from_samples(durations: &[f64], output_sizes: &[f64]) -> Self {
        let mut sorted_durations = durations.to_vec();
        sorted_durations.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let mut sorted_sizes = output_sizes.to_vec();
        sorted_sizes.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let avg_duration_ms = durations.iter().sum::<f64>() / durations.len() as f64;
        let p95_idx = (durations.len() as f64 * 0.95) as usize;
        let p99_idx = (durations.len() as f64 * 0.99) as usize;

        Self {
            avg_duration_ms,
            p95_duration_ms: sorted_durations.get(p95_idx).copied().unwrap_or(0.0),
            p99_duration_ms: sorted_durations.get(p99_idx).copied().unwrap_or(0.0),
            avg_output_size_bytes: output_sizes.iter().sum::<f64>() / output_sizes.len() as f64,
            max_output_size_bytes: sorted_sizes.last().copied().unwrap_or(0.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_mock_spi_server() {
        let server = MockSpiServer::new().await.unwrap();
        assert!(server.port > 0);
        assert!(server.base_url.contains(&server.port.to_string()));
    }

    #[test]
    fn test_test_repo_creation() {
        let repo = TestRepo::new(vec![Language::Rust, Language::Python]).unwrap();
        assert!(repo.path().exists());
        
        let files = repo.list_source_files().unwrap();
        assert_eq!(files.len(), 2);
    }

    #[test]
    fn test_budget_tester() {
        let tester = BudgetTester::new();
        
        // Should pass within budget
        assert!(tester.validate_execution(std::time::Duration::from_millis(500), 1024).is_ok());
        
        // Should fail when exceeding time budget
        assert!(tester.validate_execution(std::time::Duration::from_millis(1000), 1024).is_err());
        
        // Should fail when exceeding size budget
        assert!(tester.validate_execution(std::time::Duration::from_millis(100), 128 * 1024).is_err());
    }

    #[test]
    fn test_golden_file() {
        let golden = GoldenFile::new("test_sample", "test_tool").unwrap();
        assert!(golden.path.exists() || golden.content.is_empty());
    }
}