//! sgraph - Code graph queries
//!
//! Provides deps/rdeps/who-calls/path queries with scope filters,
//! supporting DOT output for visualization and fast graph traversal.

use anyhow::Result;
use clap::Parser;
use lens_cli_sdk::{
    exit_codes, Budget, BudgetEnforcer, CommonArgs, JsonlOutput, LensClient, XrefRequest,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use std::time::Instant;
use tracing::{debug, error, info, instrument};

/// Code graph queries with visualization support
#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[command(flatten)]
    common: CommonArgs,

    /// Query type: deps, rdeps, calls, callers, path
    #[arg(short = 'q', long)]
    query: String,

    /// Source symbol or reference
    #[arg(short = 's', long)]
    source: String,

    /// Target symbol or reference (for path queries)
    #[arg(short = 't', long)]
    target: Option<String>,

    /// Maximum traversal depth
    #[arg(short = 'd', long, default_value_t = 5)]
    depth: u32,

    /// Scope filter (file, module, package)
    #[arg(long)]
    scope: Option<String>,

    /// Output format: json, dot, text
    #[arg(long, default_value = "json")]
    output_format: String,

    /// Include node weights/scores
    #[arg(long)]
    weighted: bool,

    /// Show graph statistics
    #[arg(long)]
    stats: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct GraphNode {
    pub id: String,
    pub label: String,
    pub node_type: String,
    pub r#ref: Option<String>,
    pub weight: Option<f64>,
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct GraphEdge {
    pub from: String,
    pub to: String,
    pub edge_type: String,
    pub weight: Option<f64>,
    pub label: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CodeGraph {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
    pub query_info: QueryInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct QueryInfo {
    pub query_type: String,
    pub source: String,
    pub target: Option<String>,
    pub depth: u32,
    pub scope: Option<String>,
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

    // Run graph query
    match execute_graph_query(args).await {
        Ok(()) => std::process::exit(exit_codes::SUCCESS),
        Err(e) => {
            error!("Graph query failed: {}", e);
            std::process::exit(exit_codes::GENERAL_ERROR);
        }
    }
}

#[instrument(skip_all)]
async fn execute_graph_query(args: Args) -> Result<()> {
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

    // Validate query type
    let query_type = match args.query.as_str() {
        "deps" | "rdeps" | "calls" | "callers" | "path" => args.query.clone(),
        _ => {
            return Err(anyhow::anyhow!(
                "Invalid query type: {}. Use deps, rdeps, calls, callers, or path",
                args.query
            ));
        }
    };

    info!("Executing {} query for source: {}", query_type, args.source);

    // For path queries, target is required
    if query_type == "path" && args.target.is_none() {
        return Err(anyhow::anyhow!("Path queries require --target"));
    }

    // Prepare output
    let output_format = match args.output_format.as_str() {
        "json" => OutputFormat::Json,
        "dot" => OutputFormat::Dot,
        "text" => OutputFormat::Text,
        _ => {
            return Err(anyhow::anyhow!(
                "Invalid output format: {}",
                args.output_format
            ))
        }
    };

    // Execute the graph query
    let graph = match query_type.as_str() {
        "deps" => query_dependencies(&client, &args, &budget_enforcer).await?,
        "rdeps" => query_reverse_dependencies(&client, &args, &budget_enforcer).await?,
        "calls" => query_calls(&client, &args, &budget_enforcer).await?,
        "callers" => query_callers(&client, &args, &budget_enforcer).await?,
        "path" => query_path(&client, &args, &budget_enforcer).await?,
        _ => unreachable!(),
    };

    // Output the graph
    output_graph(&graph, output_format, args.stats)?;

    info!(
        "Graph query completed: {} nodes, {} edges in {}ms",
        graph.nodes.len(),
        graph.edges.len(),
        start_time.elapsed().as_millis()
    );

    Ok(())
}

async fn query_dependencies(
    client: &LensClient,
    args: &Args,
    budget_enforcer: &BudgetEnforcer,
) -> Result<CodeGraph> {
    debug!("Querying dependencies for: {}", args.source);

    // Use XRef to find what the source depends on
    let xref_req = XrefRequest {
        symbol_id: Some(args.source.clone()),
        reference: None,
        types: vec!["definitions".to_string()], // For deps, we want definitions this source uses
    };

    budget_enforcer.check_all()?;
    let xref_response = client.xref(&xref_req).await?;

    let mut graph = CodeGraph {
        nodes: Vec::new(),
        edges: Vec::new(),
        query_info: QueryInfo {
            query_type: "deps".to_string(),
            source: args.source.clone(),
            target: None,
            depth: args.depth,
            scope: args.scope.clone(),
        },
    };

    // Add source node
    graph.nodes.push(GraphNode {
        id: args.source.clone(),
        label: args.source.clone(),
        node_type: "source".to_string(),
        r#ref: None,
        weight: Some(1.0),
        metadata: HashMap::new(),
    });

    // Add dependency nodes and edges
    for hit in &xref_response.definitions {
        let hit_ref = hit
            .reference
            .clone()
            .unwrap_or_else(|| format!("{}:{}", hit.file, hit.line));
        if should_include_in_scope(&hit_ref, &args.scope) {
            let symbol_name = hit
                .symbol_name
                .clone()
                .unwrap_or_else(|| "unknown".to_string());
            let symbol_kind = hit
                .symbol_kind
                .as_ref()
                .map(|sk| format!("{:?}", sk).to_lowercase())
                .unwrap_or_else(|| "unknown".to_string());

            graph.nodes.push(GraphNode {
                id: symbol_name.clone(),
                label: symbol_name.clone(),
                node_type: symbol_kind.clone(),
                r#ref: Some(hit_ref.clone()),
                weight: if args.weighted { Some(hit.score) } else { None },
                metadata: HashMap::new(),
            });

            graph.edges.push(GraphEdge {
                from: args.source.clone(),
                to: symbol_name.clone(),
                edge_type: "depends_on".to_string(),
                weight: if args.weighted { Some(hit.score) } else { None },
                label: Some(symbol_kind.clone()),
            });
        }
    }

    Ok(graph)
}

async fn query_reverse_dependencies(
    client: &LensClient,
    args: &Args,
    budget_enforcer: &BudgetEnforcer,
) -> Result<CodeGraph> {
    debug!("Querying reverse dependencies for: {}", args.source);

    // For reverse deps, we want to find what references/calls this source
    let xref_req = XrefRequest {
        symbol_id: Some(args.source.clone()),
        reference: None,
        types: vec!["references".to_string()], // For rdeps, we want references to this source
    };

    budget_enforcer.check_all()?;
    let xref_response = client.xref(&xref_req).await?;

    let mut graph = CodeGraph {
        nodes: Vec::new(),
        edges: Vec::new(),
        query_info: QueryInfo {
            query_type: "rdeps".to_string(),
            source: args.source.clone(),
            target: None,
            depth: args.depth,
            scope: args.scope.clone(),
        },
    };

    // Add source node
    graph.nodes.push(GraphNode {
        id: args.source.clone(),
        label: args.source.clone(),
        node_type: "target".to_string(),
        r#ref: None,
        weight: Some(1.0),
        metadata: HashMap::new(),
    });

    // Add dependent nodes and edges
    for hit in &xref_response.references {
        let hit_ref = hit
            .reference
            .clone()
            .unwrap_or_else(|| format!("{}:{}", hit.file, hit.line));
        if should_include_in_scope(&hit_ref, &args.scope) {
            let symbol_name = hit
                .symbol_name
                .clone()
                .unwrap_or_else(|| "unknown".to_string());
            let symbol_kind = hit
                .symbol_kind
                .as_ref()
                .map(|sk| format!("{:?}", sk).to_lowercase())
                .unwrap_or_else(|| "unknown".to_string());

            graph.nodes.push(GraphNode {
                id: symbol_name.clone(),
                label: symbol_name.clone(),
                node_type: symbol_kind.clone(),
                r#ref: Some(hit_ref.clone()),
                weight: if args.weighted { Some(hit.score) } else { None },
                metadata: HashMap::new(),
            });

            graph.edges.push(GraphEdge {
                from: symbol_name.clone(),
                to: args.source.clone(),
                edge_type: "depends_on".to_string(),
                weight: if args.weighted { Some(hit.score) } else { None },
                label: Some(symbol_kind.clone()),
            });
        }
    }

    Ok(graph)
}

async fn query_calls(
    client: &LensClient,
    args: &Args,
    budget_enforcer: &BudgetEnforcer,
) -> Result<CodeGraph> {
    // Similar to deps but filtered for call relationships
    let mut graph = query_dependencies(client, args, budget_enforcer).await?;
    graph.query_info.query_type = "calls".to_string();

    // Filter edges to only call relationships
    graph
        .edges
        .retain(|edge| edge.label.as_ref().is_some_and(|label| label == "call"));

    Ok(graph)
}

async fn query_callers(
    client: &LensClient,
    args: &Args,
    budget_enforcer: &BudgetEnforcer,
) -> Result<CodeGraph> {
    // Similar to rdeps but filtered for call relationships
    let mut graph = query_reverse_dependencies(client, args, budget_enforcer).await?;
    graph.query_info.query_type = "callers".to_string();

    // Filter edges to only call relationships
    graph
        .edges
        .retain(|edge| edge.label.as_ref().is_some_and(|label| label == "call"));

    Ok(graph)
}

async fn query_path(
    client: &LensClient,
    args: &Args,
    budget_enforcer: &BudgetEnforcer,
) -> Result<CodeGraph> {
    let target = args.target.as_ref().unwrap();
    debug!("Finding path from {} to {}", args.source, target);

    // Get XRef data for both source and target
    let source_xref = XrefRequest {
        symbol_id: Some(args.source.clone()),
        reference: None,
        types: vec!["definitions".to_string(), "references".to_string()],
    };

    budget_enforcer.check_all()?;
    let source_response = client.xref(&source_xref).await?;

    let target_xref = XrefRequest {
        symbol_id: Some(target.clone()),
        reference: None,
        types: vec!["definitions".to_string(), "references".to_string()],
    };

    budget_enforcer.check_all()?;
    let target_response = client.xref(&target_xref).await?;

    // Build adjacency graph
    let mut adjacency: HashMap<String, Vec<String>> = HashMap::new();
    let mut all_nodes: HashMap<String, lens_cli_sdk::SpiSearchHit> = HashMap::new();

    // Process all hits from both responses
    let all_hits = source_response
        .definitions
        .iter()
        .chain(source_response.references.iter())
        .chain(target_response.definitions.iter())
        .chain(target_response.references.iter());

    for hit in all_hits {
        let symbol_name = hit
            .symbol_name
            .clone()
            .unwrap_or_else(|| "unknown".to_string());
        all_nodes.insert(symbol_name.clone(), hit.clone());
        adjacency.entry(symbol_name.clone()).or_default();
    }

    // Add edges based on relationships (simplified)
    for hit in &all_nodes.values().cloned().collect::<Vec<_>>() {
        let symbol_name = hit
            .symbol_name
            .clone()
            .unwrap_or_else(|| "unknown".to_string());
        adjacency
            .entry(args.source.clone())
            .or_default()
            .push(symbol_name);
    }

    // Find shortest path using BFS
    let path = find_shortest_path(&adjacency, &args.source, target)?;

    // Build graph from path
    let mut graph = CodeGraph {
        nodes: Vec::new(),
        edges: Vec::new(),
        query_info: QueryInfo {
            query_type: "path".to_string(),
            source: args.source.clone(),
            target: Some(target.clone()),
            depth: args.depth,
            scope: args.scope.clone(),
        },
    };

    // Add nodes from path
    for symbol in &path {
        let node_info = all_nodes.get(symbol);
        graph.nodes.push(GraphNode {
            id: symbol.clone(),
            label: symbol.clone(),
            node_type: node_info.map_or("unknown".to_string(), |n| {
                n.symbol_kind
                    .as_ref()
                    .map(|sk| format!("{:?}", sk).to_lowercase())
                    .unwrap_or_else(|| "unknown".to_string())
            }),
            r#ref: node_info.and_then(|n| n.reference.clone()),
            weight: if args.weighted {
                node_info.map(|n| n.score)
            } else {
                None
            },
            metadata: HashMap::new(),
        });
    }

    // Add edges between consecutive nodes in path
    for i in 0..path.len().saturating_sub(1) {
        graph.edges.push(GraphEdge {
            from: path[i].clone(),
            to: path[i + 1].clone(),
            edge_type: "path".to_string(),
            weight: None,
            label: Some(format!("step_{}", i + 1)),
        });
    }

    Ok(graph)
}

fn find_shortest_path(
    adjacency: &HashMap<String, Vec<String>>,
    source: &str,
    target: &str,
) -> Result<Vec<String>> {
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();
    let mut parent: HashMap<String, String> = HashMap::new();

    queue.push_back(source.to_string());
    visited.insert(source.to_string());

    while let Some(current) = queue.pop_front() {
        if current == target {
            // Reconstruct path
            let mut path = Vec::new();
            let mut node = target.to_string();

            while let Some(p) = parent.get(&node) {
                path.push(node.clone());
                node = p.clone();
            }
            path.push(source.to_string());
            path.reverse();

            return Ok(path);
        }

        if let Some(neighbors) = adjacency.get(&current) {
            for neighbor in neighbors {
                if !visited.contains(neighbor) {
                    visited.insert(neighbor.clone());
                    parent.insert(neighbor.clone(), current.clone());
                    queue.push_back(neighbor.clone());
                }
            }
        }
    }

    Err(anyhow::anyhow!(
        "No path found from {} to {}",
        source,
        target
    ))
}

fn should_include_in_scope(ref_str: &str, scope: &Option<String>) -> bool {
    if let Some(scope_filter) = scope {
        // Simple scope filtering - could be more sophisticated
        ref_str.contains(scope_filter)
    } else {
        true
    }
}

enum OutputFormat {
    Json,
    Dot,
    Text,
}

fn output_graph(graph: &CodeGraph, format: OutputFormat, show_stats: bool) -> Result<()> {
    match format {
        OutputFormat::Json => {
            let mut output = JsonlOutput::new(lens_cli_sdk::OutputFormat::Json);
            output.write_line(graph)?;
        }
        OutputFormat::Dot => {
            output_dot_format(graph)?;
        }
        OutputFormat::Text => {
            output_text_format(graph, show_stats)?;
        }
    }
    Ok(())
}

fn output_dot_format(graph: &CodeGraph) -> Result<()> {
    println!("digraph CodeGraph {{");
    println!("  rankdir=LR;");
    println!("  node [shape=box];");

    // Output nodes
    for node in &graph.nodes {
        let label = node.label.replace('"', "\\\"");
        println!("  \"{}\" [label=\"{}\"];", node.id, label);
    }

    // Output edges
    for edge in &graph.edges {
        let label = edge.label.as_deref().unwrap_or("");
        println!(
            "  \"{}\" -> \"{}\" [label=\"{}\"];",
            edge.from, edge.to, label
        );
    }

    println!("}}");
    Ok(())
}

fn output_text_format(graph: &CodeGraph, show_stats: bool) -> Result<()> {
    println!("Graph Query Results");
    println!("==================");
    println!("Query Type: {}", graph.query_info.query_type);
    println!("Source: {}", graph.query_info.source);
    if let Some(target) = &graph.query_info.target {
        println!("Target: {}", target);
    }
    println!("Depth: {}", graph.query_info.depth);
    println!();

    println!("Nodes ({}):", graph.nodes.len());
    for node in &graph.nodes {
        println!("  - {} ({})", node.label, node.node_type);
    }
    println!();

    println!("Edges ({}):", graph.edges.len());
    for edge in &graph.edges {
        let label = edge.label.as_deref().unwrap_or("");
        println!("  {} -> {} ({})", edge.from, edge.to, label);
    }

    if show_stats {
        println!();
        println!("Statistics:");
        println!("  Total nodes: {}", graph.nodes.len());
        println!("  Total edges: {}", graph.edges.len());

        let node_types: std::collections::HashMap<String, usize> =
            graph.nodes.iter().fold(HashMap::new(), |mut acc, node| {
                *acc.entry(node.node_type.clone()).or_insert(0) += 1;
                acc
            });

        println!("  Node types:");
        for (node_type, count) in node_types {
            println!("    {}: {}", node_type, count);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shortest_path_simple() {
        let mut adjacency = HashMap::new();
        adjacency.insert("A".to_string(), vec!["B".to_string()]);
        adjacency.insert("B".to_string(), vec!["C".to_string()]);

        let path = find_shortest_path(&adjacency, "A", "C").unwrap();
        assert_eq!(path, vec!["A", "B", "C"]);
    }

    #[test]
    fn test_scope_filtering() {
        assert!(should_include_in_scope(
            "src/main.rs",
            &Some("src".to_string())
        ));
        assert!(!should_include_in_scope(
            "tests/mod.rs",
            &Some("src".to_string())
        ));
        assert!(should_include_in_scope("any/path", &None));
    }
}
