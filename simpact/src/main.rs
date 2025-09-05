//! simpact - Change impact analyzer
//!
//! Ranks downstream symbols/files affected by a ref or patch via xrefs + imports graph
//! providing evidence-based impact assessment for code changes.

use anyhow::Result;
use clap::Parser;
use lens_cli_sdk::{
    exit_codes, Budget, BudgetEnforcer, CommonArgs, JsonlOutput, LensClient, LensRef,
    ResolveRequest, XrefRequest,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::time::Instant;
use tracing::{debug, error, info, instrument};

/// Change impact analyzer with evidence-based ranking
#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[command(flatten)]
    common: CommonArgs,

    /// Target reference or file to analyze
    #[arg(short = 't', long)]
    target: String,

    /// Analysis depth (number of levels to traverse)
    #[arg(short = 'd', long, default_value_t = 3)]
    depth: u32,

    /// Minimum impact score threshold
    #[arg(long, default_value_t = 0.1)]
    threshold: f64,

    /// Maximum results to return
    #[arg(short = 'k', long, default_value_t = 10)]
    limit: u32,

    /// Include transitive dependencies
    #[arg(long)]
    transitive: bool,

    /// Show impact reasoning and evidence
    #[arg(long)]
    explain: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ImpactResult {
    /// Reference to impacted symbol/file
    pub r#ref: String,
    /// Impact score (0.0-1.0)
    pub score: f64,
    /// Impact type classification
    pub impact_type: ImpactType,
    /// Evidence supporting this impact
    pub evidence: Vec<ImpactEvidence>,
    /// Distance from original change
    pub distance: u32,
    /// Confidence in the impact assessment
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ImpactType {
    Direct,     // Directly calls or references
    Transitive, // Calls something that uses the target
    Structural, // Same module/package structure
    Data,       // Shares data dependencies
    Interface,  // Implements same interface
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ImpactEvidence {
    /// Type of evidence
    pub evidence_type: String,
    /// Reference supporting this evidence
    pub supporting_ref: String,
    /// Textual description
    pub description: String,
    /// Evidence strength (0.0-1.0)
    pub strength: f64,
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

    // Run impact analysis
    match analyze_impact(args).await {
        Ok(()) => std::process::exit(exit_codes::SUCCESS),
        Err(e) => {
            error!("Impact analysis failed: {}", e);
            std::process::exit(exit_codes::GENERAL_ERROR);
        }
    }
}

#[instrument(skip_all)]
async fn analyze_impact(args: Args) -> Result<()> {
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

    // Parse target reference if it's a lens:// URI, otherwise treat as symbol query
    let target_ref = if args.target.starts_with("lens://") {
        Some(LensRef::parse(&args.target)?)
    } else {
        None
    };

    info!("Analyzing impact of target: {}", args.target);

    // Prepare output
    let mut output = JsonlOutput::new(args.common.format);

    // Step 1: Resolve target if it's a reference
    let resolved_target = if let Some(ref_obj) = &target_ref {
        debug!("Resolving target reference");
        let resolve_req = ResolveRequest {
            reference: ref_obj.to_string(),
        };
        Some(client.resolve(&resolve_req).await?)
    } else {
        None
    };

    // Check budget
    budget_enforcer.check_all()?;

    // Step 2: Perform cross-reference analysis using symbol name or reference
    info!(
        "Performing cross-reference analysis with depth {}",
        args.depth
    );
    let xref_req = if let Some(ref_obj) = &target_ref {
        XrefRequest {
            reference: Some(ref_obj.to_string()),
            symbol_id: None,
            types: vec!["definitions".to_string(), "references".to_string()],
        }
    } else {
        // For non-reference targets, we need to search first to find a reference
        // This is a simplified approach - in practice we might need more sophisticated handling
        XrefRequest {
            reference: None,
            symbol_id: Some(args.target.clone()),
            types: vec!["definitions".to_string(), "references".to_string()],
        }
    };

    let xref_response = client.xref(&xref_req).await?;
    debug!("Found {} total cross-references", xref_response.total);

    // Check budget
    budget_enforcer.check_all()?;

    // Step 3: Analyze impact based on cross-references
    let mut impact_analyzer = ImpactAnalyzer::new(args.threshold, args.transitive);

    // Combine definitions and references into analysis nodes
    let mut all_xrefs = xref_response.definitions.clone();
    all_xrefs.extend(xref_response.references.clone());
    if let Some(implementations) = &xref_response.implementations {
        all_xrefs.extend(implementations.clone());
    }

    let impact_results = impact_analyzer.analyze(
        &args.target,
        &all_xrefs,
        resolved_target.as_ref(),
        args.limit as usize,
    )?;

    // Output analysis metadata
    if !args.common.quiet {
        let analysis_meta = serde_json::json!({
            "type": "analysis_meta",
            "target": args.target,
            "depth": args.depth,
            "threshold": args.threshold,
            "nodes_analyzed": all_xrefs.len(),
            "impacts_found": impact_results.len(),
            "analysis_time_ms": start_time.elapsed().as_millis() as u64
        });
        output.write_line(&analysis_meta)?;
    }

    // Output timing information
    let timing_output = serde_json::json!({
        "type": "timing",
        "total_ms": start_time.elapsed().as_millis() as u64,
        "xref_analysis_complete": true
    });
    output.write_line(&timing_output)?;

    // Output impact results
    for (rank, impact) in impact_results.iter().enumerate() {
        let evidence = if args.explain {
            &impact.evidence
        } else {
            &Vec::new()
        };
        let impact_output = serde_json::json!({
            "type": "impact",
            "rank": rank + 1,
            "ref": impact.r#ref,
            "score": impact.score,
            "impact_type": impact.impact_type,
            "distance": impact.distance,
            "confidence": impact.confidence,
            "evidence": evidence
        });
        output.write_line(&impact_output)?;
    }

    // Output summary statistics
    let summary = serde_json::json!({
        "type": "summary",
        "total_impacts": impact_results.len(),
        "high_impact_count": impact_results.iter().filter(|i| i.score > 0.7).count(),
        "medium_impact_count": impact_results.iter().filter(|i| i.score > 0.4 && i.score <= 0.7).count(),
        "low_impact_count": impact_results.iter().filter(|i| i.score <= 0.4).count(),
        "avg_confidence": if !impact_results.is_empty() {
            impact_results.iter().map(|i| i.confidence).sum::<f64>() / impact_results.len() as f64
        } else {
            0.0
        }
    });
    output.write_line(&summary)?;

    info!(
        "Impact analysis completed: found {} impacts in {}ms",
        impact_results.len(),
        start_time.elapsed().as_millis()
    );

    Ok(())
}

struct ImpactAnalyzer {
    threshold: f64,
    _include_transitive: bool,
}

impl ImpactAnalyzer {
    fn new(threshold: f64, include_transitive: bool) -> Self {
        Self {
            threshold,
            _include_transitive: include_transitive,
        }
    }

    fn analyze(
        &mut self,
        _target: &str,
        xref_hits: &[lens_cli_sdk::SpiSearchHit],
        _resolved_target: Option<&lens_cli_sdk::ResolveResponse>,
        limit: usize,
    ) -> Result<Vec<ImpactResult>> {
        let mut impacts = Vec::new();
        let mut seen_refs = HashSet::new();

        // Group hits by reference for analysis
        let mut ref_groups: HashMap<String, Vec<&lens_cli_sdk::SpiSearchHit>> = HashMap::new();
        for hit in xref_hits {
            if let Some(reference) = &hit.reference {
                ref_groups.entry(reference.clone()).or_default().push(hit);
            }
        }

        // Analyze each unique reference
        for (ref_str, hits) in ref_groups {
            if seen_refs.contains(&ref_str) {
                continue;
            }
            seen_refs.insert(ref_str.clone());

            let impact = self.calculate_impact(&ref_str, &hits)?;

            if impact.score >= self.threshold {
                impacts.push(impact);
            }
        }

        // Sort by impact score (descending)
        impacts.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());

        // Limit results
        impacts.truncate(limit);

        Ok(impacts)
    }

    fn calculate_impact(
        &self,
        ref_str: &str,
        hits: &[&lens_cli_sdk::SpiSearchHit],
    ) -> Result<ImpactResult> {
        let mut score: f64 = 0.0;
        let mut evidence = Vec::new();
        let mut impact_type = ImpactType::Direct;
        let mut min_distance = u32::MAX;
        let mut confidence_sum = 0.0;

        // Analyze each hit for this reference
        for hit in hits {
            // Use symbol_kind or pattern_type to determine the relationship type
            let hit_type = hit
                .symbol_kind
                .as_ref()
                .map(|sk| format!("{:?}", sk).to_lowercase())
                .or(hit.pattern_type.clone())
                .unwrap_or_else(|| "unknown".to_string());

            // Calculate base score from relevance score and hit type
            let hit_score = match hit_type.as_str() {
                "function" | "method" => hit.score * 0.9,   // High impact
                "class" | "type" => hit.score * 0.8,        // High impact
                "variable" | "property" => hit.score * 0.6, // Medium impact
                "import" => hit.score * 0.4,                // Lower impact
                _ => hit.score * 0.5,                       // Generic impact
            };

            score = score.max(hit_score);
            confidence_sum += hit.score;

            // Determine impact type based on symbol kind
            impact_type = match hit_type.as_str() {
                "function" | "method" | "class" | "type" => ImpactType::Direct,
                "variable" | "property" => ImpactType::Transitive,
                "import" => ImpactType::Structural,
                _ => impact_type,
            };

            // Create evidence
            evidence.push(ImpactEvidence {
                evidence_type: hit_type.clone(),
                supporting_ref: hit
                    .reference
                    .clone()
                    .unwrap_or_else(|| format!("{}:{}", hit.file, hit.line)),
                description: format!(
                    "{} in {} (line {})",
                    hit.symbol_name
                        .clone()
                        .unwrap_or_else(|| "unknown".to_string()),
                    hit.file,
                    hit.line
                ),
                strength: hit.score,
            });

            // Track minimum distance (simplified - would need actual graph traversal)
            min_distance = min_distance.min(1); // Placeholder
        }

        // Normalize confidence
        let avg_confidence = if !hits.is_empty() {
            confidence_sum / hits.len() as f64
        } else {
            0.5
        };

        // Apply distance penalty
        let distance_penalty = 1.0 / (1.0 + min_distance as f64 * 0.1);
        score *= distance_penalty;

        // Cap score at 1.0
        score = score.min(1.0);

        Ok(ImpactResult {
            r#ref: ref_str.to_string(),
            score,
            impact_type,
            evidence,
            distance: min_distance,
            confidence: avg_confidence,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert_cmd::Command;
    use predicates::prelude::*;

    #[test]
    fn test_help_output() {
        let mut cmd = Command::cargo_bin("simpact").unwrap();
        cmd.arg("--help");
        cmd.assert()
            .success()
            .stdout(predicate::str::contains("Change impact analyzer"));
    }

    #[test]
    fn test_impact_analyzer_creation() {
        let analyzer = ImpactAnalyzer::new(0.5, true);
        assert_eq!(analyzer.threshold, 0.5);
        assert!(analyzer._include_transitive);
    }

    #[test]
    fn test_impact_evidence() {
        let evidence = ImpactEvidence {
            evidence_type: "call".to_string(),
            supporting_ref: "lens://test".to_string(),
            description: "Function call relationship".to_string(),
            strength: 0.9,
        };

        assert_eq!(evidence.evidence_type, "call");
        assert_eq!(evidence.strength, 0.9);
    }
}
