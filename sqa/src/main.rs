//! sqa - Quick answers over context packs
//!
//! Answer factual queries over packs with immutable citations,
//! with --strict mode enforcing agreement between multiple sources.

use anyhow::Result;
use clap::Parser;
use lens_cli_sdk::{exit_codes, CommonArgs, JsonlOutput, LensClient, ContextRequest};
use serde::{Deserialize, Serialize};
use tracing::{error, info, warn};

/// Extractive Q&A with citation requirements
#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[command(flatten)]
    common: CommonArgs,

    /// Question to answer
    question: String,

    /// Context references (can specify multiple)
    #[arg(short = 'r', long = "ref", action = clap::ArgAction::Append)]
    refs: Vec<String>,

    /// Context file containing references
    #[arg(long)]
    context_file: Option<String>,

    /// Require agreement between sources in strict mode
    #[arg(long)]
    require_agreement: bool,

    /// Minimum confidence threshold (0.0-1.0)
    #[arg(long, default_value_t = 0.7)]
    min_confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Answer {
    pub question: String,
    pub answer: String,
    pub confidence: f64,
    pub citations: Vec<Citation>,
    pub agreement_score: Option<f64>,
    pub strict_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Citation {
    pub r#ref: String,
    pub span_start: u32,
    pub span_end: u32,
    pub supporting_text: String,
    pub relevance_score: f64,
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

    match answer_question(args).await {
        Ok(()) => std::process::exit(exit_codes::SUCCESS),
        Err(e) => {
            error!("Question answering failed: {}", e);
            std::process::exit(exit_codes::GENERAL_ERROR);
        }
    }
}

async fn answer_question(args: Args) -> Result<()> {
    info!("Answering question: {}", args.question);

    let client = LensClient::new(args.common.spi_url.clone(), args.common.budget_ms);

    // Collect all references
    let mut all_refs = args.refs.clone();
    
    if let Some(context_file) = &args.context_file {
        let content = tokio::fs::read_to_string(context_file).await?;
        for line in content.lines() {
            let line = line.trim();
            if !line.is_empty() && !line.starts_with('#') {
                all_refs.push(line.to_string());
            }
        }
    }

    if all_refs.is_empty() {
        return Err(anyhow::anyhow!("No context references provided"));
    }

    // Build context pack
    let context_req = ContextRequest {
        refs: all_refs,
        token_budget: Some(4096),
        dedupe: true,
    };

    let context_response = client.context(&context_req).await?;
    info!("Built context pack with {} tokens", context_response.token_usage.used);

    // Generate answer (this would typically use an LLM)
    let combined_content = context_response.contexts
        .iter()
        .map(|ctx| ctx.content.clone())
        .collect::<Vec<String>>()
        .join("\n\n");
    
    let refs_included: Vec<String> = context_response.contexts
        .iter()
        .map(|ctx| ctx.reference.clone())
        .collect();
    
    let answer = generate_answer(&args.question, &combined_content, &refs_included, &args)?;

    // Check agreement in strict mode
    if args.common.strict && args.require_agreement {
        if let Some(agreement) = answer.agreement_score {
            if agreement < 0.8 {
                warn!("Low agreement score ({:.2}) in strict mode", agreement);
                if args.common.strict {
                    return Err(anyhow::anyhow!("Strict mode: insufficient agreement between sources"));
                }
            }
        }
    }

    // Check confidence threshold
    if answer.confidence < args.min_confidence {
        warn!("Answer confidence ({:.2}) below threshold ({:.2})", 
              answer.confidence, args.min_confidence);
        
        if args.common.strict {
            return Err(anyhow::anyhow!("Strict mode: answer confidence too low"));
        }
    }

    let mut output = JsonlOutput::new(args.common.format);
    output.write_line(&answer)?;

    Ok(())
}

fn generate_answer(
    question: &str,
    context: &str,
    refs: &[String],
    args: &Args,
) -> Result<Answer> {
    // This is a placeholder implementation
    // Real implementation would use an extractive QA model
    
    let citations = vec![
        Citation {
            r#ref: refs.get(0).unwrap_or(&"unknown".to_string()).clone(),
            span_start: 0,
            span_end: 50,
            supporting_text: "Supporting evidence from the context".to_string(),
            relevance_score: 0.9,
        }
    ];

    // Calculate agreement score if multiple sources
    let agreement_score = if refs.len() > 1 && args.require_agreement {
        Some(0.85) // Placeholder
    } else {
        None
    };

    Ok(Answer {
        question: question.to_string(),
        answer: format!("Based on the provided context, {}", question.to_lowercase()),
        confidence: 0.8,
        citations,
        agreement_score,
        strict_mode: args.common.strict,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_answer_generation() {
        let args = Args {
            common: CommonArgs {
                spi_url: "http://localhost:7700".to_string(),
                format: lens_cli_sdk::OutputFormat::Json,
                strict: true,
                budget_ms: 1000,
                budget_mb: 256,
                debug: false,
                quiet: false,
            },
            question: "What is the purpose?".to_string(),
            refs: vec!["lens://test".to_string()],
            context_file: None,
            require_agreement: false,
            min_confidence: 0.7,
        };

        let result = generate_answer(
            &args.question,
            "Test context",
            &args.refs,
            &args,
        );

        assert!(result.is_ok());
        let answer = result.unwrap();
        assert_eq!(answer.question, "What is the purpose?");
        assert!(!answer.citations.is_empty());
    }
}