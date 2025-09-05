//! sripgrep - Semantic search over Lens SPI with timing breakdown and budgets
//!
//! This tool provides ripgrep-like functionality but operates over indexed code
//! through the Lens SPI, supporting hybrid search modes combining lexical and
//! structural matching with deterministic output ordering.

use anyhow::Result;
use clap::Parser;
use lens_cli_sdk::{
    exit_codes, Budget, BudgetEnforcer, CommonArgs, JsonlOutput, LensClient,
    SearchMode, SpiReturnOptions, SpiSearchRequest, Timing,
};
use std::time::Instant;
use tracing::{debug, error, info, instrument};

/// Semantic ripgrep-like search over Lens SPI
#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[command(flatten)]
    common: CommonArgs,

    /// Search query string
    query: String,

    /// Search mode: lex, struct, hybrid
    #[arg(long, default_value = "hybrid")]
    mode: String,

    /// Token budget for response size (default: 10000) - replaces limit with budget-based pagination
    #[arg(long, default_value_t = 10000)]
    token_budget: u32,

    /// Page number for pagination (0-based)
    #[arg(long, default_value_t = 0)]
    page: u32,

    /// Repository filter (optional)
    #[arg(long)]
    repo_filter: Option<String>,

    /// File filter pattern (optional)
    #[arg(long)]
    file_filter: Option<String>,

    /// Show timing breakdown
    #[arg(long)]
    timing: bool,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    // Initialize tracing
    let subscriber = tracing_subscriber::FmtSubscriber::builder()
        .with_max_level(if args.common.debug {
            tracing::Level::DEBUG
        } else {
            tracing::Level::INFO
        })
        .finish();
    tracing::subscriber::set_global_default(subscriber).expect("Failed to set tracing subscriber");

    // Run the search
    match run_search(args).await {
        Ok(()) => std::process::exit(exit_codes::SUCCESS),
        Err(e) => {
            error!("Search failed: {}", e);
            std::process::exit(exit_codes::GENERAL_ERROR);
        }
    }
}

