//! Core types shared across all Lens CLI tools

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Timing breakdown for operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Timing {
    /// Total elapsed time in milliseconds
    pub total_ms: u64,
    /// Breakdown by phase/operation
    pub breakdown: HashMap<String, u64>,
}

impl Default for Timing {
    fn default() -> Self {
        Self::new()
    }
}

impl Timing {
    pub fn new() -> Self {
        Self {
            total_ms: 0,
            breakdown: HashMap::new(),
        }
    }

    pub fn add_phase(&mut self, phase: &str, duration_ms: u64) {
        self.breakdown.insert(phase.to_string(), duration_ms);
        self.total_ms += duration_ms;
    }
}

/// Search mode enumeration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[derive(Default)]
pub enum SearchMode {
    /// Lexical/token-based search
    Lex,
    /// Structural/AST-based search  
    Struct,
    /// Hybrid mode combining both approaches
    #[default]
    Hybrid,
}


/// Search request to Lens API (matching TypeScript schema)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchRequest {
    /// Repository SHA identifier
    pub repo_sha: String,
    /// Query string
    pub q: String,
    /// Search mode
    #[serde(default)]
    pub mode: SearchMode,
    /// Edit distance for fuzzy matching (0-2)
    #[serde(default)]
    pub fuzzy: u8,
    /// Number of results to return (1-200)
    #[serde(default = "default_k")]
    pub k: u32,
    /// Optional timeout in milliseconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u32>,
}

/// Legacy search request for backward compatibility
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegacySearchRequest {
    pub query: String,
    #[serde(default)]
    pub mode: SearchMode,
    #[serde(default = "default_k")]
    pub k: u32,
    #[serde(default)]
    pub repo_filter: Option<String>,
    #[serde(default)]
    pub file_filter: Option<String>,
}

fn default_k() -> u32 {
    10 // Match Lens API default
}

/// Structural search request to Lens API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StructRequest {
    /// Repository SHA identifier
    pub repo_sha: String,
    /// Pattern to search for
    pub pattern: String,
    /// Language to search in
    pub lang: String,
    /// Maximum number of results
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_results: Option<u32>,
}

/// Symbols near request to Lens API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SymbolsNearRequest {
    /// File path
    pub file: String,
    /// Line number
    pub line: u32,
    /// Radius in lines (optional, defaults on server)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub radius: Option<u32>,
}

/// Enhanced SPI Search Request with refs, budget, and context tokens
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpiSearchRequest {
    /// Repository SHA identifier
    pub repo_sha: String,
    /// Query string
    pub q: String,
    /// Search mode
    #[serde(default)]
    pub mode: SearchMode,
    /// Edit distance for fuzzy matching (0-2)
    #[serde(default)]
    pub fuzzy: u8,
    /// Number of results to return (1-200)
    #[serde(default = "default_k")]
    pub k: u32,
    /// Optional timeout in milliseconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u32>,
    /// Repository scopes/path globs
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scopes: Option<Vec<String>>,
    /// Search constraints
    #[serde(skip_serializing_if = "Option::is_none")]
    pub constraints: Option<SpiConstraints>,
    /// Budget in milliseconds
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget_ms: Option<u32>,
    /// Token budget for response size (default: 10000)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_budget: Option<u32>,
    /// Page number for pagination (0-based)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
    /// Return options
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#return: Option<SpiReturnOptions>,
}

/// SPI search constraints
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpiConstraints {
    /// Language filter
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// Symbol kind filter
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol_kind: Option<SymbolKind>,
}

/// SPI return options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpiReturnOptions {
    /// Return AST path
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ast_path: Option<bool>,
    /// Return neighboring symbols
    #[serde(skip_serializing_if = "Option::is_none")]
    pub neighbors: Option<bool>,
    /// Return match reasoning
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<bool>,
}

