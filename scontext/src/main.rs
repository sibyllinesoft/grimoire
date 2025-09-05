//! scontext - Context pack builder for token-bounded, deduplicated code context
//!
//! Constructs deduped, token-capped packs from refs/queries with minimal overlap,
//! suitable for feeding into LLM context windows with guaranteed size constraints.

use anyhow::Result;
use clap::Parser;
use lens_cli_sdk::{
    exit_codes, Budget, BudgetEnforcer, CommonArgs, ContextRequest, JsonlOutput, LensClient,
    LensRef, RefResolver,
};
use std::time::Instant;
use tracing::{debug, error, info, instrument};

/// Context pack builder with deduplication and token limits
#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[command(flatten)]
    common: CommonArgs,

    /// References to include in the context pack (can specify multiple)
    #[arg(short = 'r', long = "ref", action = clap::ArgAction::Append)]
    refs: Vec<String>,

    /// File containing references (one per line)
    #[arg(long)]
    refs_file: Option<String>,

    /// Token budget for the resulting context pack
    #[arg(long, default_value_t = 8192)]
    token_budget: u32,

    /// Include symbol definitions automatically
    #[arg(long, default_value_t = true)]
    include_defs: bool,

    /// Enable deduplication
    #[arg(long, default_value_t = true)]
    dedupe: bool,

    /// Priority strategy: first, random, balanced
    #[arg(long, default_value = "balanced")]
    priority: String,

    /// Show detailed pack statistics
    #[arg(long)]
    stats: bool,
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

    // Run context pack building
    match build_context_pack(args).await {
        Ok(()) => std::process::exit(exit_codes::SUCCESS),
        Err(e) => {
            error!("Context pack building failed: {}", e);
            std::process::exit(exit_codes::GENERAL_ERROR);
        }
    }
}

