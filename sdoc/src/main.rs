//! sdoc - Documentation surfacer
//!
//! Assembles docstrings/examples/tests for a symbol with ranked exemplars,
//! providing comprehensive documentation context.

use anyhow::Result;
use clap::Parser;
use lens_cli_sdk::{exit_codes, CommonArgs, JsonlOutput, LensClient};
use serde::{Deserialize, Serialize};
use tracing::{error, info};

/// Documentation assembly with ranked examples
#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[command(flatten)]
    common: CommonArgs,

    /// Symbol to document
    symbol: String,

    /// Maximum tokens in assembled documentation
    #[arg(long, default_value_t = 2048)]
    max_tokens: u32,

    /// Include code examples
    #[arg(long, default_value_t = true)]
    include_examples: bool,

    /// Include test cases
    #[arg(long, default_value_t = true)]
    include_tests: bool,

    /// Minimum example quality score (0.0-1.0)
    #[arg(long, default_value_t = 0.6)]
    min_quality: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DocumentationNote {
    pub symbol: String,
    pub description: String,
    pub examples: Vec<CodeExample>,
    pub tests: Vec<TestCase>,
    pub size_tokens: u32,
    pub citations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CodeExample {
    pub title: String,
    pub code: String,
    pub description: String,
    pub quality_score: f64,
    pub source_ref: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct TestCase {
    pub name: String,
    pub code: String,
    pub test_type: String,
    pub source_ref: String,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    let subscriber = tracing_subscriber::FmtSubscriber::builder()
        .with_max_level(if args.common.debug {
            tracing::Level::DEBUG
        } else {
            tracing::Level::INFO
        })
        .finish();
    tracing::subscriber::set_global_default(subscriber)
        .expect("Failed to set tracing subscriber");

    match assemble_documentation(args).await {
        Ok(()) => std::process::exit(exit_codes::SUCCESS),
        Err(e) => {
            error!("Documentation assembly failed: {}", e);
            std::process::exit(exit_codes::GENERAL_ERROR);
        }
    }
}

async fn assemble_documentation(args: Args) -> Result<()> {
    info!("Assembling documentation for symbol: {}", args.symbol);

    let _client = LensClient::new(args.common.spi_url.clone(), args.common.budget_ms);

    // For now, create a placeholder documentation note
    let doc_note = DocumentationNote {
        symbol: args.symbol.clone(),
        description: format!("Documentation for {}", args.symbol),
        examples: if args.include_examples {
            vec![CodeExample {
                title: "Basic usage".to_string(),
                code: format!("let result = {}();", args.symbol),
                description: "Simple example usage".to_string(),
                quality_score: 0.8,
                source_ref: "lens://example".to_string(),
            }]
        } else {
            vec![]
        },
        tests: if args.include_tests {
            vec![TestCase {
                name: format!("test_{}", args.symbol),
                code: format!("assert_eq!({}(), expected);", args.symbol),
                test_type: "unit".to_string(),
                source_ref: "lens://test_example".to_string(),
            }]
        } else {
            vec![]
        },
        size_tokens: 150,
        citations: vec!["lens://doc1".to_string(), "lens://doc2".to_string()],
    };

    let mut output = JsonlOutput::new(args.common.format);
    output.write_line(&doc_note)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_doc_note_creation() {
        let note = DocumentationNote {
            symbol: "test_function".to_string(),
            description: "A test function".to_string(),
            examples: vec![],
            tests: vec![],
            size_tokens: 50,
            citations: vec![],
        };

        assert_eq!(note.symbol, "test_function");
        assert_eq!(note.size_tokens, 50);
    }
}