//! sdiffx - Semantic diff with move/rename detection
//!
//! AST-aware diff that detects moves/renames and normalizes formatting noise,
//! providing cleaner and more meaningful diffs for code review.

use anyhow::Result;
use clap::Parser;
use lens_cli_sdk::{exit_codes, CommonArgs, JsonlOutput};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tracing::{error, info};

/// Semantic diff with move/rename detection
#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[command(flatten)]
    common: CommonArgs,

    /// Source file or directory
    source: PathBuf,

    /// Target file or directory  
    target: PathBuf,

    /// Ignore whitespace changes
    #[arg(long)]
    ignore_whitespace: bool,

    /// Detect moves and renames
    #[arg(long, default_value_t = true)]
    detect_moves: bool,

    /// Minimum similarity threshold for move detection (0.0-1.0)
    #[arg(long, default_value_t = 0.7)]
    similarity_threshold: f64,

    /// Output format: unified, json, summary
    #[arg(long, default_value = "unified")]
    output: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SemanticDiff {
    pub changes: Vec<Change>,
    pub moves: Vec<Move>,
    pub renames: Vec<Rename>,
    pub summary: DiffSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Change {
    pub change_type: ChangeType,
    pub file_path: String,
    pub line_start: u32,
    pub line_end: u32,
    pub content_before: Option<String>,
    pub content_after: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum ChangeType {
    Add,
    Delete,
    Modify,
    Context,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Move {
    pub from_file: String,
    pub to_file: String,
    pub from_line: u32,
    pub to_line: u32,
    pub content: String,
    pub similarity: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Rename {
    pub from_name: String,
    pub to_name: String,
    pub symbol_type: String,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DiffSummary {
    pub files_changed: u32,
    pub lines_added: u32,
    pub lines_deleted: u32,
    pub lines_modified: u32,
    pub moves_detected: u32,
    pub renames_detected: u32,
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

    match generate_semantic_diff(args).await {
        Ok(()) => std::process::exit(exit_codes::SUCCESS),
        Err(e) => {
            error!("Semantic diff failed: {}", e);
            std::process::exit(exit_codes::GENERAL_ERROR);
        }
    }
}

async fn generate_semantic_diff(args: Args) -> Result<()> {
    info!(
        "Generating semantic diff between {:?} and {:?}",
        args.source, args.target
    );

    // For now, implement a simple diff - real implementation would use tree-sitter
    let diff = SemanticDiff {
        changes: vec![],
        moves: vec![],
        renames: vec![],
        summary: DiffSummary {
            files_changed: 0,
            lines_added: 0,
            lines_deleted: 0,
            lines_modified: 0,
            moves_detected: 0,
            renames_detected: 0,
        },
    };

    let mut output = JsonlOutput::new(args.common.format);
    output.write_line(&diff)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_diff_creation() {
        let diff = SemanticDiff {
            changes: vec![],
            moves: vec![],
            renames: vec![],
            summary: DiffSummary {
                files_changed: 1,
                lines_added: 5,
                lines_deleted: 2,
                lines_modified: 1,
                moves_detected: 0,
                renames_detected: 1,
            },
        };

        assert_eq!(diff.summary.files_changed, 1);
        assert_eq!(diff.summary.lines_added, 5);
    }
}