#[instrument(skip_all)]
async fn build_context_pack(args: Args) -> Result<()> {
    let start_time = Instant::now();

    // Set up budget enforcement
    let budget = Budget::new(
        args.common.budget_ms,
        args.common.budget_mb,
        args.common.budget_ms,
    );
    let budget_enforcer = BudgetEnforcer::new(budget);

    // Create Lens client
    let client = LensClient::new(args.common.spi_url.clone(), args.common.budget_ms);

    // Collect all references
    let mut all_refs = args.refs.clone();

    // Read refs from file if specified
    if let Some(refs_file) = &args.refs_file {
        let file_content = tokio::fs::read_to_string(refs_file).await?;
        for line in file_content.lines() {
            let line = line.trim();
            if !line.is_empty() && !line.starts_with('#') {
                all_refs.push(line.to_string());
            }
        }
    }

    if all_refs.is_empty() {
        return Err(anyhow::anyhow!(
            "No references provided. Use --ref or --refs-file"
        ));
    }

    info!("Building context pack from {} references", all_refs.len());

    // Parse and validate references
    let mut lens_refs = Vec::new();
    for ref_str in &all_refs {
        match LensRef::parse(ref_str) {
            Ok(lens_ref) => lens_refs.push(lens_ref),
            Err(e) => {
                error!("Invalid reference '{}': {}", ref_str, e);
                if args.common.strict {
                    return Err(anyhow::anyhow!("Strict mode: invalid reference"));
                }
            }
        }
    }

    // Deduplicate references if requested
    if args.dedupe {
        lens_refs = RefResolver::dedupe_refs(lens_refs);
        debug!("Deduplicated to {} unique references", lens_refs.len());
    }

    // Merge overlapping references
    lens_refs = RefResolver::merge_overlapping(lens_refs)?;
    debug!("Merged to {} non-overlapping references", lens_refs.len());

    // Sort references for deterministic output
    RefResolver::sort_refs(&mut lens_refs);

    // Check budget
    budget_enforcer.check_all()?;

    // Build SPI context pack request
    let context_request = ContextRequest {
        refs: lens_refs.iter().map(|r| r.to_string()).collect(),
        token_budget: Some(args.token_budget),
        dedupe: args.dedupe,
    };

    // Build context pack using SPI context endpoint
    let pack_start = Instant::now();
    let context_response = client.context(&context_request).await?;
    let pack_duration = pack_start.elapsed();

    // Check budget after operation
    budget_enforcer.check_all()?;

    // Prepare output
    let mut output = JsonlOutput::new(args.common.format);

    // Output pack information
    if !args.common.quiet {
        let pack_info = serde_json::json!({
            "type": "pack_info",
            "token_budget": args.token_budget,
            "token_usage": {
                "used": context_response.token_usage.used,
                "budget": context_response.token_usage.budget,
                "budget_exceeded": context_response.token_usage.budget_exceeded
            },
            "refs_requested": lens_refs.len(),
            "refs_included": context_response.contexts.len(),
            "refs_omitted": context_response.refs_omitted,
            "build_time_ms": pack_duration.as_millis() as u64,
            "dedupe_enabled": args.dedupe,
            "deduped_count": context_response.deduped_count.unwrap_or(0)
        });
        output.write_line(&pack_info)?;
    }

    // Output each context item
    for context_item in &context_response.contexts {
        let context_output = serde_json::json!({
            "type": "context_item",
            "ref": context_item.reference,
            "content": context_item.content,
            "token_count": context_item.token_count,
            "truncated": context_item.truncated
        });
        output.write_line(&context_output)?;
    }

    // Output the combined context pack
    let combined_content = context_response
        .contexts
        .iter()
        .map(|ctx| ctx.content.clone())
        .collect::<Vec<String>>()
        .join("\n\n---\n\n");

    let pack_output = serde_json::json!({
        "type": "context_pack",
        "content": combined_content,
        "token_usage": {
            "used": context_response.token_usage.used,
            "budget": context_response.token_usage.budget,
            "budget_exceeded": context_response.token_usage.budget_exceeded
        },
        "context_count": context_response.contexts.len()
    });
    output.write_line(&pack_output)?;

    // Output final stats
    if !args.common.quiet {
        let stats = serde_json::json!({
            "type": "stats",
            "total_time_ms": start_time.elapsed().as_millis() as u64,
            "pack_build_time_ms": pack_duration.as_millis() as u64,
            "contexts_resolved": context_response.contexts.len(),
            "average_tokens_per_context": if context_response.contexts.is_empty() { 0.0 } else {
                context_response.token_usage.used as f64 / context_response.contexts.len() as f64
            }
        });
        output.write_line(&stats)?;
    }

    debug!(
        "Context pack built successfully in {}ms",
        start_time.elapsed().as_millis()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert_cmd::Command;
    use predicates::prelude::*;

    #[test]
    fn test_help_output() {
        let mut cmd = Command::cargo_bin("scontext").unwrap();
        cmd.arg("--help");
        cmd.assert()
            .success()
            .stdout(predicate::str::contains("Context pack builder"));
    }

    #[test]
    fn test_no_refs_error() {
        let mut cmd = Command::cargo_bin("scontext").unwrap();
        cmd.assert()
            .failure()
            .stderr(predicate::str::contains("No references provided"));
    }

    #[tokio::test]
    async fn test_context_request_creation() {
        let request = ContextRequest {
            refs: vec!["lens://abc123/src/main.rs@def456#B1:10".to_string()],
            token_budget: Some(2000),
            dedupe: true,
        };

        assert_eq!(request.refs.len(), 1);
        assert_eq!(request.token_budget.unwrap(), 2000);
        assert!(request.dedupe);
    }

    #[test]
    fn test_ref_parsing() {
        let ref_str = "lens://abc123/src/main.rs@def456#B10:20";
        let lens_ref = LensRef::parse(ref_str).unwrap();

        assert_eq!(lens_ref.line_count(), 11);
        assert!(lens_ref.is_valid());
    }
}