/// Enhanced SPI Search Hit with stable references
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpiSearchHit {
    /// File path
    pub file: String,
    /// Line number (1-based)
    pub line: u32,
    /// Column number (0-based)
    pub col: u32,
    /// Language identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// Code snippet
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
    /// Relevance score (0.0-1.0)
    pub score: f64,
    /// Match reasons
    pub why: Vec<MatchReason>,
    /// AST path
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ast_path: Option<String>,
    /// Symbol kind
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol_kind: Option<SymbolKind>,
    /// Byte offset in file
    #[serde(skip_serializing_if = "Option::is_none")]
    pub byte_offset: Option<u32>,
    /// Length of match span
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span_len: Option<u32>,
    /// Context before match
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_before: Option<String>,
    /// Context after match
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_after: Option<String>,
    /// Pattern type from structural match
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pattern_type: Option<String>,
    /// Symbol name from structural match
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol_name: Option<String>,
    /// Function/class signature
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signature: Option<String>,
    /// Stable reference (NEW - lens://...)
    #[serde(skip_serializing_if = "Option::is_none", rename = "ref")]
    pub reference: Option<String>,
    /// File content hash for integrity
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_hash: Option<String>,
    /// Byte start position
    #[serde(skip_serializing_if = "Option::is_none")]
    pub byte_start: Option<u32>,
    /// Byte end position
    #[serde(skip_serializing_if = "Option::is_none")]
    pub byte_end: Option<u32>,
}

/// Token usage information for budget management
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenUsage {
    /// Tokens used in response
    pub used: u32,
    /// Token budget allocated
    pub budget: u32,
    /// Whether budget was exceeded
    pub budget_exceeded: bool,
}

/// Pagination metadata for paginated responses
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pagination {
    /// Current page number (0-based)
    pub page: u32,
    /// Total number of pages
    pub total_pages: u32,
    /// Whether there is a next page
    pub has_next: bool,
    /// Whether there is a previous page
    pub has_prev: bool,
    /// Number of hits per page (calculated from token budget)
    pub hits_per_page: u32,
    /// Number of results in current page
    pub results_in_page: u32,
}

/// Enhanced SPI Search Response with token budget and pagination
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpiSearchResponse {
    /// Search hits
    pub hits: Vec<SpiSearchHit>,
    /// Total number of hits
    pub total: u32,
    /// Token usage information
    pub token_usage: TokenUsage,
    /// Pagination metadata
    pub pagination: Pagination,
    /// Latency breakdown
    pub latency_ms: LatencyBreakdown,
    /// Trace ID for debugging
    pub trace_id: String,
    /// API version
    pub api_version: String,
    /// Index version
    pub index_version: String,
    /// Policy version
    pub policy_version: String,
    /// Optional error field
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Optional error message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// Budget timeout occurred
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timed_out: Option<bool>,
}

/// Resolve request for stable references
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolveRequest {
    /// Lens reference to resolve
    #[serde(rename = "ref")]
    pub reference: String,
}

/// Resolve response with exact code slice
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolveResponse {
    /// The resolved reference
    #[serde(rename = "ref")]
    pub reference: String,
    /// File path
    pub file_path: String,
    /// Exact slice content
    pub content: String,
    /// File hash for integrity
    pub source_hash: String,
    /// Line range (1-based)
    pub line_start: u32,
    pub line_end: u32,
    /// Byte range
    pub byte_start: u32,
    pub byte_end: u32,
    /// AST path
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ast_path: Option<String>,
    /// Surrounding lines
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surrounding_lines: Option<SurroundingLines>,
    /// Metadata
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<ResolveMetadata>,
}

/// Surrounding lines for context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SurroundingLines {
    pub before: Vec<String>,
    pub after: Vec<String>,
}

/// Metadata for resolved content
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolveMetadata {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol_kind: Option<SymbolKind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol_name: Option<String>,
}

/// Context request for building context packs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextRequest {
    /// List of refs to resolve
    pub refs: Vec<String>,
    /// Token budget for response size
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_budget: Option<u32>,
    /// Deduplicate overlapping content
    #[serde(default = "default_true")]
    pub dedupe: bool,
}