#[instrument(skip_all)]
async fn run_search(args: Args) -> Result<()> {
    let start_time = Instant::now();

    // Parse search mode
    let mode = match args.mode.as_str() {
        "lex" => SearchMode::Lex,
        "struct" => SearchMode::Struct,
        "hybrid" => SearchMode::Hybrid,
        _ => {
            return Err(anyhow::anyhow!(
                "Invalid search mode: {}. Use lex, struct, or hybrid",
                args.mode
            ));
        }
    };

    // Set up budget enforcement
    let budget = Budget::new(
        args.common.budget_ms,
        args.common.budget_mb,
        args.common.budget_ms,
    );
    let budget_enforcer = BudgetEnforcer::new(budget);

    // Create Lens client
    let client = LensClient::new(args.common.spi_url.clone(), args.common.budget_ms);

    // Prepare SPI search request for Lens API with token budget and pagination
    let search_request = SpiSearchRequest {
        repo_sha: "main".to_string(), // Default repo SHA
        q: args.query.clone(),
        mode,
        fuzzy: 1, // Default fuzzy distance
        k: 10,    // Default value, token_budget takes precedence
        timeout_ms: Some(args.common.budget_ms as u32),
        scopes: args.file_filter.clone().map(|f| vec![f]),
        constraints: None,
        budget_ms: Some(args.common.budget_ms as u32),
        token_budget: Some(args.token_budget), // Token-based pagination
        page: Some(args.page),                 // Page number
        r#return: Some(SpiReturnOptions {
            ast_path: Some(true),
            neighbors: Some(false),
            why: Some(true),
        }),
    };

    info!(
        "Performing search: query='{}', mode={:?}, k={}",
        search_request.q, search_request.mode, search_request.k
    );

    // Check budget before starting
    budget_enforcer.check_all()?;

    // Perform the SPI search
    let search_start = Instant::now();
    let search_response = client.spi_search(&search_request).await?;
    let search_duration = search_start.elapsed();

    // Check budget after search
    budget_enforcer.check_all()?;

    // Prepare output
    let mut output = JsonlOutput::new(args.common.format);

    // Output timing if requested
    if args.timing {
        let timing_output = serde_json::json!({
            "type": "timing",
            "total_ms": search_response.latency_ms.total,
            "breakdown": {
                "stage_a": search_response.latency_ms.stage_a,
                "stage_b": search_response.latency_ms.stage_b,
                "stage_c": search_response.latency_ms.stage_c,
                "client_overhead": search_duration.as_millis() as u32
            }
        });
        output.write_line(&timing_output)?;
    }

    // Output results
    if !args.common.quiet {
        // Output summary with token usage and pagination info
        let summary = serde_json::json!({
            "type": "summary",
            "query": args.query,
            "mode": format!("{:?}", search_request.mode).to_lowercase(),
            "total_results": search_response.total,
            "returned_results": search_response.hits.len(),
            "search_time_ms": search_response.latency_ms.total,
            "token_usage": {
                "used": search_response.token_usage.used,
                "budget": search_response.token_usage.budget,
                "budget_exceeded": search_response.token_usage.budget_exceeded
            },
            "pagination": {
                "page": search_response.pagination.page,
                "total_pages": search_response.pagination.total_pages,
                "has_next": search_response.pagination.has_next,
                "has_prev": search_response.pagination.has_prev,
                "hits_per_page": search_response.pagination.hits_per_page
            }
        });
        output.write_line(&summary)?;
    }

    // Output each result with stable refs
    for (i, hit) in search_response.hits.iter().enumerate() {
        let mut result_output = serde_json::json!({
            "type": "result",
            "rank": i + 1,
            "file": hit.file,
            "line": hit.line,
            "col": hit.col,
            "score": hit.score,
            "snippet": hit.snippet.as_ref().unwrap_or(&String::new()),
            "why": hit.why,
            "lang": hit.lang,
            "symbol_kind": hit.symbol_kind,
            "context_before": hit.context_before,
            "context_after": hit.context_after,
            "ast_path": hit.ast_path,
            "pattern_type": hit.pattern_type,
            "symbol_name": hit.symbol_name,
            "signature": hit.signature
        });

        // Add stable reference if available
        if let Some(ref_str) = &hit.reference {
            result_output["ref"] = serde_json::Value::String(ref_str.clone());
            result_output["source_hash"] = serde_json::Value::String(
                hit.source_hash.as_ref().unwrap_or(&String::new()).clone(),
            );
        }

        output.write_line(&result_output)?;
    }

    // Output final stats
    if !args.common.quiet {
        let (wall_ms, cpu_ms) = budget_enforcer.get_timing();
        let stats = serde_json::json!({
            "type": "stats",
            "total_time_ms": start_time.elapsed().as_millis() as u64,
            "wall_time_ms": wall_ms,
            "cpu_time_ms": cpu_ms,
            "budget_used_pct": {
                "wall": (wall_ms as f64 / args.common.budget_ms as f64 * 100.0) as u32,
                "cpu": (cpu_ms as f64 / args.common.budget_ms as f64 * 100.0) as u32
            }
        });
        output.write_line(&stats)?;
    }

    debug!(
        "Search completed successfully in {}ms",
        start_time.elapsed().as_millis()
    );
    Ok(())
}

fn timing_or_default(timing: &Timing) -> &Timing {
    timing
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert_cmd::Command;
    use predicates::prelude::*;

    #[test]
    fn test_help_output() {
        let mut cmd = Command::cargo_bin("sripgrep").unwrap();
        cmd.arg("--help");
        cmd.assert()
            .success()
            .stdout(predicate::str::contains("Semantic search over Lens SPI"));
    }

    #[test]
    fn test_invalid_mode() {
        let mut cmd = Command::cargo_bin("sripgrep").unwrap();
        cmd.args(&["--mode", "invalid", "test query"]);
        cmd.assert()
            .failure()
            .stderr(predicate::str::contains("Invalid search mode"));
    }

    #[tokio::test]
    async fn test_spi_search_request_creation() {
        let request = SpiSearchRequest {
            repo_sha: "main".to_string(),
            q: "test function".to_string(),
            mode: SearchMode::Hybrid,
            fuzzy: 1,
            k: 20,
            timeout_ms: None,
            scopes: None,
            constraints: None,
            budget_ms: Some(5000),
            token_budget: Some(10000),
            page: Some(0),
            r#return: Some(SpiReturnOptions {
                ast_path: Some(true),
                neighbors: Some(false),
                why: Some(true),
            }),
        };

        assert_eq!(request.q, "test function");
        assert!(matches!(request.mode, SearchMode::Hybrid));
        assert_eq!(request.k, 20);
        assert_eq!(request.budget_ms, Some(5000));
        assert_eq!(request.token_budget, Some(10000));
    }
}