/// Context response with resolved content
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextResponse {
    /// Individual contexts
    pub contexts: Vec<ContextItem>,
    /// Token usage information
    pub token_usage: TokenUsage,
    /// Whether some refs were omitted due to budget
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refs_omitted: Option<bool>,
    /// Number of items deduped
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deduped_count: Option<u32>,
}

/// Individual context item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextItem {
    #[serde(rename = "ref")]
    pub reference: String,
    pub content: String,
    pub token_count: u32,
    pub truncated: bool,
}

/// Cross-reference request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XrefRequest {
    /// Reference to find xrefs for
    #[serde(skip_serializing_if = "Option::is_none", rename = "ref")]
    pub reference: Option<String>,
    /// Or symbol ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol_id: Option<String>,
    /// Types of xrefs to find
    #[serde(default = "default_xref_types")]
    pub types: Vec<String>,
}

fn default_xref_types() -> Vec<String> {
    vec!["definitions".to_string(), "references".to_string()]
}

/// Cross-reference response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XrefResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol_name: Option<String>,
    pub definitions: Vec<SpiSearchHit>,
    pub references: Vec<SpiSearchHit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implementations: Option<Vec<SpiSearchHit>>,
    pub total: u32,
}

fn default_true() -> bool {
    true
}

/// Health status from Lens API
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HealthStatus {
    Ok,
    Degraded,
    Down,
}

/// Health response from Lens API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: HealthStatus,
    pub timestamp: String,
    pub shards_healthy: u32,
}

/// Match reasons from Lens API
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MatchReason {
    Exact,
    Fuzzy,
    Symbol,
    Struct,
    Structural,
    Semantic,
    Subtoken,
}

/// Symbol kinds from Lens API
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SymbolKind {
    Function,
    Class,
    Variable,
    Type,
    Interface,
    Constant,
    Enum,
    Method,
    Property,
}

/// Search hit from Lens API (matching TypeScript schema)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    /// File path
    pub file: String,
    /// Line number (1-based)
    pub line: u32,
    /// Column number (0-based)
    pub col: u32,
    /// Language identifier
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// Code snippet
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snippet: Option<String>,
    /// Relevance score (0.0-1.0)
    pub score: f64,
    /// Match reasons
    pub why: Vec<MatchReason>,
    /// AST path
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ast_path: Option<String>,
    /// Symbol kind
    #[serde(skip_serializing_if = "Option::is_none")]
    pub symbol_kind: Option<SymbolKind>,
    /// Byte offset in file
    #[serde(skip_serializing_if = "Option::is_none")]
    pub byte_offset: Option<u32>,
    /// Length of match span
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span_len: Option<u32>,
    /// Context before match
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_before: Option<String>,
    /// Context after match
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_after: Option<String>,
}

/// Legacy individual search result for backward compatibility
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    /// Stable reference to the code slice
    pub r#ref: String,
    /// Relevance score (0.0-1.0)
    pub score: f64,
    /// File path
    pub path: String,
    /// Line number (1-based)
    pub line: u32,
    /// Column number (1-based)
    pub column: u32,
    /// Matching text snippet
    pub snippet: String,
    /// Additional context lines
    pub context: Vec<String>,
}

/// Latency breakdown from Lens API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatencyBreakdown {
    /// Stage A (lexical) latency
    pub stage_a: u32,
    /// Stage B (symbol) latency
    pub stage_b: u32,
    /// Stage C (semantic) latency (optional)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stage_c: Option<u32>,
    /// Total latency
    pub total: u32,
}

/// Search response from Lens API (matching TypeScript schema)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResponse {
    /// Search hits
    pub hits: Vec<SearchHit>,
    /// Total number of hits
    pub total: u32,
    /// Latency breakdown
    pub latency_ms: LatencyBreakdown,
    /// Trace ID for debugging
    pub trace_id: String,
    /// API version
    pub api_version: String,
    /// Index version
    pub index_version: String,
    /// Policy version
    pub policy_version: String,
    /// Optional error field
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Optional error message
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// Legacy search response for backward compatibility
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegacySearchResponse {
    pub results: Vec<SearchResult>,
    pub timing: Timing,
    pub total_count: u32,
    pub timed_out: bool,
}
